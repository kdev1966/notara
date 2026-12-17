mod commands;
pub mod import;
pub mod library;
pub mod midi_file;
mod midi_out;
pub mod player;

use std::sync::Mutex;

use tauri::Manager;

/// L'état partagé par les commandes.
pub struct AppState {
    pub library: Mutex<library::Library>,
    pub playback: Mutex<Option<player::Playback>>,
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
                playback: Mutex::new(None),
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::list_songs,
            commands::add_songs,
            commands::update_song_settings,
            commands::remove_song,
            commands::list_midi_outputs,
            commands::play_song,
            commands::stop_playback,
            commands::import_orgue,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
