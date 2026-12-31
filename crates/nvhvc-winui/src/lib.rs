//! Empty on other platforms, so the workspace still builds there.
#![cfg(windows)]

mod app;
mod model;
mod palette;
mod platform;
mod runtime;
mod views;

pub use platform::started_outside_terminal;
pub use runtime::runtime_installed;

/// Returns when the window closes.
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    windows_reactor::App::run_component::<app::Patcher>(())?;
    Ok(())
}
