use crate::song::{estimate_grade, sort_notes, Hand, Note, Song, Title};
use midly::{MetaMessage, MidiMessage, Smf, Timing, TrackEventKind};
use serde::{Deserialize, Serialize};

pub const MAX_BYTES: usize = 5 * 1024 * 1024;
const MAX_NOTES: usize = 20_000;
/// Canal 10 (índice 9): percusión en General MIDI.
const DRUMS: u8 = 9;

/// Mano elegida para una parte; `Split` reparte sus notas entre las dos.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Assign {
    Right,
    Left,
    Split,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Choice {
    pub index: usize,
    pub hand: Assign,
}

/// Una parte es un canal dentro de una pista: muchos archivos meten todos los
/// instrumentos en una sola pista y solo los separan por canal.
#[derive(Debug, Serialize)]
pub struct TrackInfo {
    pub index: usize,
    pub name: String,
    pub channel: u8,
    /// Instrumento General MIDI, si el archivo lo indica.
    pub program: Option<u8>,
    pub notes: usize,
    pub low: u8,
    pub high: u8,
    pub suggested: Assign,
}

struct Raw {
    pitch: u8,
    on: u64,
    off: u64,
}

struct Part {
    name: String,
    channel: u8,
    program: Option<u8>,
    notes: Vec<Raw>,
}

struct Parsed {
    ppq: f64,
    /// (tick, microsegundos por negra)
    tempos: Vec<(u64, u32)>,
    beats: u8,
    parts: Vec<Part>,
}

fn parse(bytes: &[u8]) -> Result<Parsed, String> {
    if bytes.len() > MAX_BYTES {
        return Err("too_large".into());
    }
    let smf = Smf::parse(bytes).map_err(|_| "invalid")?;
    let Timing::Metrical(ppq) = smf.header.timing else {
        return Err("smpte".into());
    };
    let mut parsed = Parsed { ppq: f64::from(ppq.as_int().max(1)), tempos: vec![], beats: 4, parts: vec![] };
    let mut total = 0;
    for track in &smf.tracks {
        let mut tick = 0u64;
        let mut name = String::new();
        let mut open: Vec<(u8, u8, u64)> = vec![];
        let mut notes: [Vec<Raw>; 16] = Default::default();
        let mut programs = [None; 16];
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
                        MidiMessage::ProgramChange { program } => {
                            programs[usize::from(ch)].get_or_insert(program.as_int());
                            continue;
                        }
                        MidiMessage::NoteOn { key, vel } => (key.as_int(), vel.as_int() > 0),
                        MidiMessage::NoteOff { key, .. } => (key.as_int(), false),
                        _ => continue,
                    };
                    if let Some(i) = open.iter().position(|o| o.0 == ch && o.1 == key) {
                        let (_, _, start) = open.remove(i);
                        notes[usize::from(ch)].push(Raw { pitch: key, on: start, off: tick.max(start + 1) });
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
        for (channel, notes) in (0u8..).zip(notes) {
            if !notes.is_empty() {
                parsed.parts.push(Part { name: name.clone(), channel, program: programs[usize::from(channel)], notes });
            }
        }
    }
    parsed.tempos.sort_by_key(|t| t.0);
    Ok(parsed)
}

fn mean(part: &Part) -> f64 {
    part.notes.iter().map(|n| f64::from(n.pitch)).sum::<f64>() / part.notes.len() as f64
}

/// Lo que dice el nombre de la pista, si dice algo.
fn named_hand(name: &str) -> Option<Assign> {
    let name = name.to_lowercase();
    let words: Vec<&str> = name.split(|c: char| !c.is_alphanumeric()).collect();
    let has = |list: &[&str]| words.iter().any(|w| list.contains(w));
    if has(&["left", "lh", "izquierda", "izq", "bass", "bajo"]) {
        Some(Assign::Left)
    } else if has(&["right", "rh", "derecha", "der", "melody", "melodia"]) {
        Some(Assign::Right)
    } else {
        None
    }
}

/// Propuesta de reparto: primero el nombre de la pista y luego su altura media.
fn suggest(parts: &[Part]) -> Vec<Assign> {
    if let [only] = parts {
        let low = only.notes.iter().map(|n| n.pitch).min().unwrap_or(0);
        let high = only.notes.iter().map(|n| n.pitch).max().unwrap_or(0);
        let wide = low < 55 && high >= 64;
        return vec![named_hand(&only.name).unwrap_or(if wide {
            Assign::Split
        } else if mean(only) < 55.0 {
            Assign::Left
        } else {
            Assign::Right
        })];
    }
    let named: Vec<_> = parts.iter().map(|p| named_hand(&p.name)).collect();
    let mut hands: Vec<_> = parts
        .iter()
        .zip(&named)
        .map(|(p, n)| n.unwrap_or(if mean(p) >= 57.0 { Assign::Right } else { Assign::Left }))
        .collect();
    // Si todo cayó en una mano, la parte del extremo (sin nombre) pasa a la otra.
    for (missing, pick_low) in [(Assign::Left, true), (Assign::Right, false)] {
        if !hands.contains(&missing) {
            let free = (0..parts.len()).filter(|&i| named[i].is_none());
            let order = |a: &usize, b: &usize| mean(&parts[*a]).total_cmp(&mean(&parts[*b]));
            if let Some(i) = if pick_low { free.min_by(order) } else { free.max_by(order) } {
                hands[i] = missing;
            }
        }
    }
    hands
}

pub fn inspect(bytes: &[u8]) -> Result<Vec<TrackInfo>, String> {
    let parsed = parse(bytes)?;
    if parsed.parts.is_empty() {
        return Err("no_notes".into());
    }
    let suggested = suggest(&parsed.parts);
    Ok(parsed
        .parts
        .iter()
        .zip(suggested)
        .enumerate()
        .map(|(index, (p, suggested))| TrackInfo {
            index,
            name: p.name.clone(),
            channel: p.channel + 1,
            program: p.program,
            notes: p.notes.len(),
            low: p.notes.iter().map(|n| n.pitch).min().unwrap_or(0),
            high: p.notes.iter().map(|n| n.pitch).max().unwrap_or(0),
            suggested,
        })
        .collect())
}

/// Importa todas las partes con el reparto propuesto.
pub fn import_auto(bytes: &[u8], id: &str, title: &str) -> Result<Song, String> {
    let parsed = parse(bytes)?;
    let choices: Vec<_> =
        suggest(&parsed.parts).into_iter().enumerate().map(|(index, hand)| Choice { index, hand }).collect();
    build(&parsed, &choices, id, title)
}

/// Importa las partes elegidas, cada una a la mano indicada.
pub fn import(bytes: &[u8], choices: &[Choice], id: &str, title: &str) -> Result<Song, String> {
    build(&parse(bytes)?, choices, id, title)
}

/// Reparte una parte entre dos manos siguiendo su movimiento, no un corte fijo:
/// un acorde muy abierto se parte por su mayor hueco; el resto va entero a la
/// mano que venía tocando más cerca.
fn split_hands(notes: &mut [Note]) {
    let (mut left, mut right) = (48.0f64, 72.0f64);
    let mut from = 0;
    // `notes` llega ordenado por inicio y altura.
    while from < notes.len() {
        let start = notes[from].start;
        let to = from + notes[from..].iter().take_while(|n| n.start - start < 0.05).count();
        let chord = &mut notes[from..to];
        let (low, high) = (chord[0].pitch, chord[chord.len() - 1].pitch);
        let cut = if high - low > 12 {
            // Índice de la primera nota de la mano derecha: tras el mayor hueco.
            (1..chord.len()).max_by_key(|&i| chord[i].pitch - chord[i - 1].pitch).unwrap_or(0)
        } else {
            let centre = chord.iter().map(|n| f64::from(n.pitch)).sum::<f64>() / chord.len() as f64;
            let to_left = high < 72 && low < 72 && (centre - left).abs() < (centre - right).abs();
            if to_left || high < 52 { chord.len() } else { 0 }
        };
        for (i, n) in chord.iter_mut().enumerate() {
            n.hand = if i < cut { Hand::Left } else { Hand::Right };
        }
        for (hand, centre) in [(Hand::Left, &mut left), (Hand::Right, &mut right)] {
            let own: Vec<_> = chord.iter().filter(|n| n.hand == hand).collect();
            if !own.is_empty() {
                let now = own.iter().map(|n| f64::from(n.pitch)).sum::<f64>() / own.len() as f64;
                *centre = (*centre + now) / 2.0;
            }
        }
        from = to;
    }
}

fn build(parsed: &Parsed, choices: &[Choice], id: &str, title: &str) -> Result<Song, String> {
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
    for choice in choices {
        let part = parsed.parts.get(choice.index).ok_or("bad_track")?;
        let hand = if choice.hand == Assign::Left { Hand::Left } else { Hand::Right };
        let mut own: Vec<_> =
            part.notes.iter().map(|n| Note { pitch: n.pitch, start: beat(n.on), dur: beat(n.off) - beat(n.on), hand }).collect();
        if choice.hand == Assign::Split {
            sort_notes(&mut own);
            split_hands(&mut own);
        }
        notes.extend(own);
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

    fn pick(list: &[(usize, Assign)]) -> Vec<Choice> {
        list.iter().map(|&(index, hand)| Choice { index, hand }).collect()
    }

    fn hands(song: &Song) -> Vec<(u8, Hand)> {
        song.notes.iter().map(|n| (n.pitch, n.hand)).collect()
    }

    #[test]
    fn imports_notes_with_timing() {
        // Do durante una negra y Mi después; tempo 120.
        let data = file(&[
            0, 0xFF, 0x51, 3, 0x07, 0xA1, 0x20, 0, 0x90, 60, 90, 96, 0x80, 60, 0, 0, 0x90, 64, 90, 96, 0x90, 64, 0, 0,
            0xFF, 0x2F, 0,
        ]);
        assert_eq!(inspect(&data).unwrap()[0].notes, 2);
        let song = import(&data, &pick(&[(0, Assign::Right)]), "x", "X").unwrap();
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
        let song = import(&data, &pick(&[(0, Assign::Right)]), "x", "X").unwrap();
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
    fn channels_of_one_track_are_separate_parts_and_all_can_be_imported() {
        // Tres canales en una pista: agudo, medio y grave.
        let data = file(&[
            0, 0x90, 76, 90, 0, 0x91, 64, 90, 0, 0x92, 40, 90, 96, 0x80, 76, 0, 0, 0x81, 64, 0, 0, 0x82, 40, 0, 0,
            0xFF, 0x2F, 0,
        ]);
        let parts = inspect(&data).unwrap();
        assert_eq!(parts.iter().map(|p| (p.channel, p.suggested)).collect::<Vec<_>>(), vec![
            (1, Assign::Right),
            (2, Assign::Right),
            (3, Assign::Left),
        ]);
        let all = import_auto(&data, "x", "X").unwrap();
        assert_eq!(hands(&all), vec![(40, Hand::Left), (64, Hand::Right), (76, Hand::Right)]);
        let some = import(&data, &pick(&[(1, Assign::Left)]), "x", "X").unwrap();
        assert_eq!(hands(&some), vec![(64, Hand::Left)]);
    }

    #[test]
    fn split_follows_each_hand_across_middle_c() {
        let note = |pitch, start| Note { pitch, start, dur: 1.0, hand: Hand::Right };
        // La melodía baja hasta La3 sobre un acompañamiento grave: sigue siendo de la derecha.
        let mut notes = vec![note(43, 0.0), note(67, 0.0), note(62, 1.0), note(57, 2.0), note(36, 3.0), note(60, 3.0)];
        split_hands(&mut notes);
        assert_eq!(notes.iter().map(|n| n.hand == Hand::Left).collect::<Vec<_>>(), vec![
            true, false, false, false, true, false
        ]);
    }

    #[test]
    fn track_names_win_over_register() {
        assert_eq!(named_hand("Piano LH"), Some(Assign::Left));
        assert_eq!(named_hand("Mano derecha"), Some(Assign::Right));
        assert_eq!(named_hand("Alberto"), None);
    }

    #[test]
    fn rejects_garbage_drums_only_and_bad_track() {
        assert_eq!(inspect(b"no es midi").unwrap_err(), "invalid");
        let drums = file(&[0, 0x99, 36, 90, 96, 0x89, 36, 0, 0, 0xFF, 0x2F, 0]);
        assert_eq!(inspect(&drums).unwrap_err(), "no_notes");
        assert_eq!(import(&drums, &pick(&[(7, Assign::Right)]), "x", "X").unwrap_err(), "bad_track");
    }
}
