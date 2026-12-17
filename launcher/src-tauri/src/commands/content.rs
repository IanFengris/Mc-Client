//! Commands for browsing and managing content.

use std::path::PathBuf;

use tauri::{AppHandle, Manager, State};

use crate::content::install::{install, Request};
use crate::content::local::{self, Item, Update};
use crate::content::{curseforge, modrinth, Category, ContentKind, Hit, Source};
use crate::error::AppError;
use crate::instance;
use crate::state::AppState;

#[tauri::command]
pub fn curseforge_available() -> bool {
    curseforge::API_KEY.is_some()
}

#[tauri::command]
pub async fn content_search(
    state: State<'_, AppState>,
    instance_id: String,
    source: Source,
    kind: ContentKind,
    query: String,
    category: Option<String>,
    offset: u32,
) -> Result<Vec<Hit>, AppError> {
    let instance = instance::get(&state.paths(), &instance_id)?;
    let (http, category) = (&state.http, category.as_deref());
    match source {
        Source::Modrinth => modrinth::search(http, kind, &instance, &query, category, offset).await,
        Source::CurseForge => {
            curseforge::search(http, kind, &instance, &query, category, offset).await
        }
    }
}

#[tauri::command]
pub async fn content_categories(
    state: State<'_, AppState>,
    source: Source,
    kind: ContentKind,
) -> Result<Vec<Category>, AppError> {
    match source {
        Source::Modrinth => modrinth::categories(&state.http, kind).await,
        Source::CurseForge => curseforge::categories(&state.http, kind).await,
    }
}

#[tauri::command]
pub async fn content_install(
    app: AppHandle,
    instance_id: String,
    source: Source,
    kind: ContentKind,
    project_id: String,
    world: Option<String>,
) -> Result<Vec<String>, AppError> {
    let state = app.state::<AppState>();
    let paths = state.paths().clone();
    let instance = instance::get(&paths, &instance_id)?;
    let request = Request {
        source,
        kind,
        project_id: &project_id,
        world: world.as_deref(),
    };
    // One install at a time, so the record file is never written twice at once.
    let _installing = state.install.lock().await;
    install(&state.http, &paths, &instance, request).await
}

/// Installs the newest file of a project in place of `file_name`.
#[tauri::command]
pub async fn content_update(
    app: AppHandle,
    instance_id: String,
    source: Source,
    kind: ContentKind,
    project_id: String,
    file_name: String,
) -> Result<(), AppError> {
    let state = app.state::<AppState>();
    let paths = state.paths().clone();
    let instance = instance::get(&paths, &instance_id)?;
    let was_enabled = local::list(&paths, &instance_id, kind)?
        .iter()
        .any(|item| item.file_name == file_name && item.enabled);
    let request = Request {
        source,
        kind,
        project_id: &project_id,
        world: None,
    };
    let _installing = state.install.lock().await;
    let added = install(&state.http, &paths, &instance, request).await?;
    // The requested project is always first, before its dependencies.
    match added.first() {
        Some(new) => local::replace(&paths, &instance_id, kind, &file_name, new, was_enabled),
        None => Ok(()),
    }
}

#[tauri::command]
pub fn content_list(
    state: State<'_, AppState>,
    instance_id: String,
    kind: ContentKind,
) -> Result<Vec<Item>, AppError> {
    local::list(&state.paths(), &instance_id, kind)
}

#[tauri::command]
pub fn content_set_enabled(
    state: State<'_, AppState>,
    instance_id: String,
    kind: ContentKind,
    file_name: String,
    enabled: bool,
) -> Result<(), AppError> {
    local::set_enabled(&state.paths(), &instance_id, kind, &file_name, enabled)
}

#[tauri::command]
pub fn content_delete(
    state: State<'_, AppState>,
    instance_id: String,
    kind: ContentKind,
    file_name: String,
) -> Result<(), AppError> {
    local::delete(&state.paths(), &instance_id, kind, &file_name)
}

#[tauri::command]
pub async fn content_add_files(
    state: State<'_, AppState>,
    instance_id: String,
    kind: ContentKind,
    files: Vec<PathBuf>,
) -> Result<(), AppError> {
    local::add_files(&state.paths(), &instance_id, kind, &files)
}

#[tauri::command]
pub async fn content_updates(
    state: State<'_, AppState>,
    instance_id: String,
    kind: ContentKind,
) -> Result<Vec<Update>, AppError> {
    let paths = state.paths().clone();
    let instance = instance::get(&paths, &instance_id)?;
    local::updates(&state.http, &paths, &instance, kind).await
}

/// Worlds that data packs can be installed into.
#[tauri::command]
pub fn instance_worlds(
    state: State<'_, AppState>,
    instance_id: String,
) -> Result<Vec<String>, AppError> {
    let saves = instance::dir(&state.paths(), &instance_id)?.join("minecraft/saves");
    let entries = match std::fs::read_dir(saves) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(error) => return Err(error.into()),
    };
    Ok(entries
        .filter_map(Result::ok)
        .filter(|entry| entry.path().is_dir())
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect())
}
