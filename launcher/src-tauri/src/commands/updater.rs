//! Commands for updating the launcher from the GitHub releases.

use tauri::{AppHandle, Manager};
use tauri_plugin_updater::{Update, UpdaterExt};

use crate::error::AppError;
use crate::state::AppState;

async fn find(app: &AppHandle) -> Result<Option<Update>, tauri_plugin_updater::Error> {
    app.updater()?.check().await
}

fn failed(error: tauri_plugin_updater::Error) -> AppError {
    AppError::Invalid(format!(
        "Could not install the update: {error}. Try again later, or download the new version \
         from GitHub."
    ))
}

/// Installing closes the launcher, which would cut off running games.
fn ensure_no_game(app: &AppHandle) -> Result<(), AppError> {
    if app.state::<AppState>().running().is_empty() {
        return Ok(());
    }
    Err(AppError::Invalid(
        "Close your running games, then update again.".into(),
    ))
}

/// The version of a newer release, if there is one.
#[tauri::command]
pub async fn update_check(app: AppHandle) -> Option<String> {
    // Being offline or having no release yet is not worth an error message.
    let update = find(&app).await.ok().flatten();
    update.map(|update| update.version)
}

/// Downloads the newest release, installs it and restarts.
#[tauri::command]
pub async fn update_install(app: AppHandle) -> Result<(), AppError> {
    ensure_no_game(&app)?;
    let Some(update) = find(&app).await.map_err(failed)? else {
        return Ok(());
    };
    let package = update.download(|_, _| {}, || {}).await.map_err(failed)?;
    // A game may have been started during the download.
    ensure_no_game(&app)?;
    update.install(package).map_err(failed)?;
    app.restart()
}
