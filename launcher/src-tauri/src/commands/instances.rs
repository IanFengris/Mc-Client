//! Commands for instances and version lists.

use tauri::State;

use crate::error::AppError;
use crate::instance::{self, Instance, LoaderKind, Setup};
use crate::meta::{loaders, mojang};
use crate::state::AppState;

#[tauri::command]
pub async fn game_versions(
    state: State<'_, AppState>,
) -> Result<Vec<mojang::GameVersion>, AppError> {
    let cache = state.paths().cache_dir();
    mojang::versions(&state.http, &cache).await
}

#[tauri::command]
pub async fn loader_versions(
    state: State<'_, AppState>,
    loader: LoaderKind,
    mc_version: String,
) -> Result<Vec<loaders::LoaderVersion>, AppError> {
    let cache = state.paths().cache_dir();
    loaders::versions(&state.http, &cache, loader, &mc_version).await
}

#[tauri::command]
pub fn instances_list(state: State<'_, AppState>) -> Result<Vec<Instance>, AppError> {
    instance::list(&state.paths())
}

#[tauri::command]
pub fn instance_create(state: State<'_, AppState>, setup: Setup) -> Result<Instance, AppError> {
    instance::create(&state.paths(), setup)
}

#[tauri::command]
pub fn instance_update(
    state: State<'_, AppState>,
    id: String,
    setup: Setup,
) -> Result<Instance, AppError> {
    instance::update(&state.paths(), &id, setup)
}

/// Copying can take a while, so it runs outside the window's thread.
#[tauri::command]
pub async fn instance_duplicate(
    state: State<'_, AppState>,
    id: String,
    name: String,
) -> Result<Instance, AppError> {
    instance::duplicate(&state.paths(), &id, name)
}

#[tauri::command]
pub async fn instance_delete(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    instance::delete(&state.paths(), &id)
}

#[tauri::command]
pub fn instance_open_folder(state: State<'_, AppState>, id: String) -> Result<(), AppError> {
    let folder = instance::dir(&state.paths(), &id)?.join("minecraft");
    tauri_plugin_opener::open_path(folder, None::<&str>)
        .map_err(|error| AppError::Invalid(format!("Could not open the folder: {error}")))
}
