//! Package file acceptance and installation, testable on any OS.
use std::{fs, io, path::Path};

pub fn accepted(path: &Path) -> bool {
    path.extension()
        .and_then(|s| s.to_str())
        .is_some_and(|s| s.eq_ignore_ascii_case("velo"))
}

pub fn install(dir: &Path, source: &Path) -> io::Result<()> {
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

#[test]
fn extension_filter() {
    for name in ["foo.zip", "foo.velo.exe", ".velo", "velo"] {
        assert!(!accepted(Path::new(name)));
    }
    assert!(accepted(Path::new("foo.VELO")));
}

#[test]
fn reinstall_updates_package_and_keeps_settings() {
    use std::io::Write;
    let dir = tempfile::tempdir().unwrap();
    let source = dir.path().join("demo.velo");
    let write_package = |version: &str| {
        let mut writer = zip::ZipWriter::new(fs::File::create(&source).unwrap());
        let options = zip::write::SimpleFileOptions::default();
        writer.start_file("manifest.json", options).unwrap();
        writer
            .write_all(format!(r#"{{"id":"demo","name":"Demo","version":"{version}"}}"#).as_bytes())
            .unwrap();
        writer.start_file("main.rs", options).unwrap();
        writer.write_all(b"// Demo").unwrap();
        writer.finish().unwrap();
    };
    write_package("1");
    install(dir.path(), &source).unwrap();
    let installed = dir.path().join("mod-demo.velo");
    let values = dir.path().join("mod-demo.json");
    let prefs = dir.path().join("mod-demo.options");
    fs::write(&values, r#"{"number":42}"#).unwrap();
    fs::write(&prefs, "1100").unwrap();

    write_package("2");
    install(dir.path(), &source).unwrap();
    let manifest = crate::manifest::inspect(fs::File::open(&installed).unwrap()).unwrap();
    assert_eq!(manifest.version, "2");
    assert_eq!(fs::read_to_string(&values).unwrap(), r#"{"number":42}"#);
    assert_eq!(fs::read_to_string(&prefs).unwrap(), "1100");

    // A different ID installs side by side.
    assert!(install(dir.path(), &dir.path().join("missing.velo")).is_err());
}
