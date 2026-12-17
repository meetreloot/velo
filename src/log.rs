//! Best-effort diagnostic log in the data folder, rotated at 512 KiB (one backup kept).
use std::{fs, io::Write, path::PathBuf};
use windows_sys::Win32::{Foundation::SYSTEMTIME, System::SystemInformation::GetLocalTime};

const LIMIT: u64 = 512 * 1024;

fn path() -> Option<PathBuf> {
    Some(crate::desktop::config()?.with_file_name("velo.log"))
}

pub fn line(message: &str) {
    let Some(path) = path() else { return };
    let write = || -> std::io::Result<()> {
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        if fs::metadata(&path).is_ok_and(|m| m.len() > LIMIT) {
            let _ = fs::rename(&path, path.with_extension("log.1"));
        }
        let mut time: SYSTEMTIME = unsafe { std::mem::zeroed() };
        unsafe { GetLocalTime(&mut time) };
        let mut file = fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&path)?;
        writeln!(
            file,
            "{:04}-{:02}-{:02} {:02}:{:02}:{:02} {}",
            time.wYear, time.wMonth, time.wDay, time.wHour, time.wMinute, time.wSecond, message
        )
    };
    let _ = write();
}
