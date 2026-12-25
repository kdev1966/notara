//! Lecture d'un morceau vers une sortie MIDI, avec les réglages du morceau.
//!
//! `prepare` applique les réglages (instrument par program change, vitesse, hauteur) et
//! `play` envoie chaque message à son heure dans un thread, jusqu'à la fin ou à l'arrêt.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::library::SongSettings;
use crate::midi_file::{Score, TimedMessage};

/// Canal de batterie General MIDI (le canal 10, numéroté 9) : ni program change ni transposition.
const DRUM_CHANNEL: u8 = 9;

/// Les contrôleurs que « Reset All Controllers » laisse tels quels, avec leur valeur par défaut :
/// le volume et la position gauche-droite.
const KEPT_BY_RESET: [(u8, u8); 2] = [(7, 100), (10, 64)];

/// Une sortie MIDI : le vrai port (midir) ou, dans les tests, un enregistreur.
pub trait MidiSink: Send + 'static {
    fn send(&mut self, bytes: &[u8]) -> Result<(), String>;
}

/// Ce que la lecture signale à l'interface.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum PlaybackEvent {
    /// Une touche s'enfonce (`on`) ou se relâche, hauteur après transposition.
    Note { key: u8, on: bool },
    /// La lecture est finie (`stopped` si on l'a arrêtée), avec l'erreur éventuelle.
    Ended {
        stopped: bool,
        error: Option<String>,
    },
}

/// Rend les messages à envoyer : instrument, vitesse et hauteur du morceau appliqués.
pub fn prepare(score: &Score, settings: SongSettings) -> Vec<TimedMessage> {
    let speed = u64::from(settings.speed_percent.max(1));
    let channels: BTreeSet<u8> = score
        .messages
        .iter()
        .filter_map(|message| channel_of(&message.bytes))
        .collect();

    let mut out: Vec<TimedMessage> = channels
        .iter()
        .filter(|&&channel| channel != DRUM_CHANNEL)
        .map(|&channel| TimedMessage {
            at_us: 0,
            bytes: vec![0xC0 | channel, settings.program],
        })
        .collect();

    for message in &score.messages {
        let status = message.bytes[0] & 0xF0;
        let channel = message.bytes[0] & 0x0F;
        if status == 0xC0 {
            // L'instrument du morceau remplace celui du fichier.
            continue;
        }
        if status == 0xB0 && matches!(message.bytes[1], 0 | 32) {
            // Bank Select : il changerait de banque, donc le son choisi pour le morceau.
            continue;
        }
        let mut bytes = message.bytes.clone();
        if matches!(status, 0x80 | 0x90 | 0xA0) && channel != DRUM_CHANNEL {
            let key = i16::from(bytes[1]) + i16::from(settings.transpose);
            if !(0..=127).contains(&key) {
                continue;
            }
            bytes[1] = key as u8;
        }
        out.push(TimedMessage {
            at_us: message.at_us * 100 / speed,
            bytes,
        });
    }
    out
}

fn channel_of(bytes: &[u8]) -> Option<u8> {
    let status = *bytes.first()?;
    (0x80..0xF0).contains(&status).then_some(status & 0x0F)
}

/// Ce que dit un message pour le clavier : `Some((touche, enfoncée))` pour une note.
fn note_of(bytes: &[u8]) -> Option<(u8, bool)> {
    if bytes.len() < 3 || bytes[0] & 0x0F == DRUM_CHANNEL {
        return None;
    }
    match bytes[0] & 0xF0 {
        0x90 => Some((bytes[1], bytes[2] > 0)),
        0x80 => Some((bytes[1], false)),
        _ => None,
    }
}

/// Une lecture en cours.
pub struct Playback {
    stop: Arc<AtomicBool>,
    thread: Option<JoinHandle<()>>,
}

impl Playback {
    /// Arrête la lecture et attend que le thread ait coupé les notes.
    pub fn stop(mut self) {
        self.stop.store(true, Ordering::SeqCst);
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }

    pub fn is_finished(&self) -> bool {
        self.thread
            .as_ref()
            .is_none_or(|thread| thread.is_finished())
    }
}

impl Drop for Playback {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::SeqCst);
    }
}

/// Lance la lecture de `messages` (déjà préparés) vers `sink` dans un thread.
pub fn play<S, F>(mut sink: S, messages: Vec<TimedMessage>, mut on_event: F) -> Playback
where
    S: MidiSink,
    F: FnMut(PlaybackEvent) + Send + 'static,
{
    let stop = Arc::new(AtomicBool::new(false));
    let stop_flag = Arc::clone(&stop);
    let thread = std::thread::spawn(move || {
        let channels: BTreeSet<u8> = messages
            .iter()
            .filter_map(|message| channel_of(&message.bytes))
            .collect();
        let start = Instant::now();
        let mut error = None;
        for message in &messages {
            if !wait_until(start, message.at_us, &stop_flag) {
                break;
            }
            if let Err(e) = sink.send(&message.bytes) {
                error = Some(e);
                break;
            }
            if let Some((key, on)) = note_of(&message.bytes) {
                on_event(PlaybackEvent::Note { key, on });
            }
        }
        let stopped = stop_flag.load(Ordering::SeqCst);
        // Rien ne doit rester enfoncé, désaccordé ni baissé sur le piano.
        for channel in channels {
            let _ = sink.send(&[0xB0 | channel, 123, 0]); // All Notes Off
            let _ = sink.send(&[0xB0 | channel, 121, 0]); // Reset All Controllers
            for (control, default) in KEPT_BY_RESET {
                let changed = messages
                    .iter()
                    .any(|message| message.bytes.starts_with(&[0xB0 | channel, control]));
                if changed {
                    let _ = sink.send(&[0xB0 | channel, control, default]);
                }
            }
            let _ = sink.send(&[0xB0 | channel, 64, 0]); // pédale relâchée
            let _ = sink.send(&[0xE0 | channel, 0x00, 0x40]); // pitch bend au centre
        }
        on_event(PlaybackEvent::Ended { stopped, error });
    });
    Playback {
        stop,
        thread: Some(thread),
    }
}

/// Attend l'heure `at_us` depuis `start` par petits pas ; `false` si on a demandé l'arrêt.
fn wait_until(start: Instant, at_us: u64, stop: &AtomicBool) -> bool {
    let target = Duration::from_micros(at_us);
    loop {
        if stop.load(Ordering::SeqCst) {
            return false;
        }
        let elapsed = start.elapsed();
        if elapsed >= target {
            return true;
        }
        std::thread::sleep((target - elapsed).min(Duration::from_millis(5)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Mutex;

    fn score(messages: &[(u64, &[u8])]) -> Score {
        Score {
            messages: messages
                .iter()
                .map(|(at_us, bytes)| TimedMessage {
                    at_us: *at_us,
                    bytes: bytes.to_vec(),
                })
                .collect(),
            duration_us: messages.last().map_or(0, |(at, _)| *at),
        }
    }

    fn settings(program: u8, speed_percent: u16, transpose: i8) -> SongSettings {
        SongSettings {
            program,
            speed_percent,
            transpose,
        }
    }

    #[test]
    fn prepare_sends_the_song_instrument_on_each_channel_first() {
        let score = score(&[
            (0, &[0xC0, 5]), // instrument du fichier : remplacé
            (0, &[0x90, 60, 90]),
            (0, &[0x91, 48, 90]),
            (0, &[0x99, 36, 90]), // batterie
        ]);
        let out = prepare(&score, settings(19, 100, 0));
        let programs: Vec<_> = out
            .iter()
            .filter(|m| m.bytes[0] & 0xF0 == 0xC0)
            .map(|m| (m.at_us, m.bytes.clone()))
            .collect();
        assert_eq!(programs, vec![(0, vec![0xC0, 19]), (0, vec![0xC1, 19])]);
        assert_eq!(out[0].bytes, vec![0xC0, 19]);
    }

    #[test]
    fn prepare_scales_time_with_speed() {
        let score = score(&[(0, &[0x90, 60, 90]), (1_000_000, &[0x80, 60, 0])]);
        let half = prepare(&score, settings(0, 50, 0));
        assert_eq!(half.last().unwrap().at_us, 2_000_000);
        let double = prepare(&score, settings(0, 200, 0));
        assert_eq!(double.last().unwrap().at_us, 500_000);
    }

    #[test]
    fn prepare_transposes_notes_but_not_drums() {
        let score = score(&[
            (0, &[0x90, 60, 90]),
            (0, &[0x80, 60, 0]),
            (0, &[0x99, 36, 90]),
        ]);
        let out = prepare(&score, settings(0, 100, -3));
        let notes: Vec<_> = out
            .iter()
            .filter(|m| m.bytes[0] & 0xE0 == 0x80)
            .map(|m| m.bytes.clone())
            .collect();
        assert_eq!(
            notes,
            vec![vec![0x90, 57, 90], vec![0x80, 57, 0], vec![0x99, 36, 90]]
        );
    }

    #[test]
    fn prepare_drops_notes_pushed_out_of_range() {
        let score = score(&[(0, &[0x90, 126, 90]), (0, &[0x90, 60, 90])]);
        let out = prepare(&score, settings(0, 100, 5));
        let keys: Vec<_> = out
            .iter()
            .filter(|m| m.bytes[0] == 0x90)
            .map(|m| m.bytes[1])
            .collect();
        assert_eq!(keys, vec![65]);
    }

    #[test]
    fn prepare_keeps_pitch_bends_for_quarter_tones() {
        let score = score(&[(0, &[0xE0, 0x00, 0x50]), (0, &[0x90, 60, 90])]);
        let out = prepare(&score, settings(0, 100, 2));
        assert!(out.iter().any(|m| m.bytes == vec![0xE0, 0x00, 0x50]));
    }

    #[test]
    fn prepare_drops_the_bank_select_of_the_file() {
        let score = score(&[
            (0, &[0xB0, 0, 1]),   // Bank Select (poids fort)
            (0, &[0xB0, 32, 2]),  // Bank Select (poids faible)
            (0, &[0xB0, 7, 100]), // volume : gardé
            (0, &[0x90, 60, 90]),
        ]);
        let controls: Vec<_> = prepare(&score, settings(16, 100, 0))
            .into_iter()
            .filter(|m| m.bytes[0] & 0xF0 == 0xB0)
            .map(|m| m.bytes)
            .collect();
        assert_eq!(controls, vec![vec![0xB0, 7, 100]]);
    }

    /// Les messages reçus et l'instant où chacun est arrivé depuis le premier.
    type Sent = Arc<Mutex<Vec<(Duration, Vec<u8>)>>>;

    #[derive(Clone, Default)]
    struct Recorder(Sent, Option<Instant>);

    impl MidiSink for Recorder {
        fn send(&mut self, bytes: &[u8]) -> Result<(), String> {
            let start = *self.1.get_or_insert_with(Instant::now);
            self.0
                .lock()
                .unwrap()
                .push((start.elapsed(), bytes.to_vec()));
            Ok(())
        }
    }

    fn run_to_end(messages: Vec<TimedMessage>) -> (Recorder, Vec<PlaybackEvent>) {
        let recorder = Recorder::default();
        let events = Arc::new(Mutex::new(Vec::new()));
        let sink = recorder.clone();
        let seen = Arc::clone(&events);
        let playback = play(sink, messages, move |event| {
            seen.lock().unwrap().push(event)
        });
        while !playback.is_finished() {
            std::thread::sleep(Duration::from_millis(5));
        }
        let events = events.lock().unwrap().clone();
        (recorder, events)
    }

    #[test]
    fn play_sends_each_message_at_its_time_then_silences_the_piano() {
        let messages = prepare(
            &score(&[(0, &[0x90, 60, 90]), (60_000, &[0x80, 60, 0])]),
            settings(0, 100, 0),
        );
        let (recorder, events) = run_to_end(messages);
        let sent = recorder.0.lock().unwrap().clone();
        let bytes: Vec<_> = sent.iter().map(|(_, b)| b.clone()).collect();
        assert_eq!(
            bytes,
            vec![
                vec![0xC0, 0],
                vec![0x90, 60, 90],
                vec![0x80, 60, 0],
                vec![0xB0, 123, 0],
                vec![0xB0, 121, 0],
                vec![0xB0, 64, 0],
                vec![0xE0, 0x00, 0x40],
            ]
        );
        assert!(
            sent[2].0 >= Duration::from_millis(55),
            "note off trop tôt : {:?}",
            sent[2].0
        );
        assert_eq!(
            events,
            vec![
                PlaybackEvent::Note { key: 60, on: true },
                PlaybackEvent::Note { key: 60, on: false },
                PlaybackEvent::Ended {
                    stopped: false,
                    error: None
                },
            ]
        );
    }

    #[test]
    fn the_end_restores_the_controllers_the_song_changed() {
        let messages = prepare(
            &score(&[
                (0, &[0x90, 60, 90]),
                (0, &[0x91, 48, 90]),
                (0, &[0xB0, 7, 0]), // volume à zéro, sur le premier canal seulement
                (0, &[0xB0, 11, 0]), // expression à zéro
            ]),
            settings(0, 100, 0),
        );
        let (recorder, _) = run_to_end(messages);
        let sent = recorder.0.lock().unwrap().clone();
        let bytes: Vec<_> = sent.into_iter().map(|(_, b)| b).collect();
        let last_volume = bytes.iter().rfind(|b| b[..2] == [0xB0, 7]);
        assert_eq!(last_volume, Some(&vec![0xB0, 7, 100]));
        let faded = bytes.iter().position(|b| *b == [0xB0, 11, 0]);
        let reset = bytes.iter().position(|b| *b == [0xB0, 121, 0]);
        assert!(reset > faded, "contrôleurs non remis à zéro : {bytes:?}");
        assert!(bytes.contains(&vec![0xB1, 121, 0]));
        assert!(!bytes.iter().any(|b| b[..2] == [0xB1, 7]));
    }

    #[test]
    fn stop_cuts_the_playback_and_releases_the_notes() {
        let recorder = Recorder::default();
        let events = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&events);
        let messages = prepare(
            &score(&[(0, &[0x90, 60, 90]), (10_000_000, &[0x80, 60, 0])]),
            settings(0, 100, 0),
        );
        let playback = play(recorder.clone(), messages, move |e| {
            seen.lock().unwrap().push(e)
        });
        std::thread::sleep(Duration::from_millis(30));
        let asked = Instant::now();
        playback.stop();
        assert!(asked.elapsed() < Duration::from_millis(500));
        let bytes: Vec<_> = recorder
            .0
            .lock()
            .unwrap()
            .iter()
            .map(|(_, b)| b.clone())
            .collect();
        assert!(!bytes.contains(&vec![0x80, 60, 0]));
        assert!(bytes.contains(&vec![0xB0, 123, 0]));
        assert_eq!(
            events.lock().unwrap().last(),
            Some(&PlaybackEvent::Ended {
                stopped: true,
                error: None
            })
        );
    }

    #[test]
    fn a_failing_output_ends_the_playback_with_its_error() {
        struct Broken;
        impl MidiSink for Broken {
            fn send(&mut self, _: &[u8]) -> Result<(), String> {
                Err("piano débranché".into())
            }
        }
        let events = Arc::new(Mutex::new(Vec::new()));
        let seen = Arc::clone(&events);
        let playback = play(
            Broken,
            vec![TimedMessage {
                at_us: 0,
                bytes: vec![0x90, 60, 90],
            }],
            move |e| seen.lock().unwrap().push(e),
        );
        while !playback.is_finished() {
            std::thread::sleep(Duration::from_millis(5));
        }
        assert_eq!(
            events.lock().unwrap().clone(),
            vec![PlaybackEvent::Ended {
                stopped: false,
                error: Some("piano débranché".into())
            }]
        );
    }
}
