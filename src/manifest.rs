use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{
    collections::HashSet,
    fs::File,
    io::{self, Read},
};

pub const LIMIT: u64 = 8 * 1024 * 1024;

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Manifest {
    pub id: String,
    #[serde(default)]
    desktop: std::collections::BTreeMap<String, bool>,
    #[serde(skip)]
    pub wasm: Vec<u8>,
    #[serde(default)]
    author: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    category: String,
    #[serde(default)]
    pub min_build: u32,
    name: String,
    version: String,
    #[serde(default)]
    architecture: String,
    #[serde(default)]
    include: Vec<String>,
    #[serde(default)]
    exclude: Vec<String>,
    #[serde(default)]
    compiler_options: Vec<String>,
    #[serde(default)]
    pub settings: Vec<Setting>,
}

#[derive(Deserialize, Serialize)]
pub struct Setting {
    pub key: String,
    #[serde(rename = "type")]
    kind: String,
    pub default: Value,
    #[serde(default)]
    title: String,
    #[serde(default)]
    description: String,
    #[serde(default)]
    min: i32,
    #[serde(default)]
    max: i32,
    #[serde(default)]
    options: Vec<String>,
}

impl Setting {
    pub fn accepts(&self, value: &Value) -> bool {
        match self.kind.as_str() {
            "slider" => {
                self.min < self.max
                    && value
                        .as_i64()
                        .is_some_and(|n| (self.min as i64..=self.max as i64).contains(&n))
            }
            "select" => {
                self.options.len() <= 64
                    && value
                        .as_str()
                        .is_some_and(|v| v.len() <= 4096 && self.options.iter().any(|s| s == v))
            }
            "color" => value.as_str().is_some_and(|v| {
                v.len() == 7 && v.starts_with('#') && v[1..].bytes().all(|b| b.is_ascii_hexdigit())
            }),
            "boolean" => value.is_boolean(),
            "integer" | "int" => value.as_i64().is_some_and(|n| i32::try_from(n).is_ok()),
            "string" => value.as_str().is_some_and(|v| v.len() <= 4096),
            _ => false,
        }
    }
}

fn identifier(s: &str) -> bool {
    (1..=64).contains(&s.len())
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_-".contains(&b))
}

fn parse(bytes: &[u8]) -> io::Result<Manifest> {
    let m: Manifest = serde_json::from_slice(bytes)?;
    let mut keys = HashSet::new();
    if m.desktop.keys().any(|k| !crate::prefs::known(k))
        || !identifier(&m.id)
        || m.name.trim().is_empty()
        || m.name.len() > 256
        || m.version.trim().is_empty()
        || m.version.len() > 64
        || m.settings.len() > 64
        || m.settings
            .iter()
            .any(|s| !identifier(&s.key) || !keys.insert(&s.key) || !s.accepts(&s.default))
    {
        return Err(io::Error::other("Invalid manifest.json fields"));
    }
    Ok(m)
}

pub fn inspect(file: File) -> io::Result<Manifest> {
    if file.metadata()?.len() > LIMIT {
        return Err(io::Error::other("Archive exceeds 8 MiB"));
    }
    let mut archive = zip::ZipArchive::new(file).map_err(io::Error::other)?;
    if archive.len() > 128 {
        return Err(io::Error::other("Too many files"));
    }
    let mut manifest = None;
    let mut wasm = Vec::new();
    let mut main = false;
    let mut remaining = LIMIT;
    let mut seen = HashSet::new();
    for i in 0..archive.len() {
        let file = archive.by_index(i).map_err(io::Error::other)?;
        let name = file.name().to_owned();
        let lib = name.starts_with("lib/") && name.ends_with(".rs");
        if !seen.insert(name.to_ascii_lowercase())
            || file.is_symlink()
            || name
                .trim_end_matches('/')
                .split('/')
                .any(|part| matches!(part, "" | "." | ".."))
            || name.contains(['\\', ':'])
            || !(lib
                || matches!(
                    name.as_str(),
                    "lib/" | "main.wasm" | "main.rs" | "hooks.rs" | "settings.rs" | "manifest.json"
                ))
        {
            return Err(io::Error::other("Disallowed file in .velo"));
        }
        let limit = if name == "manifest.json" {
            remaining.min(65536)
        } else if name == "main.wasm" {
            remaining.min(524288)
        } else {
            remaining
        };
        if file.size() > limit {
            return Err(io::Error::other("Unpack limit exceeded"));
        }
        let mut reader = file.take(limit + 1);
        let size = if name == "main.wasm" {
            reader.read_to_end(&mut wasm)?;
            if !wasm.starts_with(b"\0asm\x01\0\0\0") {
                return Err(io::Error::other("Invalid main.wasm"));
            }
            wasm.len() as u64
        } else if name == "manifest.json" {
            let mut bytes = Vec::new();
            reader.read_to_end(&mut bytes)?;
            manifest = Some(parse(&bytes)?);
            bytes.len() as u64
        } else {
            io::copy(&mut reader, &mut io::sink())?
        };
        if size > limit {
            return Err(io::Error::other("Unpack limit exceeded"));
        }
        remaining -= size;
        main |= name == "main.rs" && size > 0;
    }
    if !main {
        return Err(io::Error::other("Missing non-empty main.rs"));
    }
    let mut result = manifest.ok_or_else(|| io::Error::other("Missing manifest.json"))?;
    result.wasm = wasm;
    Ok(result)
}

#[test]
fn validates_defaults() {
    let data = r#"{"id":"demo","name":"Demo","version":"1","settings":[{"key":"on","type":"boolean","default":true}]}"#;
    assert!(parse(data.as_bytes()).is_ok());
    assert!(parse(data.replace("true", "1").as_bytes()).is_err());
    assert!(parse(data.replace("demo", "../demo").as_bytes()).is_err());
}

#[test]
fn checks_container_before_install() {
    use std::io::Write;
    for (name, valid) in [
        ("main.rs", true),
        ("../main.rs", false),
        ("hooks.rs", false),
    ] {
        let temp = tempfile::NamedTempFile::new().unwrap();
        let mut writer = zip::ZipWriter::new(temp.reopen().unwrap());
        let options = zip::write::SimpleFileOptions::default();
        writer.start_file("manifest.json", options).unwrap();
        writer
            .write_all(br#"{"id":"demo","name":"Demo","version":"1"}"#)
            .unwrap();
        writer.start_file(name, options).unwrap();
        writer.write_all(b"// Demo").unwrap();
        writer.finish().unwrap();
        assert_eq!(inspect(temp.reopen().unwrap()).is_ok(), valid);
    }
}

#[test]
fn rich_fields_are_validated() {
    let raw = r##"{"id":"style","version":"1","name":"Style","desktop":{"files":true},"settings":[
        {"key":"scale","type":"slider","min":10,"max":100,"default":50},
        {"key":"tone","type":"color","default":"#12ffAB"},
        {"key":"mode","type":"select","options":["A","B"],"default":"A"}]}"##;
    let m = parse(raw.as_bytes()).unwrap();
    assert!(!m.settings[0].accepts(&Value::from(101)));
    assert!(!m.settings[1].accepts(&Value::from("#gggggg")));
    assert!(!m.settings[2].accepts(&Value::from("C")));
    assert!(parse(raw.replace("files", "unsupported").as_bytes()).is_err());
}

#[test]
fn example_package_is_valid() {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/examples/focus.velo");
    let m = inspect(File::open(path).unwrap()).unwrap();
    assert_eq!(m.id, "focus");
    assert!(m.wasm.is_empty());
}
