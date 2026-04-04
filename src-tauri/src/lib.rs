mod commands;
mod db;
mod fingerprint;
mod models;

use db::Database;
use std::path::PathBuf;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            // Get app data directory
            let app_data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| PathBuf::from("."));

            // Initialize database
            let database =
                Database::new(&app_data_dir).expect("Failed to initialize database");

            // Store database as managed state
            app.manage(database);

            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            // Profile commands
            commands::create_profile,
            commands::list_profiles,
            commands::update_profile,
            commands::delete_profile,
            commands::restore_profile,
            commands::clone_profile,
            commands::get_trash_profiles,
            // Group commands
            commands::create_group,
            commands::list_groups,
            commands::delete_group,
            // Proxy commands
            commands::create_proxy,
            commands::list_proxies,
            commands::delete_proxy,
            // Stats
            commands::get_stats,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
