use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Hand {
    Right,
    Left,
}

/// Una nota; `start` y `dur` van en pulsos.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub pitch: u8,
    pub start: f64,
    pub dur: f64,
    pub hand: Hand,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Title {
    pub es: String,
    pub en: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Song {
    pub id: String,
    pub title: Title,
    pub composer: String,
    pub grade: u8,
    pub bpm: f64,
    /// Pulsos por compás.
    pub beats: u8,
    pub notes: Vec<Note>,
}

#[derive(Deserialize)]
struct Source {
    id: String,
    title: Title,
    composer: String,
    grade: u8,
    bpm: f64,
    beats: u8,
    right: String,
    left: String,
}

/// "C4" = 60, admite "#" y "b".
pub fn parse_pitch(name: &str) -> Option<u8> {
    let mut chars = name.chars();
    let base: i32 = match chars.next()? {
        'C' => 0,
        'D' => 2,
        'E' => 4,
        'F' => 5,
        'G' => 7,
        'A' => 9,
        'B' => 11,
        _ => return None,
    };
    let rest = chars.as_str();
    let (accidental, octave) = match rest.chars().next()? {
        '#' => (1, &rest[1..]),
        'b' => (-1, &rest[1..]),
        _ => (0, rest),
    };
    let octave: i32 = octave.parse().ok()?;
    u8::try_from((octave + 1) * 12 + base + accidental)
        .ok()
        .filter(|p| *p <= 127)
}

/// Formato: "C4 E4:0.5 C3+G3:4 r:2" (duración en pulsos, 1 por defecto).
fn parse_line(line: &str, hand: Hand) -> Result<Vec<Note>, String> {
    let mut at = 0.0;
    let mut notes = Vec::new();
    for token in line.split_whitespace() {
        let (names, dur) = match token.split_once(':') {
            Some((n, d)) => (n, d.parse::<f64>().map_err(|_| format!("duración: {token}"))?),
            None => (token, 1.0),
        };
        if names != "r" {
            for name in names.split('+') {
                let pitch = parse_pitch(name).ok_or_else(|| format!("nota: {token}"))?;
                notes.push(Note { pitch, start: at, dur, hand });
            }
        }
        at += dur;
    }
    Ok(notes)
}

pub fn sort_notes(notes: &mut [Note]) {
    notes.sort_by(|a, b| a.start.total_cmp(&b.start).then(a.pitch.cmp(&b.pitch)));
}

pub fn builtin() -> Vec<Song> {
    let sources: Vec<Source> =
        serde_json::from_str(include_str!("../data/songs.json")).expect("songs.json válido");
    sources
        .into_iter()
        .map(|s| {
            let mut notes = parse_line(&s.right, Hand::Right).expect("mano derecha válida");
            notes.extend(parse_line(&s.left, Hand::Left).expect("mano izquierda válida"));
            sort_notes(&mut notes);
            Song { id: s.id, title: s.title, composer: s.composer, grade: s.grade, bpm: s.bpm, beats: s.beats, notes }
        })
        .collect()
}

/// Desplazamiento en octavas (semitonos) que mete más notas en el teclado.
pub fn best_shift(notes: &[Note], low: u8, high: u8) -> i32 {
    let inside = |shift: i32| {
        notes
            .iter()
            .filter(|n| (low as i32..=high as i32).contains(&(n.pitch as i32 + shift)))
            .count()
    };
    // En empate gana el desplazamiento más pequeño.
    [0, -12, 12, -24, 24, -36, 36, -48, 48]
        .into_iter()
        .fold((0, inside(0)), |best, s| {
            let count = inside(s);
            if count > best.1 { (s, count) } else { best }
        })
        .0
}

/// Grado 1–5 estimado por densidad, extensión, variedad, acordes y manos.
pub fn estimate_grade(notes: &[Note], bpm: f64) -> u8 {
    let Some(first) = notes.first() else { return 1 };
    let end = notes.iter().map(|n| n.start + n.dur).fold(0.0, f64::max);
    let seconds = ((end - first.start) * 60.0 / bpm).max(1.0);
    let per_second = notes.len() as f64 / seconds;
    let low = notes.iter().map(|n| n.pitch).min().unwrap_or(0);
    let high = notes.iter().map(|n| n.pitch).max().unwrap_or(0);
    let mut classes = [false; 12];
    notes.iter().for_each(|n| classes[(n.pitch % 12) as usize] = true);
    let both = notes.iter().any(|n| n.hand == Hand::Left) && notes.iter().any(|n| n.hand == Hand::Right);
    let chords = notes.windows(2).filter(|w| (w[0].start - w[1].start).abs() < 1e-6).count();

    let mut score = 0;
    score += [1.5, 2.5, 4.0].iter().filter(|t| per_second > **t).count();
    score += usize::from(high - low > 12) + usize::from(high - low > 24);
    score += usize::from(classes.iter().filter(|c| **c).count() > 7);
    score += usize::from(both) + usize::from(chords * 4 > notes.len());
    (1 + score / 2 + score % 2).min(5) as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pitch_names() {
        assert_eq!(parse_pitch("C4"), Some(60));
        assert_eq!(parse_pitch("F#5"), Some(78));
        assert_eq!(parse_pitch("Bb3"), Some(58));
        assert_eq!(parse_pitch("H4"), None);
    }

    #[test]
    fn builtin_songs_are_valid_and_fit_25_keys() {
        let songs = builtin();
        assert!(songs.len() >= 10);
        for s in &songs {
            assert!((1..=5).contains(&s.grade), "{}", s.id);
            assert!(!s.notes.is_empty(), "{}", s.id);
            let shift = best_shift(&s.notes, 48, 72);
            for n in &s.notes {
                let p = n.pitch as i32 + shift;
                assert!((48..=72).contains(&p), "{}: nota {p} fuera del teclado", s.id);
            }
        }
    }

    #[test]
    fn hands_of_the_two_hand_song_last_the_same() {
        let song = builtin().into_iter().find(|s| s.id == "ode-hands").unwrap();
        let end = |h| song.notes.iter().filter(|n| n.hand == h).map(|n| n.start + n.dur).fold(0.0, f64::max);
        assert_eq!(end(Hand::Right), end(Hand::Left));
    }

    #[test]
    fn grade_grows_with_difficulty() {
        let note = |pitch, start, hand| Note { pitch, start, dur: 0.25, hand };
        let easy: Vec<_> = (0..8).map(|i| note(60 + (i % 3) as u8, i as f64, Hand::Right)).collect();
        let hard: Vec<_> = (0..200)
            .map(|i| note(36 + (i * 7 % 48) as u8, i as f64 * 0.2, if i % 2 == 0 { Hand::Left } else { Hand::Right }))
            .collect();
        assert_eq!(estimate_grade(&easy, 60.0), 1);
        assert!(estimate_grade(&hard, 120.0) >= 4);
    }
}
