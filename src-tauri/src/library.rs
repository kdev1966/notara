//! Bibliothèque de morceaux : catalogue SQLite et fichiers .mid copiés dans le dossier de l'app.
//!
//! Chaque morceau garde ses propres réglages : instrument (program change General MIDI),
//! vitesse (en pour cent du tempo d'origine) et hauteur (transposition en demi-tons).

use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::midi_file;

/// Le dernier son du piano de référence (ORLA Stage-Starter) : il joue les program change
/// 0 à 18, dans l'ordre General MIDI, et reste muet au-delà (vérifié à l'écoute le 2026-12-17).
pub const PROGRAM_MAX: u8 = 18;
pub const SPEED_MIN: u16 = 25;
pub const SPEED_MAX: u16 = 200;
pub const TRANSPOSE_MIN: i8 = -24;
pub const TRANSPOSE_MAX: i8 = 24;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Song {
    pub id: i64,
    pub title: String,
    pub file_name: String,
    /// Instrument : numéro de program change (0 à [`PROGRAM_MAX`], ordre General MIDI).
    pub program: u8,
    /// Vitesse en pour cent du tempo du fichier (100 = tempo d'origine).
    pub speed_percent: u16,
    /// Hauteur : transposition en demi-tons.
    pub transpose: i8,
    pub duration_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SongSettings {
    pub program: u8,
    pub speed_percent: u16,
    pub transpose: i8,
}

impl SongSettings {
    pub fn validate(&self) -> Result<(), String> {
        if self.program > PROGRAM_MAX {
            return Err(format!(
                "le piano n'a que les sons 1 à {} : le son {} serait muet",
                PROGRAM_MAX + 1,
                u16::from(self.program) + 1
            ));
        }
        if !(SPEED_MIN..=SPEED_MAX).contains(&self.speed_percent) {
            return Err(format!(
                "la vitesse doit être entre {SPEED_MIN} % et {SPEED_MAX} %"
            ));
        }
        if !(TRANSPOSE_MIN..=TRANSPOSE_MAX).contains(&self.transpose) {
            return Err(format!(
                "la hauteur doit être entre {TRANSPOSE_MIN} et +{TRANSPOSE_MAX} demi-tons"
            ));
        }
        Ok(())
    }
}

/// La bibliothèque : la base et le dossier où sont rangés les fichiers .mid.
pub struct Library {
    connection: Connection,
    songs_dir: PathBuf,
}

impl Library {
    /// Ouvre (ou crée) la bibliothèque dans `data_dir`.
    pub fn open(data_dir: &Path) -> Result<Self, String> {
        let songs_dir = data_dir.join("songs");
        fs::create_dir_all(&songs_dir).map_err(|error| error.to_string())?;
        let connection =
            Connection::open(data_dir.join("library.sqlite")).map_err(|error| error.to_string())?;
        connection
            .execute_batch(
                "CREATE TABLE IF NOT EXISTS songs (
                    id INTEGER PRIMARY KEY AUTOINCREMENT,
                    title TEXT NOT NULL,
                    file_name TEXT NOT NULL,
                    source_path TEXT,
                    program INTEGER NOT NULL DEFAULT 0,
                    speed_percent INTEGER NOT NULL DEFAULT 100,
                    transpose INTEGER NOT NULL DEFAULT 0,
                    duration_ms INTEGER NOT NULL DEFAULT 0,
                    added_at TEXT NOT NULL DEFAULT (datetime('now'))
                );
                CREATE UNIQUE INDEX IF NOT EXISTS songs_source ON songs(source_path);",
            )
            .map_err(|error| error.to_string())?;
        migrate(&connection)?;
        Ok(Self {
            connection,
            songs_dir,
        })
    }

    /// Ajoute un fichier .mid : le valide, le copie dans la bibliothèque et l'inscrit au catalogue.
    /// Un fichier déjà ajouté depuis le même chemin n'est pas ajouté une seconde fois : on rend
    /// le morceau existant.
    pub fn add(&self, source: &Path, program: u8) -> Result<Song, String> {
        let source_key = source.to_string_lossy().to_string();
        if let Some(id) = self.find_by_source(source)? {
            return self.get(id);
        }

        SongSettings {
            program,
            speed_percent: 100,
            transpose: 0,
        }
        .validate()?;
        let bytes = fs::read(source)
            .map_err(|error| format!("lecture de {} impossible : {error}", source.display()))?;
        let score = midi_file::parse(&bytes)?;
        let title = source
            .file_stem()
            .map(|stem| stem.to_string_lossy().to_string())
            .filter(|stem| !stem.trim().is_empty())
            .unwrap_or_else(|| "Sans titre".into());

        self.connection
            .execute(
                "INSERT INTO songs (title, file_name, source_path, program, duration_ms)
                 VALUES (?1, '', ?2, ?3, ?4)",
                params![
                    title,
                    source_key,
                    program,
                    i64::try_from(score.duration_us / 1000).unwrap_or(i64::MAX)
                ],
            )
            .map_err(|error| error.to_string())?;
        let id = self.connection.last_insert_rowid();
        let file_name = format!("{id}.mid");
        let copied = fs::write(self.songs_dir.join(&file_name), &bytes)
            .map_err(|error| error.to_string())
            .and_then(|()| {
                self.connection
                    .execute(
                        "UPDATE songs SET file_name = ?1 WHERE id = ?2",
                        params![file_name, id],
                    )
                    .map(|_| ())
                    .map_err(|error| error.to_string())
            });
        if let Err(error) = copied {
            let _ = self
                .connection
                .execute("DELETE FROM songs WHERE id = ?1", params![id]);
            return Err(error);
        }
        self.get(id)
    }

    /// Le morceau déjà ajouté depuis ce chemin, s'il y en a un.
    pub fn find_by_source(&self, source: &Path) -> Result<Option<i64>, String> {
        self.connection
            .query_row(
                "SELECT id FROM songs WHERE source_path = ?1",
                params![source.to_string_lossy()],
                |row| row.get::<_, i64>(0),
            )
            .optional()
            .map_err(|error| error.to_string())
    }

    pub fn list(&self) -> Result<Vec<Song>, String> {
        let mut statement = self
            .connection
            .prepare(
                "SELECT id, title, file_name, program, speed_percent, transpose, duration_ms
                 FROM songs ORDER BY title COLLATE NOCASE",
            )
            .map_err(|error| error.to_string())?;
        let songs = statement
            .query_map([], row_to_song)
            .map_err(|error| error.to_string())?
            .collect::<Result<Vec<_>, _>>()
            .map_err(|error| error.to_string())?;
        Ok(songs)
    }

    pub fn get(&self, id: i64) -> Result<Song, String> {
        self.connection
            .query_row(
                "SELECT id, title, file_name, program, speed_percent, transpose, duration_ms
                 FROM songs WHERE id = ?1",
                params![id],
                row_to_song,
            )
            .optional()
            .map_err(|error| error.to_string())?
            .ok_or_else(|| format!("morceau {id} introuvable"))
    }

    pub fn update_settings(&self, id: i64, settings: SongSettings) -> Result<Song, String> {
        settings.validate()?;
        let changed = self
            .connection
            .execute(
                "UPDATE songs SET program = ?1, speed_percent = ?2, transpose = ?3 WHERE id = ?4",
                params![
                    settings.program,
                    settings.speed_percent,
                    settings.transpose,
                    id
                ],
            )
            .map_err(|error| error.to_string())?;
        if changed == 0 {
            return Err(format!("morceau {id} introuvable"));
        }
        self.get(id)
    }

    /// Retire le morceau du catalogue, puis sa copie. Une copie impossible à supprimer reste sur
    /// le disque sans gêner : les numéros, donc les noms de fichiers, ne resservent jamais.
    pub fn remove(&self, id: i64) -> Result<(), String> {
        let song = self.get(id)?;
        self.connection
            .execute("DELETE FROM songs WHERE id = ?1", params![id])
            .map_err(|error| error.to_string())?;
        let path = self.songs_dir.join(&song.file_name);
        if let Err(error) = fs::remove_file(&path) {
            eprintln!("copie non supprimée ({}) : {error}", path.display());
        }
        Ok(())
    }

    /// Le contenu du fichier .mid d'un morceau.
    pub fn read_file(&self, song: &Song) -> Result<Vec<u8>, String> {
        fs::read(self.songs_dir.join(&song.file_name)).map_err(|error| error.to_string())
    }
}

/// Met la base à jour d'une version à l'autre (PRAGMA user_version).
///
/// Version 1 : les pièces importées avec l'orgue d'église GM (19), muet sur le Stage-Starter,
/// prennent le son de piano ; plus généralement, aucun son au-delà de [`PROGRAM_MAX`] ne reste.
fn migrate(connection: &Connection) -> Result<(), String> {
    let version: i64 = connection
        .query_row("PRAGMA user_version", [], |row| row.get(0))
        .map_err(|error| error.to_string())?;
    if version < 1 {
        connection
            .execute(
                "UPDATE songs SET program = ?1 WHERE program > ?2",
                params![crate::import::IMPORT_PROGRAM, PROGRAM_MAX],
            )
            .map_err(|error| error.to_string())?;
        connection
            .execute_batch("PRAGMA user_version = 1")
            .map_err(|error| error.to_string())?;
    }
    Ok(())
}

fn row_to_song(row: &rusqlite::Row<'_>) -> rusqlite::Result<Song> {
    Ok(Song {
        id: row.get(0)?,
        title: row.get(1)?,
        file_name: row.get(2)?,
        program: row.get(3)?,
        speed_percent: row.get(4)?,
        transpose: row.get(5)?,
        duration_ms: u64::try_from(row.get::<_, i64>(6)?).unwrap_or(0),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::midi_file::tests::sample_midi;

    fn library_with_file(name: &str) -> (tempfile::TempDir, Library, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::open(&dir.path().join("data")).unwrap();
        let source = dir.path().join(name);
        fs::write(&source, sample_midi(&[(60, 480), (64, 480)], 500_000)).unwrap();
        (dir, library, source)
    }

    #[test]
    fn add_copies_the_file_and_records_the_song() {
        let (dir, library, source) = library_with_file("Maqâm Rast (gamme).mid");
        let song = library.add(&source, 16).unwrap();
        assert_eq!(song.title, "Maqâm Rast (gamme)");
        assert_eq!(song.program, 16);
        assert_eq!(song.speed_percent, 100);
        assert_eq!(song.transpose, 0);
        assert_eq!(song.duration_ms, 1000);
        let copy = dir.path().join("data/songs").join(&song.file_name);
        assert_eq!(fs::read(copy).unwrap(), fs::read(&source).unwrap());
        assert_eq!(library.list().unwrap(), vec![song]);
    }

    #[test]
    fn adding_the_same_file_twice_keeps_one_song() {
        let (_dir, library, source) = library_with_file("a.mid");
        let first = library.add(&source, 0).unwrap();
        let second = library.add(&source, 5).unwrap();
        assert_eq!(first, second);
        assert_eq!(library.list().unwrap().len(), 1);
    }

    #[test]
    fn add_rejects_a_file_that_is_not_midi() {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::open(dir.path()).unwrap();
        let source = dir.path().join("faux.mid");
        fs::write(&source, b"hello").unwrap();
        assert!(library.add(&source, 0).is_err());
        assert!(library.list().unwrap().is_empty());
    }

    #[test]
    fn validate_refuses_the_highest_program_without_overflow() {
        let settings = SongSettings {
            program: u8::MAX,
            speed_percent: 100,
            transpose: 0,
        };
        assert!(settings.validate().unwrap_err().contains("le son 256"));
    }

    #[test]
    fn a_copy_that_cannot_be_deleted_does_not_block_the_removal() {
        let (dir, library, source) = library_with_file("a.mid");
        let song = library.add(&source, 0).unwrap();
        // Un dossier à la place de la copie : `remove_file` échoue sur tous les systèmes.
        let copy = dir.path().join("data/songs").join(&song.file_name);
        fs::remove_file(&copy).unwrap();
        fs::create_dir(&copy).unwrap();
        assert_eq!(library.remove(song.id), Ok(()));
        assert!(library.list().unwrap().is_empty());
    }

    #[test]
    fn each_song_keeps_its_own_settings() {
        let (dir, library, source) = library_with_file("a.mid");
        let other = dir.path().join("b.mid");
        fs::write(&other, sample_midi(&[(62, 480)], 500_000)).unwrap();
        let a = library.add(&source, 0).unwrap();
        let b = library.add(&other, 0).unwrap();

        let settings = SongSettings {
            program: 12,
            speed_percent: 75,
            transpose: -3,
        };
        let updated = library.update_settings(a.id, settings).unwrap();
        assert_eq!(
            (updated.program, updated.speed_percent, updated.transpose),
            (12, 75, -3)
        );
        assert_eq!(library.get(b.id).unwrap(), b);
    }

    #[test]
    fn settings_survive_reopening_the_library() {
        let (dir, library, source) = library_with_file("a.mid");
        let song = library.add(&source, 0).unwrap();
        let settings = SongSettings {
            program: 10,
            speed_percent: 150,
            transpose: 2,
        };
        library.update_settings(song.id, settings).unwrap();
        drop(library);
        let reopened = Library::open(&dir.path().join("data")).unwrap();
        let song = reopened.get(song.id).unwrap();
        assert_eq!(
            (song.program, song.speed_percent, song.transpose),
            (10, 150, 2)
        );
    }

    #[test]
    fn out_of_range_settings_are_refused() {
        let (_dir, library, source) = library_with_file("a.mid");
        let song = library.add(&source, 0).unwrap();
        for bad in [
            SongSettings {
                program: PROGRAM_MAX + 1,
                speed_percent: 100,
                transpose: 0,
            },
            SongSettings {
                program: 0,
                speed_percent: 10,
                transpose: 0,
            },
            SongSettings {
                program: 0,
                speed_percent: 500,
                transpose: 0,
            },
            SongSettings {
                program: 0,
                speed_percent: 100,
                transpose: 30,
            },
        ] {
            assert!(library.update_settings(song.id, bad).is_err());
        }
        assert_eq!(library.get(song.id).unwrap(), song);
    }

    #[test]
    fn opening_an_old_library_gives_the_piano_sound_to_silent_songs() {
        let (dir, library, source) = library_with_file("a.mid");
        let song = library.add(&source, 5).unwrap();
        // Une base d'avant la version 1 : pièce importée avec l'orgue d'église GM (19).
        library
            .connection
            .execute_batch(&format!(
                "UPDATE songs SET program = 19 WHERE id = {}; PRAGMA user_version = 0;",
                song.id
            ))
            .unwrap();
        drop(library);
        let reopened = Library::open(&dir.path().join("data")).unwrap();
        assert_eq!(reopened.get(song.id).unwrap().program, 0);
    }

    #[test]
    fn the_update_runs_once_and_keeps_the_sounds_chosen_afterwards() {
        let (dir, library, source) = library_with_file("a.mid");
        let song = library.add(&source, 3).unwrap();
        drop(library);
        let reopened = Library::open(&dir.path().join("data")).unwrap();
        assert_eq!(reopened.get(song.id).unwrap().program, 3);
    }

    #[test]
    fn remove_deletes_the_song_and_its_file() {
        let (dir, library, source) = library_with_file("a.mid");
        let song = library.add(&source, 0).unwrap();
        library.remove(song.id).unwrap();
        assert!(library.list().unwrap().is_empty());
        assert!(!dir.path().join("data/songs").join(&song.file_name).exists());
    }
}
