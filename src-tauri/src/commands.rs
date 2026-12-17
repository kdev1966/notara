//! Les commandes appelées par l'interface.

use std::path::PathBuf;

use tauri::State;

use crate::library::{Song, SongSettings};
use crate::AppState;

/// Instrument donné à un morceau ajouté à la main : piano acoustique.
const DEFAULT_PROGRAM: u8 = 0;

#[tauri::command]
pub fn list_songs(state: State<'_, AppState>) -> Result<Vec<Song>, String> {
    state.library.lock().map_err(|e| e.to_string())?.list()
}

/// Ajoute des fichiers .mid ; rend la liste à jour. Les fichiers refusés sont signalés ensemble.
#[tauri::command]
pub fn add_songs(state: State<'_, AppState>, paths: Vec<String>) -> Result<Vec<Song>, String> {
    let library = state.library.lock().map_err(|e| e.to_string())?;
    let errors: Vec<String> = paths
        .iter()
        .filter_map(|path| library.add(&PathBuf::from(path), DEFAULT_PROGRAM).err())
        .collect();
    if !errors.is_empty() {
        return Err(errors.join("\n"));
    }
    library.list()
}

#[tauri::command]
pub fn update_song_settings(
    state: State<'_, AppState>,
    id: i64,
    settings: SongSettings,
) -> Result<Song, String> {
    state
        .library
        .lock()
        .map_err(|e| e.to_string())?
        .update_settings(id, settings)
}

#[tauri::command]
pub fn remove_song(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    state.library.lock().map_err(|e| e.to_string())?.remove(id)
}
