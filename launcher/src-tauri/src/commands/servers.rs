//! Commands for the server list of an instance.

use std::path::PathBuf;

use tauri::State;

use crate::error::AppError;
use crate::instance;
use crate::servers::{self, ping, Expected, Server};
use crate::state::AppState;

fn game_dir(state: &AppState, id: &str) -> Result<PathBuf, AppError> {
    Ok(instance::dir(&state.paths(), id)?.join("minecraft"))
}

/// The visible servers of an instance.
#[tauri::command]
pub fn servers_list(state: State<'_, AppState>, id: String) -> Result<Vec<Server>, AppError> {
    servers::list(&game_dir(&state, &id)?)
}

/// Appends a server.
#[tauri::command]
pub fn server_add(
    state: State<'_, AppState>,
    id: String,
    name: String,
    address: String,
) -> Result<(), AppError> {
    servers::add(&game_dir(&state, &id)?, &name, &address)
}

/// Changes a server. The `expected_*` values are what the UI showed at `index`.
#[tauri::command]
pub fn server_edit(
    state: State<'_, AppState>,
    id: String,
    index: usize,
    expected_name: String,
    expected_address: String,
    name: String,
    address: String,
) -> Result<(), AppError> {
    let expected = Expected {
        name: &expected_name,
        address: &expected_address,
    };
    servers::edit(&game_dir(&state, &id)?, index, expected, &name, &address)
}

/// Removes a server.
#[tauri::command]
pub fn server_delete(
    state: State<'_, AppState>,
    id: String,
    index: usize,
    expected_name: String,
    expected_address: String,
) -> Result<(), AppError> {
    let expected = Expected {
        name: &expected_name,
        address: &expected_address,
    };
    servers::delete(&game_dir(&state, &id)?, index, expected)
}

/// Moves a server one place up or down.
#[tauri::command]
pub fn server_move(
    state: State<'_, AppState>,
    id: String,
    index: usize,
    expected_name: String,
    expected_address: String,
    up: bool,
) -> Result<(), AppError> {
    let expected = Expected {
        name: &expected_name,
        address: &expected_address,
    };
    servers::move_by(&game_dir(&state, &id)?, index, expected, up)
}

/// MOTD, players and latency of one server.
#[tauri::command]
pub async fn server_ping(address: String) -> Result<ping::Status, AppError> {
    ping::ping(&servers::parse_address(&address)?).await
}
