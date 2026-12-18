//! Commands for the Horizon build that Rust instances use.

use tauri::State;

use crate::auth::{self, Account};
use crate::error::AppError;
use crate::horizon::{self, release};
use crate::instance::{self, Kind};
use crate::state::AppState;

fn selected_account(state: &AppState) -> Result<Option<Account>, AppError> {
    let accounts = auth::load(&state.paths())?;
    Ok(accounts
        .accounts
        .into_iter()
        .find(|account| Some(&account.id) == accounts.selected.as_ref()))
}

#[tauri::command]
pub fn horizon_status(state: State<'_, AppState>) -> Result<horizon::Status, AppError> {
    let account = selected_account(&state)?;
    horizon::status(&state.paths(), account.as_ref())
}

/// An update removes the old build, which a running game still needs.
fn refuse_while_running(state: &AppState) -> Result<(), AppError> {
    let ids: Vec<String> = state.running().keys().cloned().collect();
    let paths = state.paths();
    let rust_runs = ids
        .iter()
        .any(|id| instance::get(&paths, id).is_ok_and(|i| i.kind == Kind::Rust));
    if rust_runs {
        return Err(AppError::Invalid(
            "Stop all Rust instances, then update Horizon.".into(),
        ));
    }
    Ok(())
}

/// Downloads the newest release of what the selected account starts.
#[tauri::command]
pub async fn horizon_update(state: State<'_, AppState>) -> Result<horizon::Status, AppError> {
    let account = selected_account(&state)?;
    let paths = state.paths().clone();
    let channel = horizon::channel_for(account.as_ref());
    let _horizon = state.horizon.lock().await;
    refuse_while_running(&state)?;
    release::install_latest(&paths, channel, &|_, _, _| {}).await?;
    horizon::status(&paths, account.as_ref())
}
