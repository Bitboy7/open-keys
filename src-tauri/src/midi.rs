use crate::player::{sound, Shared};
use midir::{MidiInput, MidiInputConnection};
use openkeys_core::input::{choose_port, parse_message, Event};
use openkeys_core::synth::Cmd;
use serde::Serialize;
use std::time::Duration;
use tauri::{AppHandle, Emitter};

#[derive(Serialize, Clone)]
struct Status {
    ports: Vec<String>,
    port: Option<String>,
}

fn connect(app: &AppHandle, player: &Shared, name: &str) -> Option<MidiInputConnection<()>> {
    let input = MidiInput::new("Open Keys").ok()?;
    let port = input.ports().into_iter().find(|p| input.port_name(p).is_ok_and(|n| n == name))?;
    let (app, player) = (app.clone(), player.clone());
    let audio = player.lock().unwrap().audio.clone();
    input
        .connect(
            &port,
            "open-keys-in",
            move |_, msg, _| {
                let Some(event) = parse_message(msg) else { return };
                match event {
                    Event::On { pitch, vel } => {
                        sound(&audio, pitch, vel, true);
                        player.lock().unwrap().key(&app, pitch, true);
                    }
                    Event::Off { pitch } => {
                        sound(&audio, pitch, 0, false);
                        player.lock().unwrap().key(&app, pitch, false);
                    }
                    Event::Sustain(on) => audio.send(Cmd::Sustain(on)),
                }
            },
            (),
        )
        .ok()
}

/// Revisa los puertos cada segundo: conecta, reconecta y avisa a la interfaz.
pub fn start(app: AppHandle, player: Shared) {
    let Ok(watcher) = MidiInput::new("Open Keys watcher") else { return };
    std::thread::spawn(move || {
        let mut connection: Option<(String, MidiInputConnection<()>)> = None;
        let mut last: Option<(Vec<String>, Option<String>)> = None;
        loop {
            let names: Vec<String> = watcher.ports().iter().filter_map(|p| watcher.port_name(p).ok()).collect();
            let wanted = player.lock().unwrap().wanted_port.clone();
            let target = choose_port(&names, wanted.as_deref()).map(|i| names[i].clone());
            if connection.as_ref().map(|c| &c.0) != target.as_ref() {
                if connection.take().is_some() {
                    player.lock().unwrap().audio.send(Cmd::Silence);
                }
                connection = target.and_then(|name| connect(&app, &player, &name).map(|c| (name, c)));
            }
            let now = (names, connection.as_ref().map(|c| c.0.clone()));
            if last.as_ref() != Some(&now) {
                let mut p = player.lock().unwrap();
                p.ports = now.0.clone();
                p.port = now.1.clone();
                drop(p);
                let _ = app.emit("midi", Status { ports: now.0.clone(), port: now.1.clone() });
                last = Some(now);
            }
            std::thread::sleep(Duration::from_secs(1));
        }
    });
}
