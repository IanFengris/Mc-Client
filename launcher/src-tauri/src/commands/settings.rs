//! Commands for the settings page.

use serde::Serialize;
use tauri::{AppHandle, Manager, State};

use crate::error::AppError;
use crate::settings::{self, Settings};
use crate::state::AppState;

#[derive(Serialize)]
pub struct SystemInfo {
    total_memory_mb: u64,
    os: &'static str,
    data_dir: String,
}

/// Lets the UI display the chosen background image and no other file.
pub fn allow_background(app: &AppHandle, state: &AppState) {
    let image = settings::load(&state.paths())
        .ok()
        .and_then(|settings| settings.background_image);
    if let Some(image) = image {
        // A missing image only means no background, so the error is ignored.
        let _ = app.asset_protocol_scope().allow_file(image);
    }
}

/// Returns the saved settings or the defaults.
#[tauri::command]
pub fn get_settings(state: State<'_, AppState>) -> Result<Settings, AppError> {
    settings::load(&state.paths())
}

/// Validates and stores the settings.
#[tauri::command]
pub fn save_settings(
    app: AppHandle,
    state: State<'_, AppState>,
    settings: Settings,
) -> Result<(), AppError> {
    settings::save(&mut state.paths(), &settings)?;
    allow_background(&app, &state);
    Ok(())
}

/// Whether this build can show a Discord status.
#[tauri::command]
pub fn discord_available() -> bool {
    crate::discord::APP_ID.is_some()
}

/// Facts about this computer that the UI shows.
#[tauri::command]
pub fn get_system_info(state: State<'_, AppState>) -> SystemInfo {
    let mut system = sysinfo::System::new();
    system.refresh_memory();
    SystemInfo {
        total_memory_mb: system.total_memory() / 1024 / 1024,
        os: std::env::consts::OS,
        data_dir: state.paths().root().display().to_string(),
    }
}
