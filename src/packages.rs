use serde_json::{json, Value};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

fn accepted(path: &Path) -> bool {
    path.extension()
        .and_then(|s| s.to_str())
        .is_some_and(|s| s.eq_ignore_ascii_case("velo"))
}

fn install(dir: &Path, source: &Path) -> io::Result<()> {
    if !accepted(source) || !source.is_file() {
        return Err(io::Error::other("Select a .velo file"));
    }
    use std::io::Read;
    let mut input = fs::File::open(source)?.take(crate::manifest::LIMIT + 1);
    let mut temp = tempfile::NamedTempFile::new_in(dir)?;
    io::copy(&mut input, &mut temp)?;
    let manifest = crate::manifest::inspect(temp.reopen()?)?;
    let dest = dir.join(format!("mod-{}.velo", manifest.id.to_ascii_lowercase()));
    // Reinstalling the same ID updates the package; .json values and .options flags are kept.
    match temp.persist_noclobber(&dest) {
        Err(e) if e.error.kind() == io::ErrorKind::AlreadyExists => {
            e.file.persist(&dest).map_err(|e| e.error)
        }
        other => other.map_err(|e| e.error),
    }?;
    Ok(())
}

pub fn handle(action: &str, picked: Option<PathBuf>) -> io::Result<Value> {
    let dir = super::desktop::config()
        .ok_or_else(|| io::Error::other("LOCALAPPDATA is unavailable"))?
        .with_file_name("extensions");
    fs::create_dir_all(&dir)?;
    if action == "install" {
        if let Some(path) = picked {
            install(&dir, &path)?;
        }
    }
    let enabled = super::desktop::config()
        .and_then(|p| fs::read_to_string(p).ok())
        .filter(|s| super::desktop::valid(s))
        .is_none_or(|s| s.starts_with('1'));
    let build = crate::shell::build();
    let mut entries = Vec::new();
    let mut handled = matches!(action, "list" | "install" | "startup");
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        if !accepted(&path) || !entry.file_type()?.is_file() {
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
            handled = true;
            continue;
        }
        let manifest = match fs::File::open(&path).and_then(crate::manifest::inspect) {
            Ok(m) => m,
            Err(err) => {
                entries.push(json!({"name": name, "error": err.to_string()}));
                continue;
            }
        };
        if manifest.min_build > build {
            entries.push(json!({"name": name, "error": format!("Requires Windows build {} or newer", manifest.min_build)}));
            continue;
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
        let flags = fs::read_to_string(prefs)
            .ok()
            .filter(|v| super::desktop::valid(v))
            .unwrap_or_else(|| "1000".into());
        let runnable = !manifest.wasm.is_empty();
        let manual = action.strip_prefix("run:") == Some(name);
        let auto = action == "startup" && flags.starts_with("11");
        let mut item = json!({"name": name, "flags": flags, "manifest": manifest,
                              "values": settings, "runnable": runnable});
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
            match crate::runtime::run(&manifest.wasm, input) {
                Ok(text) => item["output"] = Value::String(text),
                Err(err) => item["failure"] = Value::String(err),
            }
        }
        entries.push(item);
    }
    if !handled {
        return Err(io::Error::other("Extension not found"));
    }
    Ok(Value::Array(entries))
}

#[test]
fn extension_filter() {
    for name in ["foo.zip", "foo.velo.exe", ".velo", "velo"] {
        assert!(!accepted(Path::new(name)));
    }
    assert!(accepted(Path::new("foo.VELO")));
}
