use serde_json::{json, Value};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

fn trusted_keys(path: &Path) -> Vec<[u8; 32]> {
    let list: Vec<String> = fs::read(path)
        .ok()
        .and_then(|data| serde_json::from_slice(&data).ok())
        .unwrap_or_default();
    list.iter()
        .filter_map(|s| {
            let bytes = crate::manifest::unhex_public(s)?;
            bytes.try_into().ok()
        })
        .collect()
}

pub fn handle(action: &str, picked: Option<PathBuf>) -> io::Result<Value> {
    let config =
        super::desktop::config().ok_or_else(|| io::Error::other("LOCALAPPDATA is unavailable"))?;
    let dir = config.with_file_name("extensions");
    let keys_path = config.with_file_name("trusted-keys.json");
    fs::create_dir_all(&dir)?;
    if action == "install" {
        if let Some(path) = picked {
            crate::install::install(&dir, &path)?;
            crate::log::line(&format!("installed package from {}", path.display()));
        }
    }
    let enabled = super::desktop::config()
        .and_then(|p| fs::read_to_string(p).ok())
        .filter(|s| super::desktop::valid(s))
        .is_none_or(|s| s.starts_with('1'));
    let build = crate::shell::build();
    let mut trusted = trusted_keys(&keys_path);
    let mut entries = Vec::new();
    let mut runs: Vec<(usize, Vec<u8>, Vec<Value>)> = Vec::new();
    let mut handled = matches!(action, "list" | "install" | "startup");
    for entry in fs::read_dir(&dir)? {
        let entry = entry?;
        let path = entry.path();
        if !crate::install::accepted(&path) || !entry.file_type()?.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|s| s.to_str()) else {
            continue;
        };
        let prefs = path.with_extension("options");
        let values = path.with_extension("json");
        if action.strip_prefix("remove:") == Some(name) {
            fs::remove_file(&path)?;
            let _ = fs::remove_file(prefs);
            let _ = fs::remove_file(values);
            crate::log::line(&format!("removed {name}"));
            handled = true;
            continue;
        }
        let manifest = match fs::File::open(&path).and_then(crate::manifest::inspect) {
            Ok(m) => m,
            Err(err) => {
                crate::log::line(&format!("{name}: {err}"));
                entries.push(json!({"name": name, "error": err.to_string()}));
                continue;
            }
        };
        if manifest.min_build > build {
            entries.push(json!({"name": name, "error": format!("Requires Windows build {} or newer", manifest.min_build)}));
            continue;
        }
        if action.strip_prefix("trust:") == Some(name) {
            if let Some(sig) = &manifest.signature {
                if !trusted.contains(&sig.public_key) {
                    trusted.push(sig.public_key);
                    let list: Vec<String> =
                        trusted.iter().map(|k| crate::manifest::hex(k)).collect();
                    fs::write(&keys_path, serde_json::to_vec(&list)?)?;
                    crate::log::line(&format!("trusted key {} ({name})", sig.key_id));
                }
                handled = true;
            }
        }
        let mut settings: Value = fs::read(&values)
            .ok()
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or(Value::Null);
        if let Some((command, target)) = action.split_once(':') {
            if target == name && super::desktop::valid(command) {
                fs::write(&prefs, command)?;
                handled = true;
            }
        }
        if let Some((target, payload)) =
            action.strip_prefix("edit:").and_then(|s| s.split_once(':'))
        {
            if target == name {
                let (flags, data): (String, Value) = serde_json::from_str(payload)?;
                if !super::desktop::valid(&flags)
                    || data.as_object().map(|v| v.len()) != Some(manifest.settings.len())
                    || manifest
                        .settings
                        .iter()
                        .any(|s| !s.accepts(&data[s.key.as_str()]))
                {
                    return Err(io::Error::other("Check the setting values"));
                }
                fs::write(&values, serde_json::to_vec(&data)?)?;
                fs::write(&prefs, flags)?;
                settings = data;
                handled = true;
            }
        }
        let flags = fs::read_to_string(&prefs)
            .ok()
            .filter(|v| super::desktop::valid(v))
            .unwrap_or_else(|| "1000".into());
        let runnable = !manifest.wasm.is_empty();
        let manual = action.strip_prefix("run:") == Some(name);
        let auto = action == "startup" && flags.starts_with("11");
        let item = json!({"name": name, "flags": flags, "manifest": manifest,
                              "values": settings, "runnable": runnable,
                              "signature": crate::manifest::signature_status(&manifest, &trusted),
                              "signatureKey": manifest.signature.as_ref().map(|s| s.key_id.clone())});
        if manual {
            handled = true;
        }
        if enabled && runnable && flags.starts_with('1') && (manual || auto) {
            let input = manifest
                .settings
                .iter()
                .map(|s| {
                    let value = &settings[s.key.as_str()];
                    if s.accepts(value) {
                        value.clone()
                    } else {
                        s.default.clone()
                    }
                })
                .collect();
            runs.push((entries.len(), manifest.wasm.clone(), input));
        }
        entries.push(item);
    }
    // Modules are independent sandboxed runs; execute them concurrently.
    std::thread::scope(|scope| {
        let jobs: Vec<_> = runs
            .iter()
            .map(|(index, wasm, input)| {
                let handle = scope.spawn(move || crate::runtime::run(wasm, input.clone()));
                (*index, handle)
            })
            .collect();
        for (index, handle) in jobs {
            match handle.join().expect("WASM worker panicked") {
                Ok(text) => entries[index]["output"] = Value::String(text),
                Err(err) => {
                    crate::log::line(&format!("{}: WASM failure: {err}", entries[index]["name"]));
                    entries[index]["failure"] = Value::String(err);
                }
            }
        }
    });
    if !handled {
        return Err(io::Error::other("Extension not found"));
    }
    Ok(Value::Array(entries))
}
