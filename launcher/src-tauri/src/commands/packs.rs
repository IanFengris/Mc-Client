//! Commands for importing and exporting instances.

use std::path::PathBuf;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::content::modrinth;
use crate::error::AppError;
use crate::instance::export::{self, Entry, Format};
use crate::instance::import::{self, Imported};
use crate::instance::{self, Kind};
use crate::state::AppState;

#[derive(Clone, Serialize)]
struct TaskProgress<'a> {
    /// `reading`, `downloading` or `extracting`.
    stage: &'a str,
    done: usize,
    total: usize,
}

/// Creates a new instance from a modpack or instance archive.
#[tauri::command]
pub async fn instance_import(app: AppHandle, path: PathBuf) -> Result<Imported, AppError> {
    let state = app.state::<AppState>();
    let paths = state.paths().clone();
    import::import(&state.http, &paths, &path, |stage, done, total| {
        // The window may already be closed; then there is nobody to tell.
        let _ = app.emit("task://progress", TaskProgress { stage, done, total });
    })
    .await
}

/// What the user can tick in the export dialog.
#[tauri::command]
pub async fn instance_export_entries(
    state: State<'_, AppState>,
    id: String,
) -> Result<Vec<Entry>, AppError> {
    let game = instance::dir(&state.paths(), &id)?.join("minecraft");
    export::entries(&game)
}

#[tauri::command]
pub async fn instance_export(
    state: State<'_, AppState>,
    id: String,
    target: PathBuf,
    format: Format,
    excluded: Vec<String>,
    version_id: String,
) -> Result<(), AppError> {
    let paths = state.paths().clone();
    let instance = instance::get(&paths, &id)?;
    let folder = instance::dir(&paths, &id)?;
    if matches!(format, Format::Mrpack) && instance.kind == Kind::Rust {
        return Err(AppError::Invalid(
            "Rust instances can only be exported as .zip.".into(),
        ));
    }
    // The archive would otherwise try to contain itself.
    if target.starts_with(&folder) {
        return Err(AppError::Invalid(
            "Save the export outside of the instance folder.".into(),
        ));
    }
    let game = folder.join("minecraft");
    // Walking, hashing and zipping can take minutes, so they leave the async threads.
    let (files, hashes) = blocking(move || {
        let files = export::selected_files(&game, &excluded)?;
        let hashes = match format {
            Format::Zip => Default::default(),
            Format::Mrpack => export::hashes(&files)?,
        };
        Ok((files, hashes))
    })
    .await?;
    match format {
        Format::Zip => blocking(move || export::write_zip(&instance, &files, &target)).await,
        Format::Mrpack => {
            let wanted: Vec<String> = hashes.values().cloned().collect();
            let hosted = modrinth::hosted_files(&state.http, &wanted).await?;
            blocking(move || {
                export::write_mrpack(&instance, &version_id, files, &hashes, &hosted, &target)
            })
            .await
        }
    }
}

async fn blocking<T: Send + 'static>(
    work: impl FnOnce() -> Result<T, AppError> + Send + 'static,
) -> Result<T, AppError> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|error| AppError::Invalid(format!("The export stopped: {error}. Try again.")))?
}
