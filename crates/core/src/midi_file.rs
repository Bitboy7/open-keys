use crate::song::{estimate_grade, sort_notes, Hand, Note, Song, Title};
use midly::{MetaMessage, MidiMessage, Smf, Timing, TrackEventKind};
use serde::Serialize;

pub const MAX_BYTES: usize = 5 * 1024 * 1024;
const MAX_NOTES: usize = 20_000;
/// Canal 10 (índice 9): percusión en General MIDI.
const DRUMS: u8 = 9;

#[derive(Debug, Serialize)]
pub struct TrackInfo {
    pub index: usize,
    pub name: String,
    pub notes: usize,
    pub low: u8,
    pub high: u8,
}

struct Raw {
    pitch: u8,
    on: u64,
    off: u64,
}

struct Parsed {
    ppq: f64,
    /// (tick, microsegundos por negra)
    tempos: Vec<(u64, u32)>,
    beats: u8,
    tracks: Vec<(String, Vec<Raw>)>,
}

fn parse(bytes: &[u8]) -> Result<Parsed, String> {
    if bytes.len() > MAX_BYTES {
        return Err("too_large".into());
    }
    let smf = Smf::parse(bytes).map_err(|_| "invalid")?;
    let Timing::Metrical(ppq) = smf.header.timing else {
        return Err("smpte".into());
    };
    let mut parsed = Parsed { ppq: f64::from(ppq.as_int().max(1)), tempos: vec![], beats: 4, tracks: vec![] };
    let mut total = 0;
    for track in &smf.tracks {
        let mut tick = 0u64;
        let mut name = String::new();
        let mut open: Vec<(u8, u8, u64)> = vec![];
        let mut notes = vec![];
        for event in track {
            tick += u64::from(event.delta.as_int());
            match event.kind {
                TrackEventKind::Meta(MetaMessage::TrackName(n)) => name = String::from_utf8_lossy(n).into_owned(),
                TrackEventKind::Meta(MetaMessage::Tempo(t)) => parsed.tempos.push((tick, t.as_int())),
                TrackEventKind::Meta(MetaMessage::TimeSignature(num, den, _, _)) if tick == 0 => {
                    // Pulsos por compás medidos en negras.
                    let quarters = f64::from(num) * 4.0 / f64::from(1u32 << den.min(6));
                    parsed.beats = (quarters.round() as u8).clamp(1, 12);
                }
                TrackEventKind::Midi { channel, message } => {
                    let ch = channel.as_int();
                    if ch == DRUMS {
                        continue;
                    }
                    let (key, on) = match message {
                        MidiMessage::NoteOn { key, vel } => (key.as_int(), vel.as_int() > 0),
                        MidiMessage::NoteOff { key, .. } => (key.as_int(), false),
                        _ => continue,
                    };
                    if let Some(i) = open.iter().position(|o| o.0 == ch && o.1 == key) {
                        let (_, _, start) = open.remove(i);
                        notes.push(Raw { pitch: key, on: start, off: tick.max(start + 1) });
                        total += 1;
                        if total > MAX_NOTES {
                            return Err("too_many_notes".into());
                        }
                    }
                    if on {
                        open.push((ch, key, tick));
                    }
                }
                _ => {}
            }
        }
        parsed.tracks.push((name, notes));
    }
    parsed.tempos.sort_by_key(|t| t.0);
    Ok(parsed)
}

pub fn inspect(bytes: &[u8]) -> Result<Vec<TrackInfo>, String> {
    let parsed = parse(bytes)?;
    let tracks: Vec<_> = parsed
        .tracks
        .iter()
        .enumerate()
        .filter(|(_, (_, n))| !n.is_empty())
        .map(|(index, (name, notes))| TrackInfo {
            index,
            name: name.clone(),
            notes: notes.len(),
            low: notes.iter().map(|n| n.pitch).min().unwrap_or(0),
            high: notes.iter().map(|n| n.pitch).max().unwrap_or(0),
        })
        .collect();
    if tracks.is_empty() {
        return Err("no_notes".into());
    }
    Ok(tracks)
}

/// Reparte las pistas por altura media: de Do central hacia arriba, mano derecha.
pub fn import_auto(bytes: &[u8], id: &str, title: &str) -> Result<Song, String> {
    let parsed = parse(bytes)?;
    let means: Vec<(usize, f64)> = parsed
        .tracks
        .iter()
        .enumerate()
        .filter(|(_, (_, n))| !n.is_empty())
        .map(|(i, (_, n))| (i, n.iter().map(|r| f64::from(r.pitch)).sum::<f64>() / n.len() as f64))
        .collect();
    let top = means.iter().max_by(|a, b| a.1.total_cmp(&b.1)).ok_or("no_notes")?.0;
    let (mut right, mut left): (Vec<usize>, Vec<usize>) =
        means.iter().map(|m| m.0).partition(|&i| i == top || means.iter().any(|m| m.0 == i && m.1 >= 60.0));
    // Con varias pistas todas agudas, la más grave es la mano izquierda.
    if left.is_empty() && right.len() > 1 {
        if let Some(low) = means.iter().min_by(|a, b| a.1.total_cmp(&b.1)) {
            right.retain(|&i| i != low.0);
            left.push(low.0);
        }
    }
    build(&parsed, &right, &left, id, title)
}

/// `right` y `left` son índices de pista; `left` es opcional. Si ambos son la
/// misma pista, las manos se separan en el Do central.
pub fn import(bytes: &[u8], right: usize, left: Option<usize>, id: &str, title: &str) -> Result<Song, String> {
    let parsed = parse(bytes)?;
    let split = left == Some(right);
    let left: Vec<usize> = left.filter(|_| !split).into_iter().collect();
    let mut song = build(&parsed, &[right], &left, id, title)?;
    if split {
        song.notes.iter_mut().filter(|n| n.pitch < 60).for_each(|n| n.hand = Hand::Left);
        song.grade = estimate_grade(&song.notes, song.bpm);
    }
    Ok(song)
}

fn build(parsed: &Parsed, right: &[usize], left: &[usize], id: &str, title: &str) -> Result<Song, String> {
    let first_tempo = parsed.tempos.first().filter(|t| t.0 == 0).map_or(500_000, |t| t.1.max(1));
    // Se conserva el tiempo real aunque cambie el tempo: todo se reexpresa en pulsos del tempo inicial.
    let micros = |tick: u64| {
        let (mut at, mut last, mut tempo) = (0.0, 0u64, 500_000u32);
        for &(t, us) in parsed.tempos.iter().take_while(|t| t.0 <= tick) {
            at += (t - last) as f64 / parsed.ppq * f64::from(tempo);
            last = t;
            tempo = us;
        }
        at + (tick - last) as f64 / parsed.ppq * f64::from(tempo)
    };
    let beat = |tick: u64| micros(tick) / f64::from(first_tempo);
    let mut notes = vec![];
    let hands = right.iter().map(|&i| (i, Hand::Right)).chain(left.iter().map(|&i| (i, Hand::Left)));
    for (index, hand) in hands {
        let (_, raw) = parsed.tracks.get(index).ok_or("bad_track")?;
        notes.extend(raw.iter().map(|n| Note { pitch: n.pitch, start: beat(n.on), dur: beat(n.off) - beat(n.on), hand }));
    }
    if notes.is_empty() {
        return Err("no_notes".into());
    }
    sort_notes(&mut notes);
    // Dos voces pueden repetir la misma nota a la vez: es una sola tecla.
    notes.dedup_by(|a, b| a.pitch == b.pitch && (a.start - b.start).abs() < 1e-6);
    // Quita los compases vacíos del principio.
    let bar = f64::from(parsed.beats);
    let skip = (notes[0].start / bar).floor() * bar;
    notes.iter_mut().for_each(|n| n.start -= skip);
    let bpm = (60_000_000.0 / f64::from(first_tempo)).clamp(20.0, 300.0);
    Ok(Song {
        id: id.into(),
        title: Title { es: title.into(), en: title.into() },
        composer: "MIDI".into(),
        grade: estimate_grade(&notes, bpm),
        bpm,
        beats: parsed.beats,
        notes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(track: &[u8]) -> Vec<u8> {
        let mut f = b"MThd\0\0\0\x06\0\0\0\x01\0\x60MTrk".to_vec(); // 96 ticks por negra
        f.extend((track.len() as u32).to_be_bytes());
        f.extend(track);
        f
    }

    #[test]
    fn imports_notes_with_timing() {
        // Do durante una negra y Mi después; tempo 120.
        let data = file(&[
            0, 0xFF, 0x51, 3, 0x07, 0xA1, 0x20, 0, 0x90, 60, 90, 96, 0x80, 60, 0, 0, 0x90, 64, 90, 96, 0x90, 64, 0, 0,
            0xFF, 0x2F, 0,
        ]);
        assert_eq!(inspect(&data).unwrap()[0].notes, 2);
        let song = import(&data, 0, None, "x", "X").unwrap();
        assert_eq!(song.bpm, 120.0);
        assert_eq!(song.notes.iter().map(|n| (n.pitch, n.start, n.dur)).collect::<Vec<_>>(), vec![(60, 0.0, 1.0), (64, 1.0, 1.0)]);
    }

    #[test]
    fn keeps_real_time_across_tempo_changes() {
        // Tras la primera negra el tempo baja a la mitad: la segunda nota dura el doble.
        let data = file(&[
            0, 0x90, 60, 90, 96, 0x80, 60, 0, 0, 0xFF, 0x51, 3, 0x0F, 0x42, 0x40, 0, 0x90, 62, 90, 96, 0x80, 62, 0, 0,
            0xFF, 0x2F, 0,
        ]);
        let song = import(&data, 0, None, "x", "X").unwrap();
        assert_eq!(song.notes[1].start, 1.0);
        assert_eq!(song.notes[1].dur, 2.0);
    }

    #[test]
    fn splits_hands_by_register_and_merges_duplicates() {
        let track = |events: &[u8]| {
            let mut t = b"MTrk".to_vec();
            t.extend((events.len() as u32).to_be_bytes());
            t.extend(events);
            t
        };
        let note = |p: u8| [0, 0x90, p, 90, 96, 0x80, p, 0, 0, 0xFF, 0x2F, 0];
        let mut data = b"MThd\0\0\0\x06\0\x01\0\x03\0\x60".to_vec();
        for p in [48, 72, 72] {
            data.extend(track(&note(p)));
        }
        let song = import_auto(&data, "x", "X").unwrap();
        assert_eq!(song.notes.iter().map(|n| (n.pitch, n.hand)).collect::<Vec<_>>(), vec![(48, Hand::Left), (72, Hand::Right)]);
    }

    #[test]
    fn one_track_can_be_split_into_two_hands() {
        let data = file(&[0, 0x90, 48, 90, 0, 0x90, 72, 90, 96, 0x80, 48, 0, 0, 0x80, 72, 0, 0, 0xFF, 0x2F, 0]);
        let song = import(&data, 0, Some(0), "x", "X").unwrap();
        assert_eq!(song.notes.iter().map(|n| (n.pitch, n.hand)).collect::<Vec<_>>(), vec![(48, Hand::Left), (72, Hand::Right)]);
    }

    #[test]
    fn rejects_garbage_drums_only_and_bad_track() {
        assert_eq!(inspect(b"no es midi").unwrap_err(), "invalid");
        let drums = file(&[0, 0x99, 36, 90, 96, 0x89, 36, 0, 0, 0xFF, 0x2F, 0]);
        assert_eq!(inspect(&drums).unwrap_err(), "no_notes");
        assert_eq!(import(&drums, 7, None, "x", "X").unwrap_err(), "bad_track");
    }
}
