#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(not(windows))]
compile_error!("Velo requires Windows and Microsoft Edge WebView2.");

#[cfg(windows)]
mod desktop;
#[cfg(windows)]
mod packages;
#[cfg(windows)]
mod manifest;
#[cfg(windows)]
mod runtime;
#[cfg(windows)]
mod shell;
#[cfg(windows)]
mod layout;

#[cfg(windows)]
fn main() -> Result<(), winit::error::EventLoopError> {
    let event_loop = winit::event_loop::EventLoop::<String>::with_user_event().build()?;
    event_loop.set_control_flow(winit::event_loop::ControlFlow::Wait);
    let mut app = desktop::App {
        proxy: event_loop.create_proxy(),
        view: None,
        layout: Default::default(),
        context: None,
        window: None,
    };
    event_loop.run_app(&mut app)
}
