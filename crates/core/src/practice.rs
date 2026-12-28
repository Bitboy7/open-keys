use crate::song::{best_shift, Hand, Song};
use serde::{Deserialize, Serialize};

pub const HIT_MS: f64 = 80.0;
pub const LATE_MS: f64 = 220.0;
/// En modo Esperar, notas tan juntas forman un solo acorde.
const GROUP_MS: f64 = 30.0;

#[derive(Debug, Clone, Copy, PartialEq, Deserialize, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    Wait,
    Tempo,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum State {
    Pending,
    Hit,
    Early,
    Late,
    Missed,
    /// La toca la app (fuera del teclado).
    Auto,
}

/// Mano que toca el alumno; la otra la toca la app.
#[derive(Debug, Clone, Copy, PartialEq, Default, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Hands {
    #[default]
    Both,
    Right,
    Left,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Options {
    pub mode: Mode,
    /// 0.5 a 1.0
    pub speed: f64,
    pub low: u8,
    pub high: u8,
    /// Compases [primero, último], desde 1.
    pub bars: Option<(u32, u32)>,
    #[serde(default)]
    pub hands: Hands,
    /// La app toca toda la pieza para escucharla; no se evalúa.
    #[serde(default)]
    pub listen: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct PlayNote {
    pub pitch: u8,
    pub start_ms: f64,
    pub dur_ms: f64,
    pub hand: Hand,
    pub bar: u32,
    pub state: State,
    pub offset_ms: f64,
    /// Teclas equivocadas mientras se esperaba esta nota.
    pub wrong: u32,
}

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Tip {
    /// Un compás concentra los errores.
    Bar { bar: u32, errors: u32 },
    /// Desfase sistemático; negativo es adelantado.
    Timing { offset_ms: i32, bar: u32 },
    /// Nota que más cuesta; `played` es la que sonó en su lugar.
    Note { pitch: u8, played: Option<u8>, errors: u32, bar: u32 },
    Extra { count: u32 },
    /// Intento limpio: siguiente reto.
    SpeedUp { speed: u32 },
    TryTempo,
    NextGrade,
}

#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub score: u32,
    pub stars: u8,
    pub hit: u32,
    pub early: u32,
    pub late: u32,
    pub missed: u32,
    pub extra: u32,
    pub tips: Vec<Tip>,
}

pub struct Session {
    pub notes: Vec<PlayNote>,
    pub mode: Mode,
    speed: f64,
    pub pos_ms: f64,
    pub end_ms: f64,
    pub beat_ms: f64,
    pub beats: u8,
    pub start_ms: f64,
    /// (nota esperada más cercana, nota tocada)
    wrong: Vec<(Option<usize>, u8)>,
    pub shift: i32,
    /// Notas movidas de octava por separado para caber en el teclado.
    pub folded: u32,
    /// Desde dónde se evalúa; cambia al saltar en la línea de tiempo.
    pub from_ms: f64,
    listen: bool,
    /// Notas que toca la app desde el principio (las saltadas no cuentan aquí).
    app: Vec<bool>,
}

/// Al juntar octavas dos notas pueden caer en la misma tecla: las simultáneas
/// se funden y la anterior se acorta para soltar la tecla antes de repetirla.
fn untangle(notes: &mut Vec<PlayNote>) {
    notes.sort_by(|a, b| a.start_ms.total_cmp(&b.start_ms).then(a.pitch.cmp(&b.pitch)));
    let mut last = std::collections::HashMap::<(u8, bool), usize>::new();
    let mut kept: Vec<PlayNote> = Vec::with_capacity(notes.len());
    for n in notes.drain(..) {
        let key = (n.pitch, n.state == State::Auto);
        if let Some(&i) = last.get(&key) {
            let previous = &mut kept[i];
            if n.start_ms - previous.start_ms < 1.0 {
                previous.dur_ms = previous.dur_ms.max(n.dur_ms);
                continue;
            }
            previous.dur_ms = previous.dur_ms.min(n.start_ms - previous.start_ms);
        }
        last.insert(key, kept.len());
        kept.push(n);
    }
    *notes = kept;
}

impl Session {
    pub fn new(song: &Song, o: &Options) -> Self {
        let speed = o.speed.clamp(0.25, 1.5);
        let beat_ms = 60_000.0 / (song.bpm * speed);
        let plays = |h: Hand| match o.hands {
            Hands::Both => true,
            Hands::Right => h == Hand::Right,
            Hands::Left => h == Hand::Left,
        };
        // La transposición se ajusta a lo que toca el alumno. Si no cabe entera,
        // cada mano se mueve por su cuenta para conservar su melodía.
        let own: Vec<_> = song.notes.iter().filter(|n| plays(n.hand)).cloned().collect();
        let range = i32::from(o.low)..=i32::from(o.high);
        let whole = best_shift(&own, o.low, o.high);
        let fits = own.iter().all(|n| range.contains(&(i32::from(n.pitch) + whole)));
        let shift_of = |hand: Hand| {
            let notes: Vec<_> = own.iter().filter(|n| n.hand == hand).cloned().collect();
            if fits || notes.is_empty() { whole } else { best_shift(&notes, o.low, o.high) }
        };
        let (right, left) = (shift_of(Hand::Right), shift_of(Hand::Left));
        let shift = if o.hands == Hands::Left { left } else { right };
        let mut folded = 0;
        let bar_beats = f64::from(song.beats.max(1));
        let mut notes: Vec<PlayNote> = song
            .notes
            .iter()
            .filter_map(|n| {
                let bar = (n.start / bar_beats + 1e-6).floor() as u32 + 1;
                if o.bars.is_some_and(|(a, b)| bar < a || bar > b) {
                    return None;
                }
                let mut pitch = i32::from(n.pitch) + if n.hand == Hand::Left { left } else { right };
                // Lo que aún queda fuera se lleva a la octava más cercana del teclado.
                if plays(n.hand) && !range.contains(&pitch) {
                    folded += 1;
                    while pitch < i32::from(o.low) {
                        pitch += 12;
                    }
                    while pitch > i32::from(o.high) {
                        pitch -= 12;
                    }
                }
                Some(PlayNote {
                    pitch: pitch.clamp(0, 127) as u8,
                    start_ms: n.start * beat_ms,
                    dur_ms: n.dur * beat_ms,
                    hand: n.hand,
                    bar,
                    state: if plays(n.hand) { State::Pending } else { State::Auto },
                    offset_ms: 0.0,
                    wrong: 0,
                })
            })
            .collect();
        untangle(&mut notes);
        if o.listen {
            notes.iter_mut().for_each(|n| n.state = State::Auto);
        }
        let app: Vec<bool> = notes.iter().map(|n| n.state == State::Auto).collect();
        let start_ms = o.bars.map_or(0.0, |(a, _)| f64::from(a.saturating_sub(1)) * bar_beats * beat_ms);
        let end_ms = notes.iter().map(|n| n.start_ms + n.dur_ms).fold(start_ms, f64::max);
        Session {
            notes,
            mode: o.mode,
            speed,
            // Un compás de cuenta atrás; al escuchar, solo un respiro.
            pos_ms: start_ms - if o.listen { 300.0 } else { bar_beats * beat_ms },
            end_ms,
            beat_ms,
            beats: song.beats.max(1),
            start_ms,
            wrong: vec![],
            shift,
            folded,
            from_ms: start_ms,
            listen: o.listen,
            app,
        }
    }

    /// Índices de las notas que debe tocar la app.
    pub fn app_notes(&self) -> impl Iterator<Item = usize> + '_ {
        (0..self.notes.len()).filter(|&i| self.app[i])
    }

    /// Salta a `ms`: lo posterior vuelve a estar pendiente y lo anterior no puntúa.
    /// Al practicar se deja un compás de cuenta atrás.
    pub fn seek(&mut self, ms: f64) {
        self.from_ms = ms.clamp(self.start_ms, self.end_ms);
        for (n, &app) in self.notes.iter_mut().zip(&self.app) {
            let skipped = n.start_ms < self.from_ms - 1.0;
            n.state = if app || skipped { State::Auto } else { State::Pending };
            n.offset_ms = 0.0;
            n.wrong = 0;
        }
        self.wrong.clear();
        let lead = if self.listen { 0.0 } else { f64::from(self.beats) * self.beat_ms };
        self.pos_ms = self.from_ms - lead;
    }

    fn next_pending(&self) -> Option<usize> {
        self.notes.iter().position(|n| n.state == State::Pending)
    }

    /// En modo Esperar, ¿está detenido esperando una tecla?
    pub fn waiting(&self) -> bool {
        self.mode == Mode::Wait && self.next_pending().is_some_and(|i| self.pos_ms >= self.notes[i].start_ms)
    }

    pub fn advance(&mut self, dt_ms: f64) {
        let mut target = self.pos_ms + dt_ms.max(0.0);
        match self.mode {
            Mode::Wait => {
                if let Some(i) = self.next_pending() {
                    target = target.min(self.notes[i].start_ms.max(self.pos_ms));
                }
            }
            Mode::Tempo => {
                for n in &mut self.notes {
                    if n.state == State::Pending && target > n.start_ms + LATE_MS {
                        n.state = State::Missed;
                    }
                }
            }
        }
        self.pos_ms = target;
    }

    pub fn finished(&self) -> bool {
        self.next_pending().is_none() && self.pos_ms >= self.end_ms
    }

    pub fn note_on(&mut self, pitch: u8) -> Option<State> {
        if self.finished() {
            return None;
        }
        let found = match self.mode {
            Mode::Wait => self.next_pending().and_then(|first| {
                let at = self.notes[first].start_ms;
                // Se acepta un poco antes de que la nota llegue a la línea.
                if at - self.pos_ms > LATE_MS {
                    return None;
                }
                (first..self.notes.len())
                    .take_while(|&i| self.notes[i].start_ms - at <= GROUP_MS)
                    .find(|&i| self.notes[i].state == State::Pending && self.notes[i].pitch == pitch)
            }),
            Mode::Tempo => (0..self.notes.len())
                .filter(|&i| {
                    let n = &self.notes[i];
                    n.state == State::Pending && n.pitch == pitch && (self.pos_ms - n.start_ms).abs() <= LATE_MS
                })
                .min_by(|&a, &b| {
                    let d = |i: usize| (self.pos_ms - self.notes[i].start_ms).abs();
                    d(a).total_cmp(&d(b))
                }),
        };
        match found {
            Some(i) => {
                let offset = if self.mode == Mode::Wait { 0.0 } else { self.pos_ms - self.notes[i].start_ms };
                let state = if offset.abs() <= HIT_MS {
                    State::Hit
                } else if offset < 0.0 {
                    State::Early
                } else {
                    State::Late
                };
                self.notes[i].state = state;
                self.notes[i].offset_ms = offset;
                Some(state)
            }
            None => {
                // La cuenta atrás no penaliza.
                if self.pos_ms < self.from_ms - LATE_MS {
                    return None;
                }
                let near = self
                    .notes
                    .iter()
                    .enumerate()
                    .filter(|(_, n)| n.state != State::Auto && (self.pos_ms - n.start_ms).abs() <= self.beat_ms)
                    .min_by_key(|(_, n)| (n.state != State::Pending, (self.pos_ms - n.start_ms).abs() as u64))
                    .map(|(i, _)| i);
                if let Some(i) = near {
                    self.notes[i].wrong += 1;
                }
                self.wrong.push((near, pitch));
                None
            }
        }
    }

    pub fn report(&self) -> Report {
        let count = |s| self.notes.iter().filter(|n| n.state == s).count() as u32;
        let (hit, early, late, missed) = (count(State::Hit), count(State::Early), count(State::Late), count(State::Missed));
        let extra = self.wrong.len() as u32;
        let total = self.notes.iter().filter(|n| n.state != State::Auto).count().max(1);
        let points = f64::from(hit) + 0.5 * f64::from(early + late) - 0.25 * f64::from(extra);
        let score = (points.max(0.0) / total as f64 * 100.0).round() as u32;
        let stars = [60, 80, 95].iter().filter(|t| score >= **t).count() as u8;
        Report { score, stars, hit, early, late, missed, extra, tips: self.tips(score) }
    }

    fn errors(n: &PlayNote) -> u32 {
        match n.state {
            State::Missed => 1 + n.wrong,
            State::Auto => 0,
            _ => n.wrong,
        }
    }

    fn tips(&self, score: u32) -> Vec<Tip> {
        let mut tips = vec![];
        // Compás con más errores.
        let mut bars = std::collections::BTreeMap::<u32, u32>::new();
        for n in &self.notes {
            *bars.entry(n.bar).or_default() += Self::errors(n);
        }
        let worst = bars.iter().filter(|(_, e)| **e >= 2).max_by_key(|(b, e)| (**e, std::cmp::Reverse(**b)));
        if let Some((&bar, &errors)) = worst {
            tips.push(Tip::Bar { bar, errors });
        }
        // Desfase sistemático (mediana).
        let mut offsets: Vec<(f64, u32)> = self
            .notes
            .iter()
            .filter(|n| matches!(n.state, State::Hit | State::Early | State::Late))
            .map(|n| (n.offset_ms, n.bar))
            .collect();
        if self.mode == Mode::Tempo && offsets.len() >= 4 {
            offsets.sort_by(|a, b| a.0.total_cmp(&b.0));
            let median = offsets[offsets.len() / 2].0;
            if median.abs() >= 45.0 {
                let bar = if median < 0.0 { offsets[0].1 } else { offsets[offsets.len() - 1].1 };
                tips.push(Tip::Timing { offset_ms: median.round() as i32, bar });
            }
        }
        // Nota más difícil.
        let mut pitches = std::collections::BTreeMap::<u8, (u32, u32)>::new();
        for n in &self.notes {
            let e = Self::errors(n);
            if e > 0 {
                let entry = pitches.entry(n.pitch).or_insert((0, n.bar));
                entry.0 += e;
            }
        }
        if let Some((&pitch, &(errors, bar))) = pitches.iter().max_by_key(|(_, v)| v.0).filter(|(_, v)| v.0 >= 2) {
            let played = self
                .wrong
                .iter()
                .filter(|(i, p)| i.is_some_and(|i| self.notes[i].pitch == pitch) && *p != pitch)
                .map(|(_, p)| *p)
                .next();
            tips.push(Tip::Note { pitch, played, errors, bar });
        }
        if tips.is_empty() && self.wrong.len() >= 2 {
            tips.push(Tip::Extra { count: self.wrong.len() as u32 });
        }
        if tips.is_empty() && score >= 80 {
            tips.push(match (self.mode, self.speed < 0.99) {
                (Mode::Wait, _) => Tip::TryTempo,
                (Mode::Tempo, true) => Tip::SpeedUp { speed: ((self.speed * 100.0).round() as u32 + 10).min(100) },
                (Mode::Tempo, false) => Tip::NextGrade,
            });
        }
        tips
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::song::{Note, Title};

    fn song(pitches: &[u8]) -> Song {
        Song {
            id: "t".into(),
            title: Title { es: "t".into(), en: "t".into() },
            composer: "t".into(),
            grade: 1,
            bpm: 60.0, // 1 pulso = 1000 ms
            beats: 4,
            notes: pitches
                .iter()
                .enumerate()
                .map(|(i, &pitch)| Note { pitch, start: i as f64, dur: 1.0, hand: Hand::Right })
                .collect(),
        }
    }

    fn opts(mode: Mode) -> Options {
        Options { mode, speed: 1.0, low: 48, high: 72, bars: None, hands: Hands::Both, listen: false }
    }

    /// Avanza hasta `ms` y toca.
    fn play(s: &mut Session, ms: f64, pitch: u8) -> Option<State> {
        s.advance(ms - s.pos_ms);
        s.note_on(pitch)
    }

    #[test]
    fn judges_timing_windows() {
        let mut s = Session::new(&song(&[60, 62, 64, 65]), &opts(Mode::Tempo));
        assert_eq!(play(&mut s, 50.0, 60), Some(State::Hit));
        assert_eq!(play(&mut s, 850.0, 62), Some(State::Early));
        assert_eq!(play(&mut s, 2150.0, 64), Some(State::Late));
        s.advance(5000.0);
        assert_eq!(s.notes[3].state, State::Missed);
        assert!(s.finished());
        let r = s.report();
        assert_eq!((r.hit, r.early, r.late, r.missed, r.score), (1, 1, 1, 1, 50));
    }

    #[test]
    fn wait_mode_stops_until_the_right_key() {
        let mut s = Session::new(&song(&[60, 62]), &opts(Mode::Wait));
        s.advance(60_000.0);
        assert_eq!(s.pos_ms, 0.0);
        assert!(s.waiting());
        assert_eq!(s.note_on(61), None);
        assert_eq!(s.note_on(60), Some(State::Hit));
        s.advance(60_000.0);
        assert_eq!(s.pos_ms, 1000.0);
        assert_eq!(s.report().extra, 1);
    }

    #[test]
    fn wait_mode_accepts_a_chord_in_any_order() {
        let mut song = song(&[60, 64]);
        song.notes[1].start = 0.0;
        let mut s = Session::new(&song, &opts(Mode::Wait));
        s.advance(60_000.0);
        assert_eq!(s.note_on(64), Some(State::Hit));
        assert_eq!(s.note_on(60), Some(State::Hit));
    }

    #[test]
    fn count_in_keys_are_free() {
        let mut s = Session::new(&song(&[60]), &opts(Mode::Tempo));
        assert_eq!(s.note_on(71), None);
        assert_eq!(s.report().extra, 0);
    }

    #[test]
    fn every_practised_note_fits_the_selected_keyboard() {
        let mut piece = song(&[33, 48, 60, 72, 84, 100]);
        piece.notes[0].hand = Hand::Left;
        piece.notes[1].hand = Hand::Left;
        for keys in [25u8, 37, 49, 61] {
            let mut o = opts(Mode::Tempo);
            o.high = o.low + keys - 1;
            let s = Session::new(&piece, &o);
            assert!(s.notes.iter().all(|n| n.state == State::Pending && (o.low..=o.high).contains(&n.pitch)), "{keys}");
            // Se conserva el nombre de cada nota.
            assert_eq!(s.notes.iter().map(|n| n.pitch % 12).collect::<Vec<_>>(), vec![9, 0, 0, 0, 0, 4], "{keys}");
        }
    }

    #[test]
    fn folded_notes_that_share_a_key_are_merged_or_shortened() {
        let mut piece = song(&[36, 60, 96, 60]);
        piece.notes[0].hand = Hand::Left;
        piece.notes[1].start = 0.0;
        piece.notes[2].start = 1.0;
        piece.notes[2].dur = 4.0;
        piece.notes[3].start = 2.0;
        let mut o = opts(Mode::Tempo);
        o.low = 60;
        o.high = 72;
        let s = Session::new(&piece, &o);
        assert_eq!(s.notes.iter().map(|n| (n.pitch, n.start_ms, n.dur_ms)).collect::<Vec<_>>(), vec![
            (60, 0.0, 1000.0),
            (72, 1000.0, 4000.0),
            (60, 2000.0, 1000.0),
        ]);
    }

    #[test]
    fn the_app_plays_the_hand_you_do_not_practise() {
        let mut song = song(&[84, 36]);
        song.notes[1].hand = Hand::Left;
        let mut o = opts(Mode::Tempo);
        o.hands = Hands::Right;
        let s = Session::new(&song, &o);
        assert_eq!(s.shift, -12);
        assert_eq!(s.notes.iter().map(|n| n.state).collect::<Vec<_>>(), vec![State::Pending, State::Auto]);
    }

    #[test]
    fn late_player_gets_a_timing_tip() {
        let mut s = Session::new(&song(&[60, 62, 64, 65, 67]), &opts(Mode::Tempo));
        for (i, p) in [60, 62, 64, 65, 67].into_iter().enumerate() {
            play(&mut s, i as f64 * 1000.0 + 140.0, p);
        }
        assert!(matches!(s.report().tips[0], Tip::Timing { offset_ms: 140, .. }));
    }

    #[test]
    fn wrong_note_tip_names_bar_and_both_notes() {
        let mut s = Session::new(&song(&[60, 60, 60, 60, 67]), &opts(Mode::Wait));
        for i in 0..4 {
            play(&mut s, i as f64 * 1000.0, 60);
        }
        s.advance(1000.0);
        s.note_on(65);
        s.note_on(65);
        s.note_on(67);
        assert_eq!(s.report().tips, vec![
            Tip::Bar { bar: 2, errors: 2 },
            Tip::Note { pitch: 67, played: Some(65), errors: 2, bar: 2 },
        ]);
    }

    #[test]
    fn clean_take_suggests_the_next_step() {
        let mut o = opts(Mode::Tempo);
        o.speed = 0.5;
        let mut s = Session::new(&song(&[60]), &o);
        play(&mut s, 0.0, 60);
        let r = s.report();
        assert_eq!((r.score, r.stars), (100, 3));
        assert_eq!(r.tips, vec![Tip::SpeedUp { speed: 60 }]);
    }

    #[test]
    fn listening_plays_every_adapted_note_and_ends() {
        let mut o = opts(Mode::Tempo);
        o.listen = true;
        let mut s = Session::new(&song(&[36, 60]), &o);
        assert!(s.notes.iter().all(|n| n.state == State::Auto && (48..=72).contains(&n.pitch)));
        assert!(!s.finished());
        s.advance(10_000.0);
        assert!(s.finished());
    }

    #[test]
    fn seeking_scores_only_what_comes_after_and_can_go_back() {
        let mut s = Session::new(&song(&[60, 62, 64, 65]), &opts(Mode::Wait));
        s.seek(2000.0);
        assert_eq!(s.pos_ms, -2000.0);
        s.advance(60_000.0);
        assert_eq!(s.pos_ms, 2000.0);
        assert_eq!(s.note_on(64), Some(State::Hit));
        s.advance(1000.0);
        assert_eq!(s.note_on(65), Some(State::Hit));
        assert_eq!(s.report().score, 100);
        s.seek(0.0);
        assert!(s.notes.iter().all(|n| n.state == State::Pending));
        assert_eq!(s.app_notes().count(), 0);
    }

    #[test]
    fn bar_loop_keeps_only_those_bars() {
        let mut o = opts(Mode::Tempo);
        o.bars = Some((2, 2));
        let s = Session::new(&song(&[60, 62, 64, 65, 67, 69]), &o);
        assert_eq!(s.notes.len(), 2);
        assert_eq!(s.start_ms, 4000.0);
        assert_eq!(s.pos_ms, 0.0);
    }
}
