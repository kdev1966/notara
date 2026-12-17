//! Les commandes appelées par l'interface.

use std::path::PathBuf;

use tauri::{AppHandle, Emitter, Manager, State};

use crate::import::{self, ImportReport};
use crate::library::{Song, SongSettings};
use crate::{AppState, midi_file, midi_out, player};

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

#[tauri::command]
pub fn list_midi_outputs() -> Result<Vec<String>, String> {
    midi_out::output_names()
}

/// Joue un morceau vers la sortie MIDI choisie, avec ses réglages ; arrête la lecture en cours.
/// La progression arrive à l'interface par l'événement `playback`.
#[tauri::command]
pub fn play_song(
    app: AppHandle,
    state: State<'_, AppState>,
    id: i64,
    output: String,
) -> Result<(), String> {
    let (song, bytes) = {
        let library = state.library.lock().map_err(|e| e.to_string())?;
        let song = library.get(id)?;
        let bytes = library.read_file(&song)?;
        (song, bytes)
    };
    let score = midi_file::parse(&bytes)?;
    let messages = player::prepare(
        &score,
        SongSettings {
            program: song.program,
            speed_percent: song.speed_percent,
            transpose: song.transpose,
        },
    );

    let mut playback = state.playback.lock().map_err(|e| e.to_string())?;
    if let Some(current) = playback.take() {
        current.stop();
    }
    let connection = midi_out::connect(&output)?;
    *playback = Some(player::play(connection, messages, move |event| {
        let _ = app.emit("playback", &event);
    }));
    Ok(())
}

#[tauri::command]
pub fn stop_playback(state: State<'_, AppState>) -> Result<(), String> {
    if let Some(current) = state.playback.lock().map_err(|e| e.to_string())?.take() {
        current.stop();
    }
    Ok(())
}

/// Importe les pièces de ~/Music/Orgue (ou de `NOTARA_IMPORT_DIR`) avec l'orgue d'église.
#[tauri::command]
pub fn import_orgue(app: AppHandle, state: State<'_, AppState>) -> Result<ImportReport, String> {
    let home = app.path().home_dir().map_err(|e| e.to_string())?;
    let library = state.library.lock().map_err(|e| e.to_string())?;
    import::import_folder(
        &library,
        &import::default_folder(&home),
        import::ORGAN_PROGRAM,
    )
}
