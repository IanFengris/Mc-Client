//! Launcher backend: starts Tauri and registers every command.

mod app;
mod auth;
mod commands;
mod error;
mod http;
mod paths;
mod settings;
mod state;

use tauri::Manager;

/// Builds and runs the application window.
pub fn run() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|tauri_app| {
            let state = state::AppState::new()?;
            commands::settings::allow_background(tauri_app.handle(), &state);
            tauri_app.manage(state);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::settings::get_settings,
            commands::settings::save_settings,
            commands::settings::get_system_info,
            commands::accounts::accounts_list,
            commands::accounts::account_add_offline,
            commands::accounts::account_select,
            commands::accounts::account_remove,
            commands::accounts::microsoft_login_available,
            commands::accounts::account_login_start,
            commands::accounts::account_login_cancel,
        ])
        .run(tauri::generate_context!());

    if let Err(error) = result {
        eprintln!("{} could not start: {error}", app::APP_NAME);
        std::process::exit(1);
    }
}
