mod commands;
mod error;
mod models;
mod paths;
mod ssh;
mod state;
mod storage;
mod transfer;
mod updates;
mod window_state;

#[cfg(test)]
mod integration_tests;

use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(|app| {
            let config_dir = app.path().app_config_dir()?;
            let store = storage::Store::load(config_dir.clone())?;
            app.manage(state::AppState::new(store));
            window_state::create_main_window(app, &config_dir)?;
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::get_connections,
            commands::save_connection,
            commands::delete_connection,
            commands::connect_session,
            commands::trust_host_key,
            commands::disconnect_session,
            commands::list_remote,
            commands::list_local,
            commands::create_local_directory,
            commands::delete_local,
            commands::get_local_home,
            commands::create_remote_directory,
            commands::rename_remote,
            commands::delete_remote,
            commands::enqueue_transfers,
            commands::get_transfers,
            commands::cancel_transfer,
            commands::resolve_transfer_conflict,
            commands::clear_finished_transfers,
            updates::check_updates,
            updates::open_releases_page,
            updates::check_signed_update,
            updates::install_signed_update,
        ])
        .run(tauri::generate_context!())
        .expect("No s’ha pogut iniciar Super FTP");
}
