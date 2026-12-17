#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
// On other platforms only the platform-independent modules and their tests are built.
#![cfg_attr(not(windows), allow(dead_code))]

mod geometry;
mod manifest;
mod prefs;
mod runtime;

#[cfg(windows)]
mod desktop;
#[cfg(windows)]
mod layout;
#[cfg(windows)]
mod packages;
#[cfg(windows)]
mod shell;
#[cfg(windows)]
mod updates;

#[cfg(windows)]
fn main() -> Result<(), winit::error::EventLoopError> {
    if !desktop::single_instance() {
        return Ok(());
    }
    let event_loop = winit::event_loop::EventLoop::<String>::with_user_event().build()?;
    event_loop.set_control_flow(winit::event_loop::ControlFlow::Wait);
    let mut app = desktop::App {
        proxy: event_loop.create_proxy(),
        view: None,
        layout: Default::default(),
        context: None,
        window: None,
        worker: None,
    };
    event_loop.run_app(&mut app)
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Velo requires Windows 10/11 x64 and the Microsoft Edge WebView2 Runtime.");
    std::process::exit(1);
}
