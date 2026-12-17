mod commands;
pub mod library;
pub mod midi_file;

use std::sync::Mutex;

use tauri::Manager;

/// L'état partagé par les commandes.
pub struct AppState {
    pub library: Mutex<library::Library>,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let data_dir = app.path().app_data_dir()?;
            let library = library::Library::open(&data_dir)?;
            app.manage(AppState {
                library: Mutex::new(library),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_songs,
            commands::add_songs,
            commands::update_song_settings,
            commands::remove_song,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
