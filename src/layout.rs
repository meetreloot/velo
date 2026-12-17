//! Session-only window list. WebView receives indices, not native handles.
use crate::geometry::{transfer, zone, Rect};
use serde_json::{json, Value};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, RECT},
    Graphics::Gdi::{
        EnumDisplayMonitors, GetMonitorInfoW, MonitorFromWindow, HDC, HMONITOR, MONITORINFO,
        MONITOR_DEFAULTTONEAREST,
    },
    UI::WindowsAndMessaging::*,
};

#[derive(Default)]
pub struct Layout {
    windows: Vec<(HWND, u32, String)>,
    saved: Vec<(HWND, u32, RECT)>,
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
    if areas.len() < 2 {
        return None;
    }
    let current = monitor_work_area(hwnd)?;
    let index = areas.iter().position(|a| *a == current)?;
    let next = areas[(index + 1) % areas.len()];
    Some(to_win32(transfer(current, next, to_rect(rect))))
}

impl Layout {
    pub fn handle(&mut self, command: &str) -> Value {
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
                    self.saved.push((hwnd, pid, rect));
                    count += 1;
                    continue;
                }
                let target = match op {
                    "restore" => self
                        .saved
                        .iter()
                        .find(|w| w.0 == hwnd && w.1 == pid)
                        .map(|w| w.2),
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
        result["saved"] = json!(self.saved.len());
        result["count"] = json!(count);
        result["op"] = json!(command);
        result
    }
}
