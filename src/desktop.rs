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

/// Returns false when another Velo instance already owns the session mutex.
pub fn single_instance() -> bool {
    use windows_sys::Win32::{
        Foundation::{GetLastError, ERROR_ALREADY_EXISTS},
        System::Threading::CreateMutexW,
        UI::WindowsAndMessaging::{MessageBoxW, MB_ICONINFORMATION, MB_OK},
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
            let text: Vec<u16> = "Velo is already running."
                .encode_utf16()
                .chain([0])
                .collect();
            let title: Vec<u16> = "Velo".encode_utf16().chain([0]).collect();
            MessageBoxW(
                std::ptr::null_mut(),
                text.as_ptr(),
                title.as_ptr(),
                MB_OK | MB_ICONINFORMATION,
            );
            return false;
        }
        // The handle is never closed; Windows releases the mutex when the process exits.
        true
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
        let window = event_loop.create_window(attributes).expect("Create window");
        let proxy = self.proxy.clone();

        let bits = config()
            .and_then(|p| fs::read_to_string(p).ok())
            .filter(|v| valid(v))
            .unwrap_or_else(|| "1000".into());
        apply_pin(&window, &bits);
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
            .replace("/*JS*/", include_str!("../ui/app.js"))
            .replace("{{BITS}}", &bits);
        self.context = Some(wry::WebContext::new(
            config().map(|p| p.with_file_name("WebView2")),
        ));
        self.view = Some(
            WebViewBuilder::with_web_context(self.context.as_mut().unwrap())
                .with_html(html)
                .with_ipc_handler({
                    let proxy = proxy.clone();
                    move |request| {
                        let _ = proxy.send_event(request.into_body());
                    }
                })
                .build(&window)
                .expect("Install Microsoft Edge WebView2 Runtime"),
        );
        self.window = Some(window);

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
        if matches!(event, WindowEvent::CloseRequested) {
            event_loop.exit();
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
