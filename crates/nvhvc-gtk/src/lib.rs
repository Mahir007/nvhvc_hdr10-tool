//! Empty on other platforms, so the workspace still builds there.
#![cfg(target_os = "linux")]

mod app;
mod css;
mod prefs;
mod stages;
mod state;

/// Returns when the window closes.
pub fn run() -> std::process::ExitCode {
    app::run().into()
}
