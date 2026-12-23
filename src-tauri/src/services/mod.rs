pub mod clipboard;
pub mod password_generator;

#[cfg(desktop)]
pub mod system_tray;

#[cfg(target_os = "windows")]
pub mod system_hotkeys;

#[cfg(target_os = "windows")]
pub mod widget_status;
