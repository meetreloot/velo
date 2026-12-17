use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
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
    pub name: String,
    pub version: String,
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
    #[serde(skip)]
    pub signature: Option<Signature>,
    #[serde(skip)]
    signed_digest: Option<[u8; 32]>,
}

/// Optional Ed25519 signature over every other entry of the package.
#[derive(Clone)]
pub struct Signature {
    pub key_id: String,
    pub public_key: [u8; 32],
    signature: [u8; 64],
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn unhex(s: &str, len: usize) -> Option<Vec<u8>> {
    if s.len() != len * 2 || !s.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    (0..len)
        .map(|i| u8::from_str_radix(&s[i * 2..i * 2 + 2], 16).ok())
        .collect()
}

/// Decode a pinned public key from its hex representation.
pub fn unhex_public(s: &str) -> Option<Vec<u8>> {
    unhex(s, 32)
}

fn parse_signature(bytes: &[u8]) -> io::Result<Signature> {
    let v: Value = serde_json::from_slice(bytes)?;
    let key_id = v["keyId"].as_str().unwrap_or_default();
    let public_key = unhex(v["publicKey"].as_str().unwrap_or_default(), 32);
    let signature = unhex(v["signature"].as_str().unwrap_or_default(), 64);
    match (identifier(key_id), public_key, signature) {
        (true, Some(key), Some(sig)) => Ok(Signature {
            key_id: key_id.to_string(),
            public_key: key.try_into().unwrap(),
            signature: sig.try_into().unwrap(),
        }),
        _ => Err(io::Error::other("Invalid signature.json")),
    }
}

/// "unsigned", "trusted", "untrusted" (valid signature, key not pinned) or "invalid".
pub fn signature_status(m: &Manifest, trusted: &[[u8; 32]]) -> &'static str {
    let Some(sig) = &m.signature else {
        return "unsigned";
    };
    let Some(digest) = m.signed_digest else {
        return "invalid";
    };
    let Ok(key) = ed25519_dalek::VerifyingKey::from_bytes(&sig.public_key) else {
        return "invalid";
    };
    if key
        .verify_strict(
            &digest,
            &ed25519_dalek::Signature::from_bytes(&sig.signature),
        )
        .is_err()
    {
        return "invalid";
    }
    if trusted.contains(&sig.public_key) {
        "trusted"
    } else {
        "untrusted"
    }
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
    let mut signature = None;
    let mut wasm = Vec::new();
    let mut main = false;
    let mut remaining = LIMIT;
    let mut seen = HashSet::new();
    let mut digests: Vec<(String, [u8; 32])> = Vec::new();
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
                    "lib/"
                        | "main.wasm"
                        | "main.rs"
                        | "hooks.rs"
                        | "settings.rs"
                        | "manifest.json"
                        | "signature.json"
                ))
        {
            return Err(io::Error::other("Disallowed file in .velo"));
        }
        let limit = if name == "manifest.json" {
            remaining.min(65536)
        } else if name == "main.wasm" {
            remaining.min(524288)
        } else if name == "signature.json" {
            remaining.min(4096)
        } else {
            remaining
        };
        if file.size() > limit {
            return Err(io::Error::other("Unpack limit exceeded"));
        }
        let mut reader = file.take(limit + 1);
        let mut hasher = Sha256::new();
        let size = if name == "main.wasm" {
            reader.read_to_end(&mut wasm)?;
            if !wasm.starts_with(b"\0asm\x01\0\0\0") {
                return Err(io::Error::other("Invalid main.wasm"));
            }
            hasher.update(&wasm);
            wasm.len() as u64
        } else if name == "manifest.json" {
            let mut bytes = Vec::new();
            reader.read_to_end(&mut bytes)?;
            manifest = Some(parse(&bytes)?);
            hasher.update(&bytes);
            bytes.len() as u64
        } else if name == "signature.json" {
            let mut bytes = Vec::new();
            reader.read_to_end(&mut bytes)?;
            signature = Some(parse_signature(&bytes)?);
            bytes.len() as u64
        } else {
            io::copy(&mut reader, &mut hasher)?
        };
        if size > limit {
            return Err(io::Error::other("Unpack limit exceeded"));
        }
        remaining -= size;
        main |= name == "main.rs" && size > 0;
        if name != "signature.json" {
            digests.push((name, hasher.finalize().into()));
        }
    }
    if !main {
        return Err(io::Error::other("Missing non-empty main.rs"));
    }
    let mut result = manifest.ok_or_else(|| io::Error::other("Missing manifest.json"))?;
    result.wasm = wasm;
    if let Some(sig) = signature {
        // The signed message covers names and content digests of all other entries.
        digests.sort_by(|a, b| a.0.cmp(&b.0));
        let mut message = Sha256::new();
        message.update(b"velo-package-v1\0");
        for (name, digest) in &digests {
            message.update(name.as_bytes());
            message.update([0]);
            message.update(digest);
        }
        result.signed_digest = Some(message.finalize().into());
        result.signature = Some(sig);
    }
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
    // Signed by the CLI with the published example key; verifies the cross-toolchain scheme.
    let key: [u8; 32] =
        unhex_public("b0e26fb5a77bd75589b4d17375f238e4ae34ce38b92e20b6864c4338c3771af7")
            .unwrap()
            .try_into()
            .unwrap();
    assert_eq!(signature_status(&m, &[key]), "trusted");
    assert_eq!(signature_status(&m, &[]), "untrusted");
}

#[test]
fn signatures_are_verified_against_pinned_keys() {
    use ed25519_dalek::Signer;
    use std::io::Write;
    let signing = ed25519_dalek::SigningKey::from_bytes(&[7u8; 32]);
    let public = signing.verifying_key().to_bytes();

    let build = |tamper: bool| {
        let entries: Vec<(&str, Vec<u8>)> = vec![
            (
                "manifest.json",
                br#"{"id":"demo","name":"Demo","version":"1"}"#.to_vec(),
            ),
            ("main.rs", b"// Demo".to_vec()),
        ];
        let mut message = Sha256::new();
        message.update(b"velo-package-v1\0");
        let mut sorted = entries.clone();
        sorted.sort_by(|a, b| a.0.cmp(b.0));
        for (name, bytes) in &sorted {
            message.update(name.as_bytes());
            message.update([0]);
            message.update(Sha256::digest(bytes));
        }
        let sig = signing.sign(&message.finalize());
        let signature_json = format!(
            r#"{{"keyId":"demo-key","publicKey":"{}","signature":"{}"}}"#,
            hex(&public),
            hex(&sig.to_bytes())
        );
        // The archive may deviate from what was signed; the signature stays the same.
        let mut packed = entries;
        if tamper {
            packed[1].1 = b"// Tampered".to_vec();
        }
        let temp = tempfile::NamedTempFile::new().unwrap();
        let mut writer = zip::ZipWriter::new(temp.reopen().unwrap());
        let options = zip::write::SimpleFileOptions::default();
        for (name, bytes) in &packed {
            writer.start_file(*name, options).unwrap();
            writer.write_all(bytes).unwrap();
        }
        writer.start_file("signature.json", options).unwrap();
        writer.write_all(signature_json.as_bytes()).unwrap();
        writer.finish().unwrap();
        temp
    };

    let honest = inspect(build(false).reopen().unwrap()).unwrap();
    assert_eq!(signature_status(&honest, &[public]), "trusted");
    assert_eq!(signature_status(&honest, &[[9u8; 32]]), "untrusted");
    let tampered = inspect(build(true).reopen().unwrap()).unwrap();
    assert_eq!(signature_status(&tampered, &[public]), "invalid");
}
