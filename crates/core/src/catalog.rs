//! Piezas descargables de Mutopia Project. La lista es fija: la app no descarga direcciones arbitrarias.
use crate::{midi_file::import_auto, song::{Song, Title}};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub title: Title,
    pub composer: String,
    /// Grado orientativo de la mano derecha, asignado a mano.
    pub grade: u8,
    pub license: String,
    pub url: String,
    pub page: String,
}

pub fn catalog() -> Vec<Entry> {
    serde_json::from_str(include_str!("../data/catalog.json")).expect("catalog.json válido")
}

pub fn to_song(entry: &Entry, midi: &[u8]) -> Result<Song, String> {
    let mut song = import_auto(midi, &entry.id, &entry.title.es)?;
    song.title = entry.title.clone();
    song.composer = entry.composer.clone();
    song.grade = entry.grade;
    Ok(song)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entries_are_unique_licensed_and_from_mutopia() {
        let list = catalog();
        assert!(list.len() >= 15);
        let ids: std::collections::HashSet<_> = list.iter().map(|e| &e.id).collect();
        assert_eq!(ids.len(), list.len());
        for e in &list {
            assert!(e.url.starts_with("https://www.mutopiaproject.org/ftp/") && e.url.ends_with(".mid"), "{}", e.id);
            assert!(e.license == "Public Domain" || e.license.starts_with("CC BY"), "{}", e.id);
            assert!((1..=5).contains(&e.grade));
        }
    }
}
