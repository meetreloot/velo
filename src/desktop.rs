use std::{process::Command, fs, path::PathBuf};
use winit::{
    application::ApplicationHandler,
    dpi::LogicalSize,
    event::WindowEvent,
    event_loop::ActiveEventLoop,
    window::{Window, WindowId, WindowLevel},
};
use wry::{WebView, WebViewBuilder};


pub struct App {
    pub proxy: winit::event_loop::EventLoopProxy<String>,
    // Drop the webview before its parent window.
    pub view: Option<WebView>,
    pub context: Option<wry::WebContext>,
    pub layout: crate::layout::Layout,
    pub window: Option<Window>,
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

        let bits = config().and_then(|p| fs::read_to_string(p).ok())
            .filter(|v| valid(v)).unwrap_or_else(|| "1000".into());
        apply_pin(&window, &bits);
        let html = include_str!("../ui/index.html")
            .replace("{{MODE}}", if portable().is_some() { "Portable" } else { "Local" })
            .replace("{{VERSION}}", env!("CARGO_PKG_VERSION"))
            .replace("/*CSS*/", include_str!("../ui/style.css"))
            .replace("/*JS*/", include_str!("../ui/app.js"))
            .replace("{{BITS}}", &bits);
        self.context = Some(wry::WebContext::new(config().map(|p| p.with_file_name("WebView2"))));
        self.view = Some(
            WebViewBuilder::with_web_context(self.context.as_mut().unwrap())
                .with_html(html)
                .with_ipc_handler(move |request| {
                    let _ = proxy.send_event(request.into_body());
                })
                .build(&window)
                .expect("Install Microsoft Edge WebView2 Runtime"),
        );
        self.window = Some(window);
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, message: String) {
        let Some(host) = &self.window else { return };
        match message.as_str() {
            "close" => event_loop.exit(),
            "drag" => { let _ = host.drag_window(); }
            "min" => host.set_minimized(true),
            "max" => host.set_maximized(!host.is_maximized()),
            "settings" | "home" | "manager" => {
                host.set_title(if message == "settings" { "Настройки Velo" } else { "Velo" });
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
                    "n" => North, "s" => South, "w" => West, "e" => East,
                    "nw" => NorthWest, "ne" => NorthEast,
                    "sw" => SouthWest, "se" => SouthEast,
                    _ => return,
                };
                if !host.is_maximized() { let _ = host.drag_resize_window(direction); }
            }
            cmd if cmd.starts_with("pkg:") => {
                let result = crate::packages::handle(&cmd[4..], host)
                    .unwrap_or_else(|err| serde_json::Value::String(err.to_string()));
                if let Some(view) = &self.view {
                    let _ = view.evaluate_script(&format!("packagesChanged({result})"));
                }
            }
            cmd if cmd.starts_with("layout:") => {
                let result = self.layout.handle(&cmd[7..]);
                if let Some(view) = &self.view {
                    let _ = view.evaluate_script(&format!("layoutChanged({result})"));
                }
            }
            "data" => {
                if let Some(path) = config().and_then(|p| p.parent().map(PathBuf::from)) {
                    if fs::create_dir_all(&path).is_ok() { let _ = Command::new("explorer.exe").arg(path).spawn(); }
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
                let _ = Command::new("explorer.exe").arg("ms-settings:taskbar").spawn();
            }
            cmd if cmd.starts_with("shell:") => {
                let state = crate::shell::handle(&cmd[6..]);
                if let Some(view) = &self.view {
                    let _ = view.evaluate_script(&format!("shellChanged({state})"));
                }
            }
            "github" => {
                let _ = Command::new("explorer.exe")
                    .arg("https://github.com/meetreloot/velo")
                    .spawn();
            }
            _ => {
                let Some(bits) = message.strip_prefix("save:").filter(|v| valid(v)) else { return };
                let ok = config().is_some_and(|path| {
                    fs::create_dir_all(path.parent().unwrap()).and_then(|_| fs::write(path, bits)).is_ok()
                });
                if ok { apply_pin(host, bits); }
                if let Some(view) = &self.view {
                    let _ = view.evaluate_script(&format!("saved({ok})"));
                }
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
        let flag = std::env::current_exe().ok()?.with_file_name("portable.flag");
        flag.is_file().then(|| flag.with_file_name("data"))
    }).clone()
}

pub(crate) fn config() -> Option<PathBuf> {
    if let Some(root) = portable() { return Some(root.join("settings.v1")); }
    std::env::var_os("LOCALAPPDATA").map(|p| PathBuf::from(p).join("Velo/settings.v1"))
}

// Extensions, update checks, isolation, always on top.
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
