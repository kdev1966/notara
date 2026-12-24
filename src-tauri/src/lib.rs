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

impl AppState {
    /// Arrête la lecture en cours, s'il y en a une, et attend que les notes soient coupées.
    pub fn stop_playback(&self) -> Result<(), String> {
        if let Some(current) = self.playback.lock().map_err(|e| e.to_string())?.take() {
            current.stop();
        }
        Ok(())
    }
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
        .build(tauri::generate_context!())
        .expect("error while running tauri application")
        .run(on_run_event);
}

/// À la fermeture, le processus se termine sans attendre le thread de lecture : on l'arrête
/// d'abord, sinon une note peut rester tenue sur le piano.
fn on_run_event<R: tauri::Runtime>(app: &tauri::AppHandle<R>, event: tauri::RunEvent) {
    if let tauri::RunEvent::Exit = event
        && let Some(state) = app.try_state::<AppState>()
    {
        let _ = state.stop_playback();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use std::time::Duration;

    #[derive(Clone, Default)]
    struct Recorder(Arc<Mutex<Vec<Vec<u8>>>>);

    impl player::MidiSink for Recorder {
        fn send(&mut self, bytes: &[u8]) -> Result<(), String> {
            self.0.lock().unwrap().push(bytes.to_vec());
            Ok(())
        }
    }

    #[test]
    fn closing_the_app_silences_the_piano_before_returning() {
        let dir = tempfile::tempdir().unwrap();
        let recorder = Recorder::default();
        let messages = [(0, vec![0x90, 60, 90]), (60_000_000, vec![0x80, 60, 0])]
            .map(|(at_us, bytes)| midi_file::TimedMessage { at_us, bytes })
            .to_vec();
        let playback = player::play(recorder.clone(), messages, |_| {});
        let app = tauri::test::mock_app();
        app.manage(AppState {
            library: Mutex::new(library::Library::open(dir.path()).unwrap()),
            playback: Mutex::new(Some(playback)),
        });
        std::thread::sleep(Duration::from_millis(30));

        on_run_event(app.handle(), tauri::RunEvent::Exit);

        let sent = recorder.0.lock().unwrap().clone();
        assert!(sent.contains(&vec![0x90, 60, 90]));
        assert!(
            sent.contains(&vec![0xB0, 123, 0]),
            "notes tenues : {sent:?}"
        );
    }
}
