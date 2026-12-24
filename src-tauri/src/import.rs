//! Import d'un dossier de pièces existantes (par défaut ~/Music/Orgue) dans la bibliothèque.
//!
//! Choix du développeur : toutes les pièces importées prennent le son de piano, parce que les
//! orgues du Stage-Starter restent parfois muets par MIDI (cause non trouvée au 2026-12-24) ;
//! l'instrument se change ensuite morceau par morceau.

use std::fs;
use std::path::{Path, PathBuf};

use serde::Serialize;

use crate::library::{Library, Song};

/// Program change donné aux pièces importées : le piano (« Acoustic Grand Piano »).
pub const IMPORT_PROGRAM: u8 = 0;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportReport {
    pub folder: String,
    pub added: usize,
    pub already_there: usize,
    /// Les fichiers refusés : nom et raison.
    pub failed: Vec<(String, String)>,
}

/// Le résultat d'un ajout à la main.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AddReport {
    /// La bibliothèque à jour, avec les fichiers acceptés.
    pub songs: Vec<Song>,
    /// Les fichiers refusés : nom et raison.
    pub failed: Vec<(String, String)>,
}

/// Ajoute des fichiers choisis à la main. Un fichier refusé n'empêche pas d'ajouter les autres.
pub fn add_files(library: &Library, files: &[PathBuf], program: u8) -> Result<AddReport, String> {
    let failed = files
        .iter()
        .filter_map(|file| {
            let error = library.add(file, program).err()?;
            Some((file_name(file), error))
        })
        .collect();
    Ok(AddReport {
        songs: library.list()?,
        failed,
    })
}

fn file_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().to_string())
        .unwrap_or_default()
}

/// Le dossier à importer : `NOTARA_IMPORT_DIR` s'il est donné, sinon ~/Music/Orgue.
pub fn default_folder(home: &Path) -> PathBuf {
    match std::env::var("NOTARA_IMPORT_DIR") {
        Ok(dir) if !dir.trim().is_empty() => PathBuf::from(dir),
        _ => home.join("Music").join("Orgue"),
    }
}

/// Importe les fichiers .mid / .midi du dossier (sans ses sous-dossiers), avec l'instrument donné.
/// Relancer l'import n'ajoute pas les pièces déjà présentes.
pub fn import_folder(
    library: &Library,
    folder: &Path,
    program: u8,
) -> Result<ImportReport, String> {
    let entries = fs::read_dir(folder)
        .map_err(|error| format!("dossier {} illisible : {error}", folder.display()))?;
    let mut files: Vec<PathBuf> = entries
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.is_file() && is_midi(path))
        .collect();
    files.sort();

    let mut report = ImportReport {
        folder: folder.display().to_string(),
        added: 0,
        already_there: 0,
        failed: Vec::new(),
    };
    for file in files {
        if library.find_by_source(&file)?.is_some() {
            report.already_there += 1;
            continue;
        }
        match library.add(&file, program) {
            Ok(_) => report.added += 1,
            Err(error) => report.failed.push((file_name(&file), error)),
        }
    }
    Ok(report)
}

fn is_midi(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| matches!(extension.to_ascii_lowercase().as_str(), "mid" | "midi"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::midi_file::tests::sample_midi;

    fn orgue() -> (tempfile::TempDir, Library, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::open(&dir.path().join("data")).unwrap();
        let folder = dir.path().join("Orgue");
        fs::create_dir_all(folder.join("brouillons")).unwrap();
        let midi = sample_midi(&[(60, 480)], 500_000);
        fs::write(folder.join("Maqâm Rast (gamme).mid"), &midi).unwrap();
        fs::write(folder.join("Toccata.MIDI"), &midi).unwrap();
        fs::write(folder.join("notes.txt"), b"pas un morceau").unwrap();
        fs::write(folder.join("abime.mid"), b"pas du MIDI").unwrap();
        fs::write(folder.join("brouillons/essai.mid"), &midi).unwrap();
        (dir, library, folder)
    }

    #[test]
    fn imports_the_midi_files_with_the_piano_sound() {
        let (_dir, library, folder) = orgue();
        let report = import_folder(&library, &folder, IMPORT_PROGRAM).unwrap();
        assert_eq!(report.added, 2);
        assert_eq!(report.already_there, 0);
        assert_eq!(report.failed.len(), 1);
        assert_eq!(report.failed[0].0, "abime.mid");

        let songs = library.list().unwrap();
        let titles: Vec<_> = songs.iter().map(|song| song.title.as_str()).collect();
        assert_eq!(titles, vec!["Maqâm Rast (gamme)", "Toccata"]);
        assert!(songs.iter().all(|song| song.program == 0));
    }

    #[test]
    fn importing_again_adds_nothing_and_keeps_the_settings() {
        let (_dir, library, folder) = orgue();
        import_folder(&library, &folder, IMPORT_PROGRAM).unwrap();
        let song = library.list().unwrap()[0].clone();
        library
            .update_settings(
                song.id,
                crate::library::SongSettings {
                    program: 0,
                    speed_percent: 80,
                    transpose: 1,
                },
            )
            .unwrap();

        let again = import_folder(&library, &folder, IMPORT_PROGRAM).unwrap();
        assert_eq!((again.added, again.already_there), (0, 2));
        assert_eq!(library.list().unwrap().len(), 2);
        assert_eq!(library.get(song.id).unwrap().program, 0);
    }

    #[test]
    fn a_refused_file_does_not_hide_the_added_ones() {
        let (_dir, library, folder) = orgue();
        let files = [folder.join("abime.mid"), folder.join("Toccata.MIDI")];
        let report = add_files(&library, &files, 0).unwrap();
        assert_eq!(report.songs, library.list().unwrap());
        assert_eq!(report.songs[0].title, "Toccata");
        assert_eq!(report.failed.len(), 1);
        assert_eq!(report.failed[0].0, "abime.mid");
        assert!(report.failed[0].1.contains("illisible"));
    }

    #[test]
    fn a_missing_folder_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let library = Library::open(dir.path()).unwrap();
        let error =
            import_folder(&library, &dir.path().join("absent"), IMPORT_PROGRAM).unwrap_err();
        assert!(error.contains("illisible"));
    }

    #[test]
    fn the_default_folder_is_music_orgue() {
        if std::env::var("NOTARA_IMPORT_DIR").is_err() {
            assert_eq!(
                default_folder(Path::new("/Users/x")),
                PathBuf::from("/Users/x/Music/Orgue")
            );
        }
    }
}
