//! Starting EzAddon when the user signs in to Windows.
//!
//! The plugin writes a `HKCU\Software\Microsoft\Windows\CurrentVersion\Run`
//! value named after the product, launching EzAddon with [`ARG`]. The NSIS
//! uninstaller removes that value on uninstall but keeps it across updates.

use crate::error::{AppError, AppResult};
use tauri::AppHandle;
use tauri_plugin_autostart::ManagerExt;

/// Passed by the login entry, so EzAddon can start quietly in the tray.
pub const ARG: &str = "--autostart";

/// True when this process was started by the sign-in entry.
pub fn launched_at_login() -> bool {
    std::env::args().skip(1).any(|a| a == ARG)
}

fn err(e: impl std::fmt::Display) -> AppError {
    AppError::Other(format!("Couldn't change the startup setting: {e}"))
}

#[tauri::command]
pub fn get_launch_at_login(app: AppHandle) -> AppResult<bool> {
    app.autolaunch().is_enabled().map_err(err)
}

/// Turns the sign-in entry on or off and returns the resulting state.
#[tauri::command]
pub fn set_launch_at_login(app: AppHandle, enabled: bool) -> AppResult<bool> {
    let launcher = app.autolaunch();
    if enabled {
        launcher.enable().map_err(err)?;
    } else {
        launcher.disable().map_err(err)?;
    }
    launcher.is_enabled().map_err(err)
}
