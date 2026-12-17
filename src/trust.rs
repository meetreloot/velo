//! Pinned signing keys: data only, testable on any OS.
use std::{fs, io, path::Path};

pub fn load(path: &Path) -> Vec<[u8; 32]> {
    let list: Vec<String> = fs::read(path)
        .ok()
        .and_then(|data| serde_json::from_slice(&data).ok())
        .unwrap_or_default();
    list.iter()
        .filter_map(|s| crate::manifest::unhex_public(s))
        .filter_map(|bytes| bytes.try_into().ok())
        .collect()
}

pub fn save(path: &Path, keys: &[[u8; 32]]) -> io::Result<()> {
    let list: Vec<String> = keys.iter().map(|k| crate::manifest::hex(k)).collect();
    fs::write(path, serde_json::to_vec(&list)?)
}

pub fn pin(path: &Path, key: [u8; 32]) -> io::Result<Vec<[u8; 32]>> {
    let mut keys = load(path);
    if !keys.contains(&key) {
        keys.push(key);
        save(path, &keys)?;
    }
    Ok(keys)
}

/// Returns whether a key was actually removed.
pub fn revoke(path: &Path, hex_key: &str) -> io::Result<bool> {
    let bytes = crate::manifest::unhex_public(hex_key)
        .ok_or_else(|| io::Error::other("Invalid key format"))?;
    let key: [u8; 32] = bytes.try_into().unwrap();
    let mut keys = load(path);
    let before = keys.len();
    keys.retain(|k| k != &key);
    if keys.len() == before {
        return Ok(false);
    }
    save(path, &keys)?;
    Ok(true)
}

#[test]
fn pin_load_and_revoke_roundtrip() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("trusted-keys.json");
    let key = [7u8; 32];
    assert!(load(&path).is_empty());
    pin(&path, key).unwrap();
    pin(&path, key).unwrap(); // duplicates are ignored
    assert_eq!(load(&path), vec![key]);
    assert!(!revoke(&path, &crate::manifest::hex(&[9u8; 32])).unwrap());
    assert!(revoke(&path, &crate::manifest::hex(&key)).unwrap());
    assert!(load(&path).is_empty());
    assert!(revoke(&path, "not-hex").is_err());
}
