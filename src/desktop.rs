use std::{fs, path::PathBuf, process::Command, sync::mpsc};
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::ActiveEventLoop,
    window::{Window, WindowId, WindowLevel},
};
use wry::{WebView, WebViewBuilder};

// Registry work, package inspection and WASM runs happen on a single worker thread
// so the event loop (and the WebView) never blocks. Results return as user events.
pub enum Job {
    Shell(String),
    Packages(String, Option<PathBuf>),
    Keys(String),
    UpdateCheck,
}

pub struct App {
    pub proxy: winit::event_loop::EventLoopProxy<String>,
    // Drop the webview before its parent window.
    pub view: Option<WebView>,
    pub context: Option<wry::WebContext>,
    pub layout: crate::layout::Layout,
    pub window: Option<Window>,
    pub worker: Option<mpsc::Sender<Job>>,
}

/// Returns false when another Velo instance already owns the session mutex;
/// in that case the running instance is asked to bring its window to the front.
pub fn single_instance() -> bool {
    use windows_sys::Win32::{
        Foundation::{GetLastError, ERROR_ALREADY_EXISTS},
        System::Threading::{CreateEventW, CreateMutexW, SetEvent},
    };
    unsafe {
        let name: Vec<u16> = "Local\\Velo.SingleInstance"
            .encode_utf16()
            .chain([0])
            .collect();
        let handle = CreateMutexW(std::ptr::null(), 0, name.as_ptr());
        if handle.is_null() {
            return true;
        }
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let event: Vec<u16> = ACTIVATE_EVENT.encode_utf16().chain([0]).collect();
            let handle = CreateEventW(std::ptr::null(), 0, 0, event.as_ptr());
            if !handle.is_null() {
                SetEvent(handle);
            }
            return false;
        }
        // The handle is never closed; Windows releases the mutex when the process exits.
        true
    }
}

const ACTIVATE_EVENT: &str = "Local\\Velo.Activate";

/// Last-resort error reporting: with panic=abort and no console the user would
/// otherwise see the process simply disappear.
pub fn fatal(message: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
    crate::log::line(&format!("fatal: {message}"));
    let text: Vec<u16> = message.encode_utf16().chain([0]).collect();
    let title: Vec<u16> = "Velo".encode_utf16().chain([0]).collect();
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}

impl App {
    fn dispatch(&self, job: Job) {
        if let Some(worker) = &self.worker {
            let _ = worker.send(job);
        }
    }

    fn evaluate(&self, script: String) {
        if let Some(view) = &self.view {
            let _ = view.evaluate_script(&script);
        }
    }

    /// Theme actions run on the UI thread: the files are tiny and the native
    /// file dialogs must stay here anyway.
    fn theme(&self, action: &str, host: &Window) {
        use crate::theme::{Store, Theme};
        if let Some(payload) = action.strip_prefix("save:") {
            let ok = Store::parse(payload).is_some_and(|store| crate::theme::save(&store).is_ok());
            if !ok {
                crate::log::line("theme save rejected or failed");
            }
            self.evaluate(format!("themeSaved({ok})"));
            return;
        }
        if action == "import" {
            let Some(path) = rfd::FileDialog::new()
                .set_parent(host)
                .add_filter("Velo theme", &["json"])
                .pick_file()
            else {
                return;
            };
            let result = (|| -> Result<Store, String> {
                let data = fs::read(&path).map_err(|e| e.to_string())?;
                if data.len() > 64 * 1024 {
                    return Err("Theme file is too large".into());
                }
                let theme: Theme = serde_json::from_slice(&data)
                    .map_err(|_| "Not a Velo theme file".to_string())?;
                if !theme.valid() || crate::theme::is_builtin(&theme.name) {
                    return Err("Invalid theme name or colors".into());
                }
                let mut store = crate::theme::load();
                store.custom.retain(|t| t.name != theme.name);
                if store.custom.len() >= crate::theme::MAX_CUSTOM {
                    return Err("Theme limit reached; delete a theme first".into());
                }
                store.custom.push(theme.clone());
                store.active = theme.name;
                crate::theme::save(&store).map_err(|e| e.to_string())?;
                Ok(store)
            })();
            let script = match result {
                Ok(store) => format!(
                    "themeChanged({})",
                    serde_json::to_string(&store).unwrap_or_default()
                ),
                Err(err) => format!("themeChanged({})", serde_json::json!(err)),
            };
            self.evaluate(script);
            return;
        }
        if let Some(name) = action.strip_prefix("export:") {
            let Some(theme) = crate::theme::load().find(name) else {
                self.evaluate("themeExported(false)".into());
                return;
            };
            let Some(path) = rfd::FileDialog::new()
                .set_parent(host)
                .set_file_name(format!("{}.json", theme.name))
                .add_filter("Velo theme", &["json"])
                .save_file()
            else {
                return;
            };
            let ok = serde_json::to_vec_pretty(&theme)
                .map_err(std::io::Error::other)
                .and_then(|data| fs::write(path, data))
                .is_ok();
            self.evaluate(format!("themeExported({ok})"));
        }
    }
}

impl ApplicationHandler<String> for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_some() {
            return;
        }
        let attributes = Window::default_attributes()
            .with_title("Velo")
            .with_inner_size(LogicalSize::new(720, 284))
            .with_decorations(false)
            .with_min_inner_size(LogicalSize::new(440, 284))
            .with_resizable(true);
        let window = match event_loop.create_window(attributes) {
            Ok(window) => window,
            Err(err) => {
                fatal(&format!("Cannot create the Velo window: {err}"));
                event_loop.exit();
                return;
            }
        };
        let proxy = self.proxy.clone();

        let bits = config()
            .and_then(|p| fs::read_to_string(p).ok())
            .filter(|v| valid(v))
            .unwrap_or_else(|| "1000".into());
        apply_pin(&window, &bits);
        let themes = crate::theme::load();
        // Embedded inside a single-quoted JS string: escape quotes and '<'
        // so user theme names cannot break out of the string or the script tag.
        let themes_json = serde_json::to_string(&themes)
            .unwrap_or_else(|_| r#"{"active":"Dark","custom":[]}"#.into())
            .replace('\'', "\\u0027")
            .replace('<', "\\u003c");
        let html = include_str!("../ui/index.html")
            .replace(
                "{{MODE}}",
                if portable().is_some() {
                    "Portable"
                } else {
                    "Local"
                },
            )
            .replace("{{VERSION}}", env!("CARGO_PKG_VERSION"))
            .replace("/*CSS*/", include_str!("../ui/style.css"))
            .replace("/*THEME*/", &themes.active().css())
            .replace("/*JS*/", include_str!("../ui/app.js"))
            .replace("{{THEME}}", &themes_json)
            .replace("{{BITS}}", &bits);
        self.context = Some(wry::WebContext::new(
            config().map(|p| p.with_file_name("WebView2")),
        ));
        let view = WebViewBuilder::with_web_context(self.context.as_mut().unwrap())
            .with_html(html)
            .with_ipc_handler({
                let proxy = proxy.clone();
                move |request| {
                    let _ = proxy.send_event(request.into_body());
                }
            })
            .build(&window);
        self.view = Some(match view {
            Ok(view) => view,
            Err(err) => {
                fatal(&format!(
                    "Velo requires the Microsoft Edge WebView2 Runtime.\n\
                     Download it from https://developer.microsoft.com/microsoft-edge/webview2/ \
                     and start Velo again.\n\nDetails: {err}"
                ));
                event_loop.exit();
                return;
            }
        });
        self.window = Some(window);

        // A second launch signals this auto-reset event; surface the existing window.
        unsafe {
            use windows_sys::Win32::System::Threading::{
                CreateEventW, WaitForSingleObject, INFINITE,
            };
            let name: Vec<u16> = ACTIVATE_EVENT.encode_utf16().chain([0]).collect();
            let event = CreateEventW(std::ptr::null(), 0, 0, name.as_ptr());
            if !event.is_null() {
                let event = event as usize;
                let proxy = self.proxy.clone();
                std::thread::spawn(move || {
                    let event = event as *mut std::ffi::c_void;
                    loop {
                        if WaitForSingleObject(event, INFINITE) != 0 {
                            break;
                        }
                        if proxy.send_event("activate".into()).is_err() {
                            break;
                        }
                    }
                });
            }
        }

        let (tx, rx) = mpsc::channel::<Job>();
        std::thread::spawn(move || {
            while let Ok(job) = rx.recv() {
                let message = match job {
                    Job::Shell(command) => {
                        format!("shell-result:{}", crate::shell::handle(&command))
                    }
                    Job::Packages(command, picked) => {
                        let result = crate::packages::handle(&command, picked)
                            .unwrap_or_else(|err| serde_json::Value::String(err.to_string()));
                        format!("pkg-result:{result}")
                    }
                    Job::Keys(command) => {
                        let result = crate::packages::keys(&command)
                            .unwrap_or_else(|err| serde_json::Value::String(err.to_string()));
                        format!("keys-result:{result}")
                    }
                    // The network call gets its own thread so it cannot delay shell jobs.
                    Job::UpdateCheck => {
                        let proxy = proxy.clone();
                        std::thread::spawn(move || {
                            let _ = proxy
                                .send_event(format!("update-result:{}", crate::updates::check()));
                        });
                        continue;
                    }
                };
                if proxy.send_event(message).is_err() {
                    break;
                }
            }
        });
        self.worker = Some(tx);
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, message: String) {
        let Some(host) = &self.window else { return };
        match message.as_str() {
            "close" => event_loop.exit(),
            "activate" => {
                host.set_minimized(false);
                host.set_visible(true);
                host.focus_window();
            }
            "drag" => {
                let _ = host.drag_window();
            }
            "min" => host.set_minimized(true),
            "max" => host.set_maximized(!host.is_maximized()),
            "settings" | "home" | "manager" => {
                host.set_title(if message == "settings" {
                    "Velo Settings"
                } else {
                    "Velo"
                });
                if !host.is_maximized() {
                    let (w, h) = match message.as_str() {
                        "settings" => (960, 580),
                        "manager" => (780, 580),
                        _ => (720, 284),
                    };
                    let _ = host.request_inner_size(LogicalSize::new(w, h));
                }
            }
            cmd if cmd.starts_with("resize:") => {
                use winit::window::ResizeDirection::*;
                let direction = match &cmd[7..] {
                    "n" => North,
                    "s" => South,
                    "w" => West,
                    "e" => East,
                    "nw" => NorthWest,
                    "ne" => NorthEast,
                    "sw" => SouthWest,
                    "se" => SouthEast,
                    _ => return,
                };
                if !host.is_maximized() {
                    let _ = host.drag_resize_window(direction);
                }
            }
            "pkg:install" => {
                // The native file dialog is window-modal and stays on the UI thread.
                let picked = rfd::FileDialog::new()
                    .set_parent(host)
                    .add_filter("Velo", &["velo"])
                    .pick_file();
                self.dispatch(Job::Packages("install".into(), picked));
            }
            cmd if cmd.starts_with("pkg:") => self.dispatch(Job::Packages(cmd[4..].into(), None)),
            cmd if cmd.starts_with("keys:") => self.dispatch(Job::Keys(cmd[5..].into())),
            cmd if cmd.starts_with("theme:") => self.theme(&cmd[6..], host),
            cmd if cmd.starts_with("layout:") => {
                let result = self.layout.handle(&cmd[7..]);
                self.evaluate(format!("layoutChanged({result})"));
            }
            "data" => {
                if let Some(path) = config().and_then(|p| p.parent().map(PathBuf::from)) {
                    if fs::create_dir_all(&path).is_ok() {
                        let _ = Command::new("explorer.exe").arg(path).spawn();
                    }
                }
            }
            "background" | "display" | "snap" | "desktop-icons" => {
                let uri = match message.as_str() {
                    "background" => "ms-settings:personalization-background",
                    "display" => "ms-settings:display",
                    "snap" => "ms-settings:multitasking",
                    _ => "ms-settings:themes",
                };
                let _ = Command::new("explorer.exe").arg(uri).spawn();
            }
            "taskbar-settings" => {
                let _ = Command::new("explorer.exe")
                    .arg("ms-settings:taskbar")
                    .spawn();
            }
            cmd if cmd.starts_with("shell:") => self.dispatch(Job::Shell(cmd[6..].into())),
            "updates" => self.dispatch(Job::UpdateCheck),
            cmd if cmd.starts_with("shell-result:") => {
                self.evaluate(format!("shellChanged({})", &cmd[13..]))
            }
            cmd if cmd.starts_with("pkg-result:") => {
                self.evaluate(format!("packagesChanged({})", &cmd[11..]))
            }
            cmd if cmd.starts_with("keys-result:") => {
                self.evaluate(format!("keysChanged({})", &cmd[12..]))
            }
            cmd if cmd.starts_with("update-result:") => {
                self.evaluate(format!("updateChecked({})", &cmd[14..]))
            }
            "github" => {
                let _ = Command::new("explorer.exe")
                    .arg("https://github.com/meetreloot/velo")
                    .spawn();
            }
            "releases" => {
                let _ = Command::new("explorer.exe")
                    .arg("https://github.com/meetreloot/velo/releases/latest")
                    .spawn();
            }
            _ => {
                let Some(bits) = message.strip_prefix("save:").filter(|v| valid(v)) else {
                    return;
                };
                let ok = config().is_some_and(|path| {
                    fs::create_dir_all(path.parent().unwrap())
                        .and_then(|_| fs::write(path, bits))
                        .is_ok()
                });
                if ok {
                    apply_pin(host, bits);
                }
                self.evaluate(format!("saved({ok})"));
            }
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            // Let WebView2 trim its caches while the window is in the background.
            // A no-op on runtimes older than 114.0.1823.32.
            WindowEvent::Focused(focused) => {
                if let Some(view) = &self.view {
                    use wry::{MemoryUsageLevel, WebViewExtWindows};
                    let _ = view.set_memory_usage_level(if focused {
                        MemoryUsageLevel::Normal
                    } else {
                        MemoryUsageLevel::Low
                    });
                }
            }
            _ => {}
        }
    }
}

pub(crate) fn portable() -> Option<PathBuf> {
    static ROOT: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
    ROOT.get_or_init(|| {
        let flag = std::env::current_exe()
            .ok()?
            .with_file_name("portable.flag");
        flag.is_file().then(|| flag.with_file_name("data"))
    })
    .clone()
}

pub(crate) fn config() -> Option<PathBuf> {
    if let Some(root) = portable() {
        return Some(root.join("settings.v1"));
    }
    std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("Velo/settings.v1"))
}

// Extensions, update checks, reserved, always on top.
pub(crate) fn valid(bits: &str) -> bool {
    bits.len() == 4 && bits.bytes().all(|b| matches!(b, b'0' | b'1'))
}

fn apply_pin(window: &Window, bits: &str) {
    window.set_window_level(if bits.ends_with('1') {
        WindowLevel::AlwaysOnTop
    } else {
        WindowLevel::Normal
    });
}
