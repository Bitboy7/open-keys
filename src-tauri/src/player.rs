//! Sesión en curso: reloj, acompañamiento, metrónomo y eventos hacia la interfaz.
use crate::audio::Audio;
use openkeys_core::{
    practice::{Options, PlayNote, Report, Session, State},
    song::{self, Song},
    store::{self, Progress, Take},
    synth::Cmd,
};
use serde::Serialize;
use std::{
    path::PathBuf,
    sync::{Arc, Mutex},
    time::{Duration, Instant, SystemTime, UNIX_EPOCH},
};
use tauri::{AppHandle, Emitter};

pub type Shared = Arc<Mutex<Player>>;

/// Camino crítico: el sonido no espera a ningún bloqueo.
pub fn sound(audio: &Audio, pitch: u8, vel: u8, on: bool) {
    audio.send(if on { Cmd::On { pitch, vel, app: false } } else { Cmd::Off { pitch, app: false } });
}

pub struct Player {
    pub audio: Audio,
    pub imported: Vec<Song>,
    pub progress: Progress,
    pub dir: PathBuf,
    pub running: Option<Running>,
    pub ports: Vec<String>,
    pub port: Option<String>,
    pub wanted_port: Option<String>,
}

pub struct Running {
    session: Session,
    song: Song,
    options: Options,
    metronome: bool,
    paused: bool,
    next_beat: i64,
    /// Notas que toca la app: (índice, sonando)
    auto: Vec<(usize, bool)>,
    changed: bool,
}

impl Running {
    fn new(song: Song, options: Options, metronome: bool) -> Self {
        let session = Session::new(&song, &options);
        let next_beat = (session.pos_ms / session.beat_ms).ceil() as i64;
        let auto = session.app_notes().map(|i| (i, false)).collect();
        Running { session, song, options, metronome, paused: false, next_beat, auto, changed: false }
    }

    fn view(&self) -> SessionView {
        let s = &self.session;
        SessionView {
            notes: s.notes.clone(),
            pos_ms: s.pos_ms,
            start_ms: s.start_ms,
            end_ms: s.end_ms,
            beat_ms: s.beat_ms,
            beats: s.beats,
            shift: s.shift,
            folded: s.folded,
        }
    }
}

#[derive(Serialize, Clone)]
pub struct SessionView {
    notes: Vec<PlayNote>,
    pos_ms: f64,
    start_ms: f64,
    end_ms: f64,
    beat_ms: f64,
    beats: u8,
    shift: i32,
    folded: u32,
}

#[derive(Serialize, Clone)]
struct Frame {
    pos_ms: f64,
    waiting: bool,
    notes: Option<Vec<PlayNote>>,
}

#[derive(Serialize, Clone)]
struct Key {
    pitch: u8,
    on: bool,
}

#[derive(Serialize, Clone)]
struct Done {
    report: Report,
    /// En bucle, la sesión que empieza de nuevo.
    again: Option<SessionView>,
}

impl Player {
    pub fn start(&mut self, id: &str, options: Options, metronome: bool) -> Result<SessionView, String> {
        self.stop();
        let song = song::builtin()
            .into_iter()
            .chain(self.imported.iter().cloned())
            .find(|s| s.id == id)
            .ok_or("unknown_song")?;
        let running = Running::new(song, options, metronome);
        let view = running.view();
        self.running = Some(running);
        Ok(view)
    }

    pub fn stop(&mut self) {
        self.running = None;
        self.audio.send(Cmd::Silence);
    }

    /// Mueve la sesión a otro punto; funciona también en pausa.
    pub fn seek(&mut self, ms: f64) -> Option<SessionView> {
        let r = self.running.as_mut()?;
        r.session.seek(ms);
        r.next_beat = (r.session.pos_ms / r.session.beat_ms).ceil() as i64;
        r.auto.iter_mut().for_each(|a| a.1 = false);
        self.audio.send(Cmd::Silence);
        Some(r.view())
    }

    pub fn pause(&mut self, paused: bool) {
        if let Some(r) = &mut self.running {
            r.paused = paused;
            if paused {
                self.audio.send(Cmd::Silence);
                r.auto.iter_mut().for_each(|a| a.1 = false);
            }
        }
    }

    /// Evalúa una tecla que ya sonó (ver `sound`) y avisa a la interfaz.
    pub fn key(&mut self, app: &AppHandle, pitch: u8, on: bool) {
        if on {
            if let Some(r) = self.running.as_mut().filter(|r| !r.paused) {
                r.session.note_on(pitch);
                r.changed = true;
            }
        }
        let _ = app.emit("key", Key { pitch, on });
    }

    fn tick(&mut self, app: &AppHandle, dt_ms: f64, send_frame: bool) {
        let Some(r) = self.running.as_mut().filter(|r| !r.paused) else { return };
        let missed = |s: &Session| s.notes.iter().filter(|n| n.state == State::Missed).count();
        let before = missed(&r.session);
        r.session.advance(dt_ms);
        r.changed |= before != missed(&r.session);
        let pos = r.session.pos_ms;

        while pos >= r.next_beat as f64 * r.session.beat_ms {
            let at = r.next_beat as f64 * r.session.beat_ms;
            // Durante la cuenta atrás siempre hay clic.
            if at < r.session.end_ms && (r.metronome || at < r.session.from_ms) {
                let accent = r.next_beat.rem_euclid(i64::from(r.session.beats)) == 0;
                self.audio.send(Cmd::Click { accent });
            }
            r.next_beat += 1;
        }

        for (i, sounding) in &mut r.auto {
            let n = &r.session.notes[*i];
            let inside = pos >= n.start_ms && pos < n.start_ms + n.dur_ms;
            if inside != *sounding {
                *sounding = inside;
                self.audio.send(if inside {
                    Cmd::On { pitch: n.pitch, vel: 60, app: true }
                } else {
                    Cmd::Off { pitch: n.pitch, app: true }
                });
            }
        }

        if r.session.finished() && r.options.listen {
            // Escuchar no puntúa ni se repite; las notas ya se soltaron y se apagan solas.
            let report = r.session.report();
            self.running = None;
            let _ = app.emit("done", Done { report, again: None });
        } else if r.session.finished() {
            let report = r.session.report();
            let looping = r.options.bars.is_some();
            // Ni los bucles ni los intentos empezados a medias cuentan como mejor marca.
            if !looping && r.session.from_ms <= r.session.start_ms {
                self.progress.add(Take {
                    song: r.song.id.clone(),
                    score: report.score,
                    stars: report.stars,
                    mode: r.session.mode,
                    speed: r.options.speed,
                    at: SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs()),
                });
                if let Err(e) = store::save(&self.dir.join("progress.json"), &self.progress) {
                    eprintln!("progreso: {e}");
                }
            }
            let _ = app.emit("frame", Frame { pos_ms: pos, waiting: false, notes: Some(r.session.notes.clone()) });
            self.audio.send(Cmd::Silence);
            let again = looping.then(|| {
                *r = Running::new(r.song.clone(), r.options.clone(), r.metronome);
                r.view()
            });
            if again.is_none() {
                self.running = None;
            }
            let _ = app.emit("done", Done { report, again });
        } else if send_frame || r.changed {
            let notes = r.changed.then(|| r.session.notes.clone());
            r.changed = false;
            let _ = app.emit("frame", Frame { pos_ms: pos, waiting: r.session.waiting(), notes });
        }
    }
}

pub fn start_clock(app: AppHandle, player: Shared) {
    std::thread::spawn(move || {
        let mut last = Instant::now();
        let mut since_frame = 0.0;
        loop {
            std::thread::sleep(Duration::from_millis(4));
            let now = Instant::now();
            let dt = now.duration_since(last).as_secs_f64() * 1000.0;
            last = now;
            since_frame += dt;
            let send = since_frame >= 33.0;
            if send {
                since_frame = 0.0;
            }
            player.lock().unwrap().tick(&app, dt, send);
        }
    });
}
