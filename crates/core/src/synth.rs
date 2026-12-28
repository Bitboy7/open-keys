//! Piano muestreado (SoundFont) y clic de metrónomo.
pub use rustysynth::SoundFont;
use rustysynth::{Synthesizer, SynthesizerSettings};
use std::{f32::consts::TAU, sync::Arc};

/// Canales MIDI separados: la canción (la app) no corta las notas del alumno ni usa su pedal.
const STUDENT: i32 = 0;
const APP: i32 = 1;
const CONTROL: i32 = 0xB0;
const SUSTAIN: i32 = 64;
const POLYPHONY: usize = 128;

/// Un piano ya cargado, listo para pasar al hilo de audio.
pub struct Piano(Box<Synthesizer>);

impl Piano {
    /// `gain` iguala el volumen de las distintas grabaciones.
    pub fn new(font: &Arc<SoundFont>, rate: u32, gain: f32) -> Result<Self, String> {
        let mut settings = SynthesizerSettings::new(rate as i32);
        settings.maximum_polyphony = POLYPHONY;
        let mut synth = Synthesizer::new(font, &settings).map_err(|e| e.to_string())?;
        synth.set_master_volume(gain);
        Ok(Piano(Box::new(synth)))
    }
}

pub enum Cmd {
    Load(Piano),
    On { pitch: u8, vel: u8, app: bool },
    Off { pitch: u8, app: bool },
    Sustain(bool),
    Click { accent: bool },
    Volume(f32),
    Silence,
}

pub struct Synth {
    rate: f32,
    piano: Option<Piano>,
    volume: f32,
    click: f32,
    click_step: f32,
    click_phase: f32,
}

impl Synth {
    pub fn new(rate: f32) -> Self {
        Synth { rate, piano: None, volume: 0.8, click: 0.0, click_step: 0.0, click_phase: 0.0 }
    }

    pub fn handle(&mut self, cmd: Cmd) {
        let channel = |app| if app { APP } else { STUDENT };
        match cmd {
            Cmd::Load(piano) => self.piano = Some(piano),
            Cmd::On { pitch, vel, app } => {
                if let Some(p) = &mut self.piano {
                    p.0.note_on(channel(app), pitch.into(), vel.min(127).into());
                }
            }
            Cmd::Off { pitch, app } => {
                if let Some(p) = &mut self.piano {
                    p.0.note_off(channel(app), pitch.into());
                }
            }
            Cmd::Sustain(on) => {
                if let Some(p) = &mut self.piano {
                    p.0.process_midi_message(STUDENT, CONTROL, SUSTAIN, if on { 127 } else { 0 });
                }
            }
            Cmd::Click { accent } => {
                self.click = 0.25;
                self.click_step = if accent { 1600.0 } else { 1100.0 } / self.rate;
                self.click_phase = 0.0;
            }
            Cmd::Volume(v) => self.volume = v.clamp(0.0, 1.0),
            Cmd::Silence => {
                if let Some(p) = &mut self.piano {
                    p.0.process_midi_message(STUDENT, CONTROL, SUSTAIN, 0);
                    p.0.note_off_all(true);
                }
                self.click = 0.0;
            }
        }
    }

    /// Rellena un bloque estéreo; `left` y `right` miden lo mismo.
    pub fn render(&mut self, left: &mut [f32], right: &mut [f32]) {
        match &mut self.piano {
            Some(p) => p.0.render(left, right),
            None => {
                left.fill(0.0);
                right.fill(0.0);
            }
        }
        for (l, r) in left.iter_mut().zip(right) {
            let mut click = 0.0;
            if self.click > 0.001 {
                click = (self.click_phase * TAU).sin() * self.click;
                self.click_phase = (self.click_phase + self.click_step).fract();
                self.click *= 1.0 - 1.0 / (self.rate * 0.008);
            }
            *l = limit((*l + click) * self.volume);
            *r = limit((*r + click) * self.volume);
        }
    }
}

/// Transparente hasta 0,8; por encima redondea sin pasar de 1.
fn limit(x: f32) -> f32 {
    const KNEE: f32 = 0.8;
    if x.abs() <= KNEE {
        x
    } else {
        x.signum() * (KNEE + (1.0 - KNEE) * ((x.abs() - KNEE) / (1.0 - KNEE)).tanh())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peak(s: &mut Synth, samples: usize) -> f32 {
        let (mut l, mut r) = (vec![0.0; samples], vec![0.0; samples]);
        s.render(&mut l, &mut r);
        l.iter().chain(&r).map(|x| x.abs()).fold(0.0, f32::max)
    }

    #[test]
    fn limiter_keeps_quiet_signal_and_never_clips() {
        assert_eq!(limit(0.5), 0.5);
        assert!(limit(40.0) <= 1.0 && limit(-40.0) >= -1.0);
    }

    #[test]
    fn click_sounds_without_a_piano() {
        let mut s = Synth::new(48_000.0);
        assert_eq!(peak(&mut s, 100), 0.0);
        s.handle(Cmd::Click { accent: true });
        assert!(peak(&mut s, 100) > 0.05);
    }

    /// Necesita los pianos: `node scripts/fetch-pianos.mjs && cargo test -p openkeys-core -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn every_piano_sounds_releases_and_sustains() {
        for name in ["grand", "upright", "saloon", "electric"] {
            let path = format!("{}/../../src-tauri/sounds/{name}.sf2", env!("CARGO_MANIFEST_DIR"));
            let font = Arc::new(SoundFont::new(&mut std::fs::File::open(path).unwrap()).unwrap());
            let mut s = Synth::new(48_000.0);
            s.handle(Cmd::Load(Piano::new(&font, 48_000, 1.0).unwrap()));
            s.handle(Cmd::Volume(1.0));
            // El registro que usan teclados y canciones debe sonar.
            for pitch in [33, 48, 60, 72, 84, 96, 108] {
                s.handle(Cmd::On { pitch, vel: 96, app: false });
                let level = peak(&mut s, 4_800);
                println!("{name} {pitch}: {level:.3}");
                assert!(level > 0.005, "{name}: la nota {pitch} no suena");
                s.handle(Cmd::Silence);
                peak(&mut s, 4_800);
            }
            for pitch in [48, 60, 64, 67] {
                s.handle(Cmd::On { pitch, vel: 110, app: false });
            }
            println!("{name} acorde: {:.3}", peak(&mut s, 24_000));
            s.handle(Cmd::Silence);
            s.handle(Cmd::Sustain(true));
            s.handle(Cmd::On { pitch: 60, vel: 100, app: false });
            s.handle(Cmd::Off { pitch: 60, app: false });
            peak(&mut s, 24_000);
            let held = peak(&mut s, 4_800);
            s.handle(Cmd::Sustain(false));
            peak(&mut s, 96_000);
            assert!(peak(&mut s, 4_800) < held / 4.0, "{name}: el pedal y la liberación");
        }
    }
}
