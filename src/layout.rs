//! Session-only window list. WebView receives indices, not native handles.
use serde_json::{json, Value};
use windows_sys::Win32::{
    Foundation::{HWND, LPARAM, RECT},
    Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST},
    UI::WindowsAndMessaging::*,
};

#[derive(Default)]
pub struct Layout {
    windows: Vec<(HWND, u32, String)>,
    saved: Vec<(HWND, u32, RECT)>,
}

unsafe extern "system" fn collect(hwnd: HWND, data: LPARAM) -> i32 {
    let mut pid = 0;
    GetWindowThreadProcessId(hwnd, &mut pid);
    if pid == 0 || pid == std::process::id() || IsWindowVisible(hwnd) == 0
        || hwnd == GetShellWindow() || GetWindowLongW(hwnd, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW != 0
        || GetWindowLongW(hwnd, GWL_STYLE) as u32 & WS_CAPTION != WS_CAPTION { return 1; }
    let mut buf = [0u16; 512];
    let n = GetWindowTextW(hwnd, buf.as_mut_ptr(), buf.len() as i32);
    if n > 0 {
        let list = &mut *(data as *mut Layout);
        list.windows.push((hwnd, pid, String::from_utf16_lossy(&buf[..n as usize])));
    }
    1
}

fn zone(area: RECT, rect: RECT, command: &str) -> Option<RECT> {
    let mid = (area.left + area.right) / 2;
    let half = (area.top + area.bottom) / 2;
    let mut r = area;
    match command {
        "left" => r.right = mid,
        "right" => r.left = mid,
        "top" => r.bottom = half,
        "bottom" => r.top = half,
        "center" => {
            let w = (rect.right - rect.left).min(area.right - area.left);
            let h = (rect.bottom - rect.top).min(area.bottom - area.top);
            r.left = area.left + (area.right - area.left - w) / 2;
            r.top = area.top + (area.bottom - area.top - h) / 2;
            r.right = r.left + w;
            r.bottom = r.top + h;
        }
        _ => return None,
    }
    Some(r)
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
        unsafe { EnumWindows(Some(collect), self as *mut Self as LPARAM); }
        let mut result = json!({"titles": self.windows.iter().map(|w| &w.2).collect::<Vec<_>>()});
        let mut count = 0;
        if command == "save" { self.saved.clear(); }
        for (i, &(hwnd, pid, _)) in self.windows.iter().enumerate() {
            let op = match pick {
                Some((op, h, p)) if hwnd == h && pid == p => { result["selected"] = json!(i); op }
                None if matches!(command, "save" | "restore") => command,
                _ => continue,
            };
            unsafe {
                if op == "pin" || op == "unpin" {
                    let order = if op == "pin" { HWND_TOPMOST } else { HWND_NOTOPMOST };
                    if SetWindowPos(hwnd, order, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) != 0 { count += 1; }
                    continue;
                }
                if IsIconic(hwnd) != 0 || IsZoomed(hwnd) != 0 { continue; }
                let mut rect = std::mem::zeroed();
                if GetWindowRect(hwnd, &mut rect) == 0 { continue; }
                if op == "save" { self.saved.push((hwnd, pid, rect)); count += 1; continue; }
                let mut info: MONITORINFO = std::mem::zeroed();
                info.cbSize = std::mem::size_of::<MONITORINFO>() as u32;
                if GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut info) == 0 { continue; }
                let target = if op == "restore" {
                    self.saved.iter().find(|w| w.0 == hwnd && w.1 == pid).map(|w| w.2)
                } else { zone(info.rcWork, rect, op) };
                if let Some(r) = target {
                    if SetWindowPos(hwnd, std::ptr::null_mut(), r.left, r.top, r.right-r.left, r.bottom-r.top,
                        SWP_NOZORDER | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS) != 0 { count += 1; }
                }
            }
        }
        result["saved"] = json!(self.saved.len());
        result["count"] = json!(count);
        result["op"] = json!(command);
        result
    }
}

#[test]
fn negative_monitor_coordinates() {
    let area = RECT { left: -1920, top: 0, right: 0, bottom: 1040 };
    let left = zone(area, area, "left").unwrap();
    assert_eq!((left.left, left.right), (-1920, -960));
    assert!(zone(area, area, "unknown").is_none());
}
