//! Window list for the current session; snapshots persist across sessions and
//! match windows by process image name and title. WebView receives indices, not handles.
use crate::geometry::{next_index, transfer, zone, Rect};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::path::PathBuf;
use windows_sys::Win32::{
    Foundation::{CloseHandle, HWND, LPARAM, RECT},
    Graphics::Gdi::{
        EnumDisplayMonitors, GetMonitorInfoW, MonitorFromWindow, HDC, HMONITOR, MONITORINFO,
        MONITOR_DEFAULTTONEAREST,
    },
    System::Threading::{
        OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION,
    },
    UI::WindowsAndMessaging::*,
};

#[derive(Serialize, Deserialize)]
struct SavedWindow {
    exe: String,
    title: String,
    rect: [i32; 4],
}

#[derive(Default)]
pub struct Layout {
    windows: Vec<(HWND, u32, String)>,
    saved: Vec<SavedWindow>,
    loaded: bool,
}

fn to_rect(r: RECT) -> Rect {
    Rect {
        left: r.left,
        top: r.top,
        right: r.right,
        bottom: r.bottom,
    }
}

fn to_win32(r: Rect) -> RECT {
    RECT {
        left: r.left,
        top: r.top,
        right: r.right,
        bottom: r.bottom,
    }
}

fn snapshot_path() -> Option<PathBuf> {
    Some(crate::desktop::config()?.with_file_name("layout.v1"))
}

fn process_name(pid: u32) -> Option<String> {
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return None;
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(handle);
        if ok == 0 {
            return None;
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        Some(
            path.rsplit('\\')
                .next()
                .unwrap_or(&path)
                .to_ascii_lowercase(),
        )
    }
}

unsafe extern "system" fn collect(hwnd: HWND, data: LPARAM) -> i32 {
    let mut pid = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == 0
        || pid == std::process::id()
        || IsWindowVisible(hwnd) == 0
        || hwnd == GetShellWindow()
        || GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW != 0
        || GetWindowLongW(hwnd, GWL_STYLE) as u32 & WS_CAPTION != WS_CAPTION
    {
        return 1;
    }
    let mut buf = [0u16; 512];
    let n = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
    if n > 0 {
        let list = &mut *(data as *mut Layout);
        list.windows
            .push((hwnd, pid, String::from_utf16_lossy(&buf[..n as usize])));
    }
    1
}

unsafe extern "system" fn collect_monitors(
    monitor: HMONITOR,
    _: HDC,
    _: *mut RECT,
    data: LPARAM,
) -> i32 {
    let mut info: MONITORINFO = std::mem::zeroed();
    info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
    if GetMonitorInfoW(monitor, &mut info) != 0 {
        let areas = &mut *(data as *mut Vec<Rect>);
        areas.push(to_rect(info.rcWork));
    }
    1
}

/// Work areas of all monitors, ordered left-to-right then top-to-bottom.
fn work_areas() -> Vec<Rect> {
    let mut areas: Vec<Rect> = Vec::new();
    unsafe {
        EnumDisplayMonitors(
            std::ptr::null_mut(),
            std::ptr::null(),
            Some(collect_monitors),
            &mut areas as *mut Vec<Rect> as LPARAM,
        );
    }
    areas.sort_by_key(|r| (r.left, r.top));
    areas
}

fn monitor_work_area(hwnd: HWND) -> Option<Rect> {
    unsafe {
        let mut info: MONITORINFO = std::mem::zeroed();
        info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
        (GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info) != 0)
            .then(|| to_rect(info.rcWork))
    }
}

/// Target rectangle for the window on the monitor after its current one (cyclic).
fn next_monitor_target(hwnd: HWND, rect: RECT) -> Option<RECT> {
    let areas = work_areas();
    let current = monitor_work_area(hwnd)?;
    let next = areas[next_index(&areas, current)?];
    Some(to_win32(transfer(current, next, to_rect(rect))))
}

impl Layout {
    pub fn handle(&mut self, command: &str) -> Value {
        if !self.loaded {
            self.saved = snapshot_path()
                .and_then(|p| std::fs::read(p).ok())
                .and_then(|data| serde_json::from_slice(&data).ok())
                .unwrap_or_default();
            self.loaded = true;
        }
        // EnumWindows calls collect synchronously. Revalidate against a fresh enumeration
        // before moving a window, as it may have closed since the previous refresh.
        let pick = command.split_once(':').and_then(|(op, index)| {
            let &(hwnd, pid, _) = self.windows.get(index.parse::<usize>().ok()?)?;
            Some((op, hwnd, pid))
        });
        self.windows.clear();
        unsafe {
            EnumWindows(Some(collect), self as *mut Self as LPARAM);
        }
        let mut result = json!({"titles": self.windows.iter().map(|w| &w.2).collect::<Vec<_>>()});
        let mut count = 0;
        if command == "save" {
            self.saved.clear();
        }
        let mut used = vec![false; self.saved.len()];
        for (i, &(hwnd, pid, _)) in self.windows.iter().enumerate() {
            let op = match pick {
                Some((op, h, p)) if hwnd == h && pid == p => {
                    result["selected"] = json!(i);
                    op
                }
                None if matches!(command, "save" | "restore") => command,
                _ => continue,
            };
            unsafe {
                if op == "pin" || op == "unpin" {
                    let order = if op == "pin" {
                        HWND_TOPMOST
                    } else {
                        HWND_NOTOPMOST
                    };
                    if SetWindowPos(
                        hwnd,
                        order,
                        0,
                        0,
                        0,
                        0,
                        SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE,
                    ) != 0
                    {
                        count += 1;
                    }
                    continue;
                }
                if IsIconic(hwnd) != 0 || IsZoomed(hwnd) != 0 {
                    continue;
                }
                let mut rect = std::mem::zeroed();
                if GetWindowRect(hwnd, &mut rect) == 0 {
                    continue;
                }
                if op == "save" {
                    self.saved.push(SavedWindow {
                        exe: process_name(pid).unwrap_or_default(),
                        title: self.windows[i].2.clone(),
                        rect: [rect.left, rect.top, rect.right, rect.bottom],
                    });
                    count += 1;
                    continue;
                }
                let target = match op {
                    "restore" => {
                        let exe = process_name(pid).unwrap_or_default();
                        self.saved
                            .iter()
                            .enumerate()
                            .find(|(j, w)| {
                                !used[*j] && w.exe == exe && w.title == self.windows[i].2
                            })
                            .map(|(j, w)| {
                                used[j] = true;
                                RECT {
                                    left: w.rect[0],
                                    top: w.rect[1],
                                    right: w.rect[2],
                                    bottom: w.rect[3],
                                }
                            })
                    }
                    "monitor" => next_monitor_target(hwnd, rect),
                    _ => monitor_work_area(hwnd)
                        .and_then(|area| zone(area, to_rect(rect), op))
                        .map(to_win32),
                };
                if let Some(r) = target {
                    if SetWindowPos(
                        hwnd,
                        std::ptr::null_mut(),
                        r.left,
                        r.top,
                        r.right - r.left,
                        r.bottom - r.top,
                        SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS,
                    ) != 0
                    {
                        count += 1;
                    }
                }
            }
        }
        if command == "save" {
            if let Some(path) = snapshot_path() {
                let write = std::fs::create_dir_all(path.parent().unwrap())
                    .and_then(|_| serde_json::to_vec(&self.saved).map_err(std::io::Error::other))
                    .and_then(|data| std::fs::write(&path, data));
                if let Err(err) = write {
                    crate::log::line(&format!("cannot save the window layout: {err}"));
                }
            }
        }
        result["saved"] = json!(self.saved.len());
        result["count"] = json!(count);
        result["op"] = json!(command);
        result
    }
}
