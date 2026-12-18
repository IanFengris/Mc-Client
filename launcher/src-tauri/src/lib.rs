//! Launcher backend: starts Tauri and registers every command.

mod app;
mod auth;
mod client_mod;
mod commands;
mod content;
mod discord;
mod error;
mod horizon;
mod http;
mod instance;
mod launch;
mod meta;
mod paths;
mod screenshots;
mod servers;
mod settings;
mod skins;
mod state;

use tauri::Manager;

/// Builds and runs the application window.
pub fn run() {
    let result = tauri::Builder::default()
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|tauri_app| {
            let state = state::AppState::new()?;
            commands::settings::allow_background(tauri_app.handle(), &state);
            tauri_app.manage(state);
            discord::start(tauri_app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::settings::get_settings,
            commands::settings::save_settings,
            commands::settings::get_system_info,
            commands::settings::discord_available,
            commands::updater::update_check,
            commands::updater::update_install,
            commands::accounts::accounts_list,
            commands::accounts::account_add_offline,
            commands::accounts::account_select,
            commands::accounts::account_remove,
            commands::accounts::microsoft_login_available,
            commands::accounts::account_login_start,
            commands::accounts::account_login_cancel,
            commands::instances::game_versions,
            commands::instances::loader_versions,
            commands::instances::instances_list,
            commands::instances::instance_create,
            commands::instances::instance_update,
            commands::instances::instance_duplicate,
            commands::instances::instance_delete,
            commands::instances::instance_open_folder,
            commands::packs::instance_import,
            commands::packs::instance_export_entries,
            commands::packs::instance_export,
            commands::launch::instance_launch,
            commands::launch::instance_stop,
            commands::launch::client_mod_available,
            commands::launch::launch_command_preview,
            commands::launch::instance_set_options,
            commands::content::curseforge_available,
            commands::content::content_search,
            commands::content::content_categories,
            commands::content::content_install,
            commands::content::content_update,
            commands::content::content_list,
            commands::content::content_set_enabled,
            commands::content::content_delete,
            commands::content::content_add_files,
            commands::content::content_updates,
            commands::content::instance_worlds,
            commands::servers::servers_list,
            commands::servers::server_add,
            commands::servers::server_edit,
            commands::servers::server_delete,
            commands::servers::server_move,
            commands::servers::server_ping,
            commands::skins::skins_list,
            commands::skins::skin_load,
            commands::skins::skin_add,
            commands::skins::skin_update,
            commands::skins::skin_delete,
            commands::skins::skin_current,
            commands::skins::skin_apply,
            commands::skins::skin_reset,
            commands::skins::capes_list,
            commands::skins::cape_select,
            commands::screenshots::screenshots_list,
            commands::screenshots::screenshot_open,
            commands::screenshots::screenshot_reveal,
            commands::screenshots::screenshot_copy,
            commands::screenshots::screenshot_delete,
            commands::horizon::horizon_status,
            commands::horizon::horizon_update,
        ])
        .run(tauri::generate_context!());

    if let Err(error) = result {
        eprintln!("{} could not start: {error}", app::APP_NAME);
        std::process::exit(1);
    }
}
