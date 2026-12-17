//! Only explicit UI actions can change the current user's shell preferences.
use crate::prefs::{Preference, PREFS, THEME};
use serde_json::{json, Value};
use std::{fs, io, path::PathBuf};
use windows_sys::Win32::UI::{
    Shell::{SHAppBarMessage, ABM_GETSTATE, ABM_SETSTATE, APPBARDATA},
    WindowsAndMessaging::{FindWindowW, HWND_BROADCAST, WM_SETTINGCHANGE},
};
use winreg::{enums::*, RegKey};

const HIDE: u32 = 1;

pub fn build() -> u32 {
    RegKey::predef(HKEY_LOCAL_MACHINE)
        .open_subkey(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion")
        .and_then(|key| key.get_value::<String, _>("CurrentBuildNumber"))
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0)
}

fn taskbar(change: Option<bool>) -> io::Result<bool> {
    // The shell receives an initialized APPBARDATA; preserve unrelated state bits.
    unsafe {
        let mut data: APPBARDATA = std::mem::zeroed();
        data.cbSize = std::mem::size_of::<APPBARDATA>() as u32;
        let class: Vec<u16> = "Shell_TrayWnd".encode_utf16().chain([0]).collect();
        data.hWnd = FindWindowW(class.as_ptr(), std::ptr::null());
        if data.hWnd.is_null() {
            return Err(io::Error::other("Taskbar not found"));
        }
        let state = SHAppBarMessage(ABM_GETSTATE, &mut data) as u32;
        if let Some(on) = change {
            data.lParam = ((state & !HIDE) | u32::from(on)) as isize;
            if SHAppBarMessage(ABM_SETSTATE, &mut data) == 0 {
                return Err(io::Error::other("Windows rejected the taskbar change"));
            }
        }
        Ok(state & HIDE != 0)
    }
}

impl Preference {
    fn read(&self) -> io::Result<Option<u32>> {
        if self.id == "hide" {
            return Ok(Some(u32::from(taskbar(None)?)));
        }
        match RegKey::predef(HKEY_CURRENT_USER)
            .open_subkey(self.key)
            .and_then(|k| k.get_value(self.value))
        {
            Ok(n) if self.valid(n) => Ok(Some(n)),
            Ok(_) => Err(io::Error::other("Non-standard parameter value")),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
            Err(e) => Err(e),
        }
    }

    fn write(&self, raw: Option<u32>) -> io::Result<()> {
        if self.id == "hide" {
            taskbar(Some(raw == Some(1)))?;
        } else {
            let (key, _) = RegKey::predef(HKEY_CURRENT_USER).create_subkey(self.key)?;
            match raw {
                Some(n) => key.set_value(self.value, &n)?,
                None => match key.delete_value(self.value) {
                    Err(e) if e.kind() == io::ErrorKind::NotFound => (),
                    other => other?,
                },
            }
            // Synchronous broadcast with a bounded wait: lParam is a UTF-16 string.
            let section = if self.key == THEME {
                "ImmersiveColorSet"
            } else {
                self.key
            };
            let wide: Vec<u16> = section.encode_utf16().chain([0]).collect();
            unsafe {
                use windows_sys::Win32::UI::WindowsAndMessaging::{
                    SendMessageTimeoutW, SMTO_ABORTIFHUNG,
                };
                SendMessageTimeoutW(
                    HWND_BROADCAST,
                    WM_SETTINGCHANGE,
                    0,
                    wide.as_ptr() as isize,
                    SMTO_ABORTIFHUNG,
                    100,
                    std::ptr::null_mut(),
                );
            }
        }
        if self.read()? != raw {
            return Err(io::Error::other("Change not confirmed by Windows"));
        }
        Ok(())
    }

    fn backup(&self) -> io::Result<PathBuf> {
        if let Some(root) = crate::desktop::portable() {
            // MachineGuid survives user renames and moving the portable folder between accounts.
            let guid: String = RegKey::predef(HKEY_LOCAL_MACHINE)
                .open_subkey(r"SOFTWARE\Microsoft\Cryptography")
                .and_then(|key| key.get_value("MachineGuid"))
                .map_err(|_| io::Error::other("Cannot read the machine identifier"))?;
            let id: String = guid
                .chars()
                .filter(|c| c.is_ascii_alphanumeric() || *c == '-')
                .take(64)
                .collect();
            if id.is_empty() {
                return Err(io::Error::other("Invalid machine identifier"));
            }
            return Ok(root
                .join("backups")
                .join(id)
                .join(format!("shell-{}.json", self.id)));
        }
        Ok(crate::desktop::config()
            .ok_or_else(|| io::Error::other("LOCALAPPDATA is unavailable"))?
            .with_file_name(format!("shell-{}.json", self.id)))
    }

    fn apply(&self, action: &str, path: &std::path::Path) -> io::Result<()> {
        let before = self.read()?;
        if action == "restore" {
            let original: Option<u32> = serde_json::from_slice(&fs::read(path)?)?;
            if original.is_some_and(|n| !self.valid(n)) || (self.id == "hide" && original.is_none())
            {
                return Err(io::Error::other("Invalid backup"));
            }
            self.write(original)?;
            return fs::remove_file(path);
        }
        if !matches!(action, "on" | "off") {
            return Err(io::Error::other("Unknown action"));
        }
        if !path.try_exists()? {
            let dir = path.parent().unwrap();
            fs::create_dir_all(dir)?;
            let mut tmp = tempfile::NamedTempFile::new_in(dir)?;
            serde_json::to_writer(&mut tmp, &before)?;
            tmp.persist_noclobber(path).map_err(|e| e.error)?;
        }
        self.write(Some(if action == "on" { self.on } else { self.off }))
    }
}

fn supported(version: u32, pref: &Preference) -> bool {
    version >= pref.build
        && !(matches!(pref.id, "seconds" | "labels") && (22000..22621).contains(&version))
}

pub fn handle(command: &str) -> Value {
    let version = build();
    let mut result = json!({});
    for pref in PREFS {
        if !supported(version, pref) {
            continue;
        }
        // Resolve the backup path once per parameter: in portable mode each
        // resolution reads the registry, and handle() used to do it three times.
        let backup = pref.backup();
        let has_backup = backup.as_ref().is_ok_and(|p| p.is_file());
        // Apply failures are reported per parameter so a restore-all run keeps every error.
        let mut failure = None;
        if command == "restore" && has_backup {
            if let Err(e) = pref.apply("restore", backup.as_ref().unwrap()) {
                failure = Some(e.to_string());
            }
        }
        if let Some((id, action)) = command.split_once(':') {
            if id == pref.id {
                match &backup {
                    Ok(path) => {
                        if let Err(e) = pref.apply(action, path) {
                            failure = Some(e.to_string());
                        }
                    }
                    Err(e) => failure = Some(e.to_string()),
                }
            }
        }
        if let Some(e) = &failure {
            crate::log::line(&format!("shell {} {command}: {e}", pref.id));
        }
        result[pref.id] = match pref.read() {
            Ok(raw) => json!({"on": raw.unwrap_or(pref.default) == pref.on,
                "backup": backup.as_ref().is_ok_and(|p| p.is_file())}),
            Err(err) => json!({"error": err.to_string()}),
        };
        if let Some(e) = failure {
            result[pref.id]["error"] = json!(e);
        }
        result[pref.id]["group"] = json!(pref.group);
        result[pref.id]["title"] = json!(pref.title);
        result[pref.id]["hint"] = json!(pref.hint);
    }
    result["order"] = json!(PREFS
        .iter()
        .filter(|p| supported(version, p))
        .map(|p| p.id)
        .collect::<Vec<_>>());
    result
}
