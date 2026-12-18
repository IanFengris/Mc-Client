//! Commands for the account switcher.

use std::sync::atomic::Ordering;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State};

use crate::auth::{self, microsoft, offline, session, store, Account, AccountKind, AccountList};
use crate::commands::skins;
use crate::error::AppError;
use crate::state::AppState;

const LOGIN_EVENT: &str = "auth://done";

#[derive(Clone, Serialize)]
struct LoginResult {
    error: Option<String>,
}

#[tauri::command]
pub fn accounts_list(state: State<'_, AppState>) -> Result<AccountList, AppError> {
    auth::load(&state.paths())
}

#[tauri::command]
pub fn account_add_offline(
    state: State<'_, AppState>,
    name: String,
) -> Result<AccountList, AppError> {
    offline::validate_name(&name)?;
    let account = Account::new(offline::uuid(&name), AccountKind::Offline, name);
    auth::add(&state.paths(), account)
}

#[tauri::command]
pub fn account_select(state: State<'_, AppState>, id: String) -> Result<AccountList, AppError> {
    auth::select(&state.paths(), &id)
}

#[tauri::command]
pub async fn account_remove(
    state: State<'_, AppState>,
    id: String,
) -> Result<AccountList, AppError> {
    let list = {
        let _tokens = session::lock_tokens().await;
        auth::remove(&state.paths(), &id)?
    };
    skins::forget_token().await;
    Ok(list)
}

#[tauri::command]
pub fn microsoft_login_available() -> bool {
    microsoft::CLIENT_ID.is_some()
}

/// Returns the code to show, then waits in the background and emits `auth://done`.
#[tauri::command]
pub async fn account_login_start(app: AppHandle) -> Result<microsoft::DeviceCode, AppError> {
    let state = app.state::<AppState>();
    let attempt = state.login_attempt.fetch_add(1, Ordering::SeqCst) + 1;
    let code = microsoft::request_device_code(&state.http).await?;

    let shown_code = code.clone();
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        let state = handle.state::<AppState>();
        let cancelled = || state.login_attempt.load(Ordering::SeqCst) != attempt;
        let login = microsoft::wait_for_login(&state.http, &code, cancelled).await;
        if cancelled() {
            return;
        }
        let result = {
            let _tokens = session::lock_tokens().await;
            login.and_then(|login| {
                store::save(&login.account.id, &login.refresh_token)?;
                auth::add(&state.paths(), login.account)
            })
        };
        skins::forget_token().await;
        let error = result.err().map(|error| error.to_string());
        // The window may be closed already; then there is nobody to tell.
        let _ = handle.emit(LOGIN_EVENT, LoginResult { error });
    });
    Ok(shown_code)
}

/// Stops waiting for the current login.
#[tauri::command]
pub fn account_login_cancel(state: State<'_, AppState>) {
    state.login_attempt.fetch_add(1, Ordering::SeqCst);
}
