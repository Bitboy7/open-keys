//! Biblioteca importada y progreso en archivos JSON locales.
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::{fs, io, path::Path};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Take {
    pub song: String,
    pub score: u32,
    pub stars: u8,
    pub mode: crate::practice::Mode,
    pub speed: f64,
    pub at: u64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Progress {
    pub takes: Vec<Take>,
    pub lessons: Vec<String>,
}

const KEEP: usize = 500;

impl Progress {
    pub fn add(&mut self, take: Take) {
        self.takes.push(take);
        // Se recorta el historial sin perder el mejor intento de cada canción.
        while self.takes.len() > KEEP {
            let Some(i) = self.takes.iter().position(|t| {
                self.takes.iter().any(|o| o.song == t.song && !std::ptr::eq(o, t) && o.score >= t.score)
            }) else {
                break;
            };
            self.takes.remove(i);
        }
    }

    pub fn best(&self, song: &str) -> Option<&Take> {
        self.takes.iter().filter(|t| t.song == song).max_by_key(|t| (t.score, t.at))
    }

    pub fn complete_lesson(&mut self, id: &str) {
        if !self.lessons.iter().any(|l| l == id) {
            self.lessons.push(id.into());
        }
    }
}

/// Un archivo dañado se aparta (.bak) en lugar de perderse.
pub fn load<T: DeserializeOwned + Default>(path: &Path) -> T {
    let Ok(text) = fs::read_to_string(path) else { return T::default() };
    serde_json::from_str(&text).unwrap_or_else(|_| {
        let _ = fs::rename(path, path.with_extension("bak"));
        T::default()
    })
}

pub fn save<T: Serialize>(path: &Path, value: &T) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir)?;
    }
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, serde_json::to_vec(value)?)?;
    fs::rename(tmp, path)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::practice::Mode;

    #[test]
    fn round_trip_best_and_corrupt_file() {
        let dir = std::env::temp_dir().join(format!("openkeys-{}", std::process::id()));
        let path = dir.join("progress.json");
        let mut p = Progress::default();
        for score in [70, 90, 80] {
            p.add(Take { song: "a".into(), score, stars: 1, mode: Mode::Tempo, speed: 1.0, at: 0 });
        }
        p.complete_lesson("x");
        p.complete_lesson("x");
        save(&path, &p).unwrap();
        let back: Progress = load(&path);
        assert_eq!(back.best("a").unwrap().score, 90);
        assert_eq!(back.lessons, vec!["x"]);
        fs::write(&path, "{roto").unwrap();
        assert!(load::<Progress>(&path).takes.is_empty());
        assert!(path.with_extension("bak").exists());
        let _ = fs::remove_dir_all(dir);
    }
}
