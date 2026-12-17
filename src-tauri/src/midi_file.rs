//! Lecture d'un fichier .mid (midly) en une liste de messages MIDI datés en microsecondes.
//!
//! Toutes les pistes sont fusionnées et la carte des tempos est appliquée, si bien que le
//! lecteur n'a plus qu'à envoyer chaque message à son heure.

use midly::{live::LiveEvent, MetaMessage, Smf, Timing, TrackEventKind};

/// Tempo MIDI par défaut : 120 noires par minute.
const DEFAULT_TEMPO_US_PER_QUARTER: u64 = 500_000;

/// Un message MIDI de canal (note, pitch bend, contrôleur…) et son heure depuis le début.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TimedMessage {
    pub at_us: u64,
    pub bytes: Vec<u8>,
}

/// Un morceau prêt à jouer.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Score {
    pub messages: Vec<TimedMessage>,
    pub duration_us: u64,
}

/// Lit un fichier .mid. Échoue si le fichier n'est pas un MIDI valide.
pub fn parse(bytes: &[u8]) -> Result<Score, String> {
    let smf = Smf::parse(bytes).map_err(|error| format!("fichier MIDI illisible : {error}"))?;

    // Fusion des pistes par position absolue en ticks ; l'ordre d'origine départage les égalités.
    let mut events = Vec::new();
    for (track_index, track) in smf.tracks.iter().enumerate() {
        let mut tick: u64 = 0;
        for (event_index, event) in track.iter().enumerate() {
            tick += u64::from(event.delta.as_int());
            events.push((tick, track_index, event_index, event.kind));
        }
    }
    events.sort_by_key(|(tick, track, index, _)| (*tick, *track, *index));

    let mut messages = Vec::new();
    let mut tempo = DEFAULT_TEMPO_US_PER_QUARTER;
    let mut last_tick: u64 = 0;
    let mut now_us: u64 = 0;
    for (tick, _, _, kind) in events {
        now_us += ticks_to_us(tick - last_tick, smf.header.timing, tempo);
        last_tick = tick;
        match kind {
            TrackEventKind::Meta(MetaMessage::Tempo(value)) => {
                tempo = u64::from(value.as_int()).max(1);
            }
            TrackEventKind::Midi { channel, message } => {
                let mut bytes = Vec::with_capacity(3);
                LiveEvent::Midi { channel, message }
                    .write_std(&mut bytes)
                    .map_err(|error| error.to_string())?;
                messages.push(TimedMessage {
                    at_us: now_us,
                    bytes,
                });
            }
            _ => {}
        }
    }

    Ok(Score {
        messages,
        duration_us: now_us,
    })
}

fn ticks_to_us(ticks: u64, timing: Timing, tempo_us_per_quarter: u64) -> u64 {
    match timing {
        Timing::Metrical(per_quarter) => {
            let per_quarter = u64::from(per_quarter.as_int()).max(1);
            ticks * tempo_us_per_quarter / per_quarter
        }
        Timing::Timecode(fps, subframes) => {
            let per_second = (fps.as_f32() * f32::from(subframes)).max(1.0) as u64;
            ticks * 1_000_000 / per_second
        }
    }
}

#[cfg(test)]
pub mod tests {
    use super::*;

    /// Fabrique un petit fichier .mid : `notes` (hauteur, durée en ticks) à 480 ticks par noire,
    /// tempo donné, avec un pitch bend au début pour vérifier qu'il est gardé (quarts de ton).
    pub fn sample_midi(notes: &[(u8, u32)], tempo_us: u32) -> Vec<u8> {
        let mut track: Vec<u8> = Vec::new();
        // Tempo
        track.extend([0x00, 0xFF, 0x51, 0x03]);
        track.extend(&tempo_us.to_be_bytes()[1..]);
        // Pitch bend d'un quart de ton vers le haut sur le canal 0 (valeur 0x2000 + 0x0800)
        track.extend([0x00, 0xE0, 0x00, 0x50]);
        for &(key, length) in notes {
            track.extend([0x00, 0x90, key, 0x60]);
            track.extend(var_len(length));
            track.extend([0x80, key, 0x00]);
        }
        track.extend([0x00, 0xFF, 0x2F, 0x00]);

        let mut file = Vec::new();
        file.extend(b"MThd");
        file.extend(6u32.to_be_bytes());
        file.extend(0u16.to_be_bytes());
        file.extend(1u16.to_be_bytes());
        file.extend(480u16.to_be_bytes());
        file.extend(b"MTrk");
        file.extend((track.len() as u32).to_be_bytes());
        file.extend(track);
        file
    }

    fn var_len(mut value: u32) -> Vec<u8> {
        let mut out = vec![(value & 0x7F) as u8];
        value >>= 7;
        while value > 0 {
            out.insert(0, ((value & 0x7F) as u8) | 0x80);
            value >>= 7;
        }
        out
    }

    #[test]
    fn parse_converts_ticks_to_microseconds_with_tempo() {
        // Deux noires à 120 bpm : 500 ms chacune.
        let score = parse(&sample_midi(&[(60, 480), (62, 480)], 500_000)).unwrap();
        let notes: Vec<_> = score
            .messages
            .iter()
            .filter(|m| m.bytes[0] & 0xF0 == 0x90)
            .map(|m| (m.at_us, m.bytes[1]))
            .collect();
        assert_eq!(notes, vec![(0, 60), (500_000, 62)]);
        assert_eq!(score.duration_us, 1_000_000);
    }

    #[test]
    fn parse_follows_a_faster_tempo() {
        // 240 bpm : une noire dure 250 ms.
        let score = parse(&sample_midi(&[(60, 480)], 250_000)).unwrap();
        assert_eq!(score.duration_us, 250_000);
    }

    #[test]
    fn parse_keeps_pitch_bends_for_quarter_tones() {
        let score = parse(&sample_midi(&[(60, 480)], 500_000)).unwrap();
        assert_eq!(score.messages[0].bytes, vec![0xE0, 0x00, 0x50]);
    }

    #[test]
    fn parse_rejects_garbage() {
        assert!(parse(b"not a midi file").is_err());
    }
}
