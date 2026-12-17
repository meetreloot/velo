use serde_json::{json, Value};
use std::{fs, io, path::PathBuf};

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
    let mut trusted = crate::trust::load(&keys_path);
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
        let ack = path.with_extension("ack");
        if action.strip_prefix("remove:") == Some(name) {
            fs::remove_file(&path)?;
            let _ = fs::remove_file(prefs);
            let _ = fs::remove_file(values);
            let _ = fs::remove_file(ack);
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
        let mut status = crate::manifest::signature_status(&manifest, &trusted);
        // A broken signature means tampered content: the package cannot be enabled or run.
        let blocked = status == "invalid";
        if action.strip_prefix("trust:") == Some(name) {
            if let Some(sig) = &manifest.signature {
                if status == "untrusted" {
                    trusted = crate::trust::pin(&keys_path, sig.public_key)?;
                    status = crate::manifest::signature_status(&manifest, &trusted);
                    crate::log::line(&format!("trusted key {} ({name})", sig.key_id));
                }
                handled = true;
            }
        }
        if action.strip_prefix("ack:") == Some(name) {
            fs::write(&ack, b"")?;
            crate::log::line(&format!("risk acknowledged for {name}"));
            handled = true;
        }
        let mut settings: Value = fs::read(&values)
            .ok()
            .and_then(|data| serde_json::from_slice(&data).ok())
            .unwrap_or(Value::Null);
        if let Some((command, target)) = action.split_once(':') {
            if target == name && super::desktop::valid(command) {
                if blocked {
                    return Err(io::Error::other(
                        "Signature check failed; this package is blocked",
                    ));
                }
                fs::write(&prefs, command)?;
                handled = true;
            }
        }
        if let Some((target, payload)) =
            action.strip_prefix("edit:").and_then(|s| s.split_once(':'))
        {
            if target == name {
                if blocked {
                    return Err(io::Error::other(
                        "Signature check failed; this package is blocked",
                    ));
                }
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
        let mut flags = fs::read_to_string(&prefs)
            .ok()
            .filter(|v| super::desktop::valid(v))
            .unwrap_or_else(|| "1000".into());
        if blocked {
            flags = format!("0{}", &flags[1..]);
        }
        let acknowledged = ack.exists();
        let runnable = !manifest.wasm.is_empty();
        let manual = action.strip_prefix("run:") == Some(name);
        if manual && blocked {
            return Err(io::Error::other(
                "Signature check failed; this package is blocked",
            ));
        }
        // Unsigned modules need an explicit risk acknowledgement before autostart.
        let auto = action == "startup"
            && flags.starts_with("11")
            && (status != "unsigned" || acknowledged);
        let item = json!({"name": name, "flags": flags, "manifest": manifest,
                          "values": settings, "runnable": runnable, "acknowledged": acknowledged,
                          "signature": status,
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

/// Trusted key management for the settings page: "list" or "revoke:<hex>".
pub fn keys(action: &str) -> io::Result<Value> {
    let config =
        super::desktop::config().ok_or_else(|| io::Error::other("LOCALAPPDATA is unavailable"))?;
    let keys_path = config.with_file_name("trusted-keys.json");
    if let Some(hex_key) = action.strip_prefix("revoke:") {
        if crate::trust::revoke(&keys_path, hex_key)? {
            crate::log::line(&format!("revoked key {hex_key}"));
        }
    }
    let dir = config.with_file_name("extensions");
    let mut entries = Vec::new();
    for key in crate::trust::load(&keys_path) {
        let mut names = Vec::new();
        if let Ok(read) = fs::read_dir(&dir) {
            for entry in read.flatten() {
                let path = entry.path();
                if !crate::install::accepted(&path) {
                    continue;
                }
                if let Ok(m) = fs::File::open(&path).and_then(crate::manifest::inspect) {
                    if m.signature.as_ref().is_some_and(|s| s.public_key == key) {
                        names.push(m.name.clone());
                    }
                }
            }
        }
        entries.push(json!({"key": crate::manifest::hex(&key), "packages": names}));
    }
    Ok(Value::Array(entries))
}
