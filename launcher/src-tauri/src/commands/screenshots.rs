//! Commands for the screenshots page.

use tauri::image::Image;
use tauri::{AppHandle, Manager, State};
use tauri_plugin_clipboard_manager::ClipboardExt;

use crate::error::AppError;
use crate::screenshots::{self, Screenshot};
use crate::state::AppState;

/// Screenshots of one or all instances. Also lets the UI load the pictures from their folders.
#[tauri::command]
pub async fn screenshots_list(
    app: AppHandle,
    instance_id: Option<String>,
) -> Result<Vec<Screenshot>, AppError> {
    let paths = app.state::<AppState>().paths().clone();
    let found = screenshots::list(&paths, instance_id.as_deref())?;
    for screenshot in &found {
        // Not recursive: only the pictures themselves, also in a moved data folder.
        if let Some(folder) = screenshot.path.parent() {
            app.asset_protocol_scope()
                .allow_directory(folder, false)
                .map_err(|error| {
                    AppError::Invalid(format!("Could not show the screenshots: {error}"))
                })?;
        }
    }
    Ok(found)
}

/// Opens a screenshot in the system's image viewer.
#[tauri::command]
pub fn screenshot_open(
    state: State<'_, AppState>,
    instance_id: String,
    file_name: String,
) -> Result<(), AppError> {
    let path = screenshots::file(&state.paths(), &instance_id, &file_name)?;
    tauri_plugin_opener::open_path(path, None::<&str>)
        .map_err(|error| AppError::Invalid(format!("Could not open the screenshot: {error}")))
}

/// Shows a screenshot in the file manager.
#[tauri::command]
pub fn screenshot_reveal(
    state: State<'_, AppState>,
    instance_id: String,
    file_name: String,
) -> Result<(), AppError> {
    let path = screenshots::file(&state.paths(), &instance_id, &file_name)?;
    tauri_plugin_opener::reveal_item_in_dir(path)
        .map_err(|error| AppError::Invalid(format!("Could not open the folder: {error}")))
}

/// Puts the picture itself on the clipboard.
#[tauri::command]
pub async fn screenshot_copy(
    app: AppHandle,
    instance_id: String,
    file_name: String,
) -> Result<(), AppError> {
    let paths = app.state::<AppState>().paths().clone();
    let path = screenshots::file(&paths, &instance_id, &file_name)?;
    let copy_failed = |error| {
        AppError::Invalid(format!(
            "Could not copy the screenshot: {error}. Try again."
        ))
    };
    let image = Image::from_path(path).map_err(|error| copy_failed(error.to_string()))?;
    app.clipboard()
        .write_image(&image)
        .map_err(|error| copy_failed(error.to_string()))
}

/// Moves a screenshot to the system's trash.
#[tauri::command]
pub async fn screenshot_delete(
    state: State<'_, AppState>,
    instance_id: String,
    file_name: String,
) -> Result<(), AppError> {
    let path = screenshots::file(&state.paths(), &instance_id, &file_name)?;
    trash::delete(path).map_err(|error| {
        AppError::Invalid(format!(
            "Could not move the screenshot to the trash: {error}. Close programs that use it."
        ))
    })
}
