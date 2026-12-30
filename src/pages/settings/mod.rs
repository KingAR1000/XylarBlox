#[cfg(not(target_os = "macos"))]
mod about;
#[cfg(target_os = "linux")]
mod account;
#[cfg(not(target_os = "macos"))]
mod advanced;
#[cfg(target_os = "linux")]
mod ai_tools;
#[cfg(target_os = "linux")]
mod android;
mod bound_rows;
#[cfg(target_os = "linux")]
mod butter_access;
#[cfg(target_os = "linux")]
mod controller_access;
#[cfg(not(target_os = "macos"))]
mod custom_flags;
#[cfg(target_os = "linux")]
mod discord_access;
#[cfg(not(target_os = "macos"))]
mod discord_status;
#[cfg(not(target_os = "linux"))]
mod displays;
#[cfg(target_os = "linux")]
mod environment_variables;
#[cfg(target_os = "linux")]
mod experimental;
#[cfg(not(target_os = "macos"))]
mod fast_flag_allowlist;
#[cfg(not(target_os = "macos"))]
mod fast_flags;
#[cfg(target_os = "linux")]
mod game_mode;
#[cfg(target_os = "linux")]
mod gamescope;
#[cfg(target_os = "linux")]
mod gamescope_presets;
#[cfg(not(target_os = "macos"))]
mod general;
#[cfg(not(target_os = "macos"))]
mod integration;
mod language;
#[cfg(target_os = "linux")]
mod launch_wrapper;
#[cfg(target_os = "linux")]
mod maintenance;
#[cfg(target_os = "linux")]
mod mangohud;
#[cfg(not(target_os = "macos"))]
mod mods;
#[cfg(target_os = "linux")]
mod neural_rendering;
#[cfg(not(target_os = "macos"))]
mod performance;
#[cfg(not(target_os = "macos"))]
mod privacy;
#[cfg(target_os = "linux")]
mod resolution_row;
mod roblox_settings;
#[cfg(target_os = "linux")]
pub use roblox_settings::roblox_settings_section;
#[cfg(target_os = "linux")]
mod rosemary_options;
#[cfg(target_os = "linux")]
mod rosemary_runtime;
#[cfg(not(target_os = "macos"))]
mod session;
#[cfg(not(target_os = "macos"))]
mod studio;
#[cfg(not(target_os = "macos"))]
mod support;
#[cfg(not(target_os = "macos"))]
mod updates;
#[cfg(target_os = "linux")]
mod video_theme;
#[cfg(target_os = "linux")]
mod vkbasalt;
#[cfg(target_os = "linux")]
mod vr;
#[cfg(target_os = "linux")]
mod vr_access;
#[cfg(target_os = "windows")]
mod windows_checkup;
#[cfg(target_os = "windows")]
mod windows_performance;

#[cfg(not(target_os = "macos"))]
mod desktop;
#[cfg(not(target_os = "macos"))]
pub use desktop::settings_page;
#[cfg(target_os = "macos")]
mod macos;
#[cfg(target_os = "macos")]
pub use macos::settings_page;
