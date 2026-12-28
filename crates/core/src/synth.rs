//! Piano aditivo sencillo y clic de metrónomo; sin archivos de sonido.
use std::f32::consts::TAU;

const MAX_VOICES: usize = 32;

struct Voice {
    pitch: u8,
    phase: f32,
    step: f32,
    amp: f32,
    env: f32,
    attack: f32,
    held: bool,
    sustained: bool,
    /// Voz de la canción (la app), independiente de las del alumno.
    app: bool,
}

#[derive(Debug, Clone, Copy)]
pub enum Cmd {
    On { pitch: u8, vel: u8, app: bool },
    Off { pitch: u8, app: bool },
    Sustain(bool),
    Click { accent: bool },
    Volume(f32),
    Silence,
}

pub struct Synth {
    rate: f32,
    voices: Vec<Voice>,
    sustain: bool,
    volume: f32,
    click: f32,
    click_step: f32,
    click_phase: f32,
}

impl Synth {
    pub fn new(rate: f32) -> Self {
        Synth {
            rate,
            voices: Vec::with_capacity(MAX_VOICES),
            sustain: false,
            volume: 0.8,
            click: 0.0,
            click_step: 0.0,
            click_phase: 0.0,
        }
    }

    pub fn handle(&mut self, cmd: Cmd) {
        match cmd {
            Cmd::On { pitch, vel, app } => {
                if self.voices.len() == MAX_VOICES {
                    self.voices.remove(0);
                }
                let hz = 440.0 * 2f32.powf((f32::from(pitch) - 69.0) / 12.0);
                self.voices.push(Voice {
                    pitch,
                    phase: 0.0,
                    step: hz / self.rate,
                    amp: 0.08 + 0.22 * f32::from(vel.min(127)) / 127.0,
                    env: 1.0,
                    attack: 0.0,
                    held: true,
                    sustained: false,
                    app,
                });
            }
            Cmd::Off { pitch, app } => {
                let sustain = self.sustain && !app;
                for v in self.voices.iter_mut().filter(|v| v.pitch == pitch && v.app == app && v.held) {
                    v.held = false;
                    v.sustained = sustain;
                }
            }
            Cmd::Sustain(on) => {
                self.sustain = on;
                if !on {
                    self.voices.iter_mut().for_each(|v| v.sustained = false);
                }
            }
            Cmd::Click { accent } => {
                self.click = 0.25;
                self.click_step = if accent { 1600.0 } else { 1100.0 } / self.rate;
                self.click_phase = 0.0;
            }
            Cmd::Volume(v) => self.volume = v.clamp(0.0, 1.0),
            Cmd::Silence => {
                self.voices.clear();
                self.sustain = false;
                self.click = 0.0;
            }
        }
    }

    pub fn next_sample(&mut self) -> f32 {
        let decay = 1.0 - 1.0 / (self.rate * 1.6);
        let release = 1.0 - 1.0 / (self.rate * 0.08);
        let attack = 1.0 / (self.rate * 0.004);
        let mut out = 0.0;
        for v in &mut self.voices {
            v.attack = (v.attack + attack).min(1.0);
            v.env *= if v.held || v.sustained { decay } else { release };
            let w = v.phase * TAU;
            // Los armónicos altos se apagan antes, como en una cuerda.
            let tone = w.sin() + v.env * (0.45 * (2.0 * w).sin() + 0.2 * (3.0 * w).sin() + 0.1 * (4.0 * w).sin());
            out += tone * v.amp * v.env * v.attack;
            v.phase = (v.phase + v.step).fract();
        }
        self.voices.retain(|v| v.env > 0.001);
        if self.click > 0.001 {
            out += (self.click_phase * TAU).sin() * self.click;
            self.click_phase = (self.click_phase + self.click_step).fract();
            self.click *= 1.0 - 1.0 / (self.rate * 0.008);
        }
        (out * self.volume).tanh()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn peak(s: &mut Synth, samples: usize) -> f32 {
        (0..samples).map(|_| s.next_sample().abs()).fold(0.0, f32::max)
    }

    #[test]
    fn sounds_releases_and_sustains() {
        let mut s = Synth::new(48_000.0);
        assert_eq!(peak(&mut s, 100), 0.0);
        s.handle(Cmd::Sustain(true));
        s.handle(Cmd::On { pitch: 60, vel: 100, app: false });
        assert!(peak(&mut s, 2_000) > 0.05);
        s.handle(Cmd::Off { pitch: 60, app: false });
        assert!(peak(&mut s, 48_000) > 0.05, "el pedal mantiene la nota");
        s.handle(Cmd::Sustain(false));
        peak(&mut s, 48_000);
        assert_eq!(peak(&mut s, 100), 0.0);
    }

    #[test]
    fn many_loud_notes_never_clip() {
        let mut s = Synth::new(48_000.0);
        for p in 40..90 {
            s.handle(Cmd::On { pitch: p, vel: 127, app: false });
        }
        assert!(peak(&mut s, 10_000) <= 1.0);
    }
}
