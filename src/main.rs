#![cfg_attr(all(windows, not(test)), windows_subsystem = "windows")]
#![cfg_attr(not(target_os = "linux"), allow(dead_code, unused_imports))]

#[cfg(target_os = "linux")]
mod backend;
#[cfg(target_os = "macos")]
#[path = "backend/macos.rs"]
mod backend;
#[cfg(target_os = "windows")]
#[path = "backend/windows.rs"]
mod backend;
#[cfg(not(target_os = "macos"))]
mod command_line;
mod components;
#[cfg(target_os = "linux")]
mod custom_ui;
#[cfg(not(target_os = "macos"))]
mod desktop_app;
#[path = "backend/roblox_settings/document.rs"]
mod document;
mod fps;
mod localization;
#[cfg(target_os = "macos")]
mod macos_app;
mod pages;
mod platform;
#[path = "backend/roblox_settings/file.rs"]
mod settings_file;
mod shell;
mod smoke;
mod state;
mod theme;
mod utils;
#[cfg(not(target_os = "macos"))]
mod xylarblox;

const APP_TITLE: &str = concat!("XylarBlox v", env!("CARGO_PKG_VERSION"));
const APP_ID: &str = "org.xylarblox.XylarBlox";

fn main() -> gtk::glib::ExitCode {
    #[cfg(not(target_os = "macos"))]
    return desktop_app::run();

    #[cfg(target_os = "macos")]
    return macos_app::run();
}
