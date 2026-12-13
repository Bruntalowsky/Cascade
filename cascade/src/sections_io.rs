//! Persistance des sections d'une chanson : sidecar JSON
//! `<stem>.cascade.json` à côté du fichier MIDI (l'original n'est jamais modifié).

use std::fs;
use std::path::{Path, PathBuf};

use crate::song::SectionFile;

/// Chemin du sidecar des sections pour un fichier MIDI donné
/// (`"C:\\chans\\A.mid"` → `"C:\\chans\\A.cascade.json"`).
/// `None` si le chemin n'a pas d'extension exploitable.
pub fn sections_path(midi_path: impl AsRef<Path>) -> Option<PathBuf> {
    let p = midi_path.as_ref();
    let stem = p.file_stem()?.to_string_lossy();
    let dir = p.parent()?;
    Some(dir.join(format!("{stem}.cascade.json")))
}

/// Charge les sections du sidecar. Introuvable ou illisible → liste vide (log, pas d'erreur).
pub fn load_sections(midi_path: impl AsRef<Path>) -> Vec<crate::song::Section> {
    let Some(path) = sections_path(&midi_path) else {
        return Vec::new();
    };
    match fs::read_to_string(&path) {
        Ok(text) => match serde_json::from_str::<SectionFile>(&text) {
            Ok(file) => file.sections,
            Err(e) => {
                log::warn!("[sections] sidecar illisible {path:?} : {e}");
                Vec::new()
            }
        },
        Err(_) => Vec::new(),
    }
}

/// Sauvegarde les sections dans le sidecar. Erreur → log, pas de panique.
pub fn save_sections(midi_path: impl AsRef<Path>, sections: &[crate::song::Section]) {
    let Some(path) = sections_path(&midi_path) else {
        return;
    };
    let file = SectionFile {
        sections: sections.to_vec(),
    };
    match serde_json::to_string_pretty(&file) {
        Ok(json) => {
            // Écriture atomique : tmp puis rename (pas de sidecar tronqué si crash).
            let tmp = path.with_file_name(format!(
                "{}.tmp",
                path.file_name().unwrap().to_string_lossy()
            ));
            match fs::write(&tmp, json) {
                Ok(()) if fs::rename(&tmp, &path).is_ok() => {
                    log::info!("[sections] sauvegarde OK : {path:?} ({} sections)", sections.len());
                }
                Err(e) => log::error!("[sections] échec de sauvegarde {path:?} : {e}"),
                _ => log::error!("[sections] rename impossible pour {path:?}"),
            }
        }
        Err(e) => log::error!("[sections] sérialisation impossible : {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn sections_path_stem() {
        let p = sections_path("C:\\chans\\Adele.mid").unwrap();
        assert_eq!(p, PathBuf::from("C:\\chans\\Adele.cascade.json"));
    }

    #[test]
    fn save_load_roundtrip_and_missing() {
        // Dossier temporaire unique (pas de dépendance tempfile hors-ligne).
        let dir = std::env::temp_dir().join(format!("cascade_test_{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let midi = dir.join("song.mid");
        fs::write(&midi, b"").unwrap();
        let sidecar = dir.join("song.cascade.json");

        // Aucun fichier → vide (pas d'erreur).
        assert!(load_sections(&midi).is_empty());

        let sections = vec![
            crate::song::Section {
                start: Duration::from_millis(1234),
                end: Duration::from_millis(5678),
            },
            crate::song::Section {
                start: Duration::from_secs(10),
                end: Duration::from_secs(20),
            },
        ];
        save_sections(&midi, &sections);
        assert!(sidecar.exists());

        let back = load_sections(&midi);
        assert_eq!(back, sections);

        // Fichier corrompu → vide (pas de panique).
        fs::write(&sidecar, b"{{{{ pas du json").unwrap();
        assert!(load_sections(&midi).is_empty());

        fs::remove_dir_all(&dir).ok();
    }
}
