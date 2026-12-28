#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod audio;
mod midi;
mod player;

use openkeys_core::{
    catalog, midi_file,
    practice::Options,
    song::{self, Song},
    store::{self, Progress},
    synth::{Cmd, Piano, SoundFont},
};
use player::{Player, SessionView, Shared};
use serde::Serialize;
use std::{
    sync::{Arc, Mutex},
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tauri::{Manager, State};

#[derive(Serialize)]
struct SongCard {
    #[serde(flatten)]
    song: Song,
    imported: bool,
    best: Option<u32>,
    stars: u8,
}

#[derive(Serialize)]
struct AppState {
    songs: Vec<SongCard>,
    catalog: Vec<catalog::Entry>,
    lessons: Vec<String>,
    ports: Vec<String>,
    port: Option<String>,
    audio_error: Option<String>,
}

#[tauri::command]
fn app_state(p: State<Shared>) -> AppState {
    let p = p.lock().unwrap();
    let card = |song: &Song, imported| {
        let best = p.progress.best(&song.id);
        SongCard { song: song.clone(), imported, best: best.map(|t| t.score), stars: best.map_or(0, |t| t.stars) }
    };
    let builtin = song::builtin();
    AppState {
        songs: builtin.iter().map(|s| card(s, false)).chain(p.imported.iter().map(|s| card(s, true))).collect(),
        catalog: catalog::catalog(),
        lessons: p.progress.lessons.clone(),
        ports: p.ports.clone(),
        port: p.port.clone(),
        audio_error: p.audio.error.clone(),
    }
}

#[tauri::command]
fn practice_start(p: State<Shared>, id: String, options: Options, metronome: bool) -> Result<SessionView, String> {
    p.lock().unwrap().start(&id, options, metronome)
}

#[tauri::command]
fn practice_stop(p: State<Shared>) {
    p.lock().unwrap().stop();
}

#[tauri::command]
fn practice_seek(p: State<Shared>, ms: f64) -> Option<SessionView> {
    p.lock().unwrap().seek(ms)
}

#[tauri::command]
fn practice_pause(p: State<Shared>, paused: bool) {
    p.lock().unwrap().pause(paused);
}

#[tauri::command]
fn note(app: tauri::AppHandle, p: State<Shared>, pitch: u8, vel: u8, on: bool) {
    let pitch = pitch.min(127);
    let mut p = p.lock().unwrap();
    player::sound(&p.audio, pitch, vel.min(127), on);
    p.key(&app, pitch, on);
}

/// Sonido de ejemplo de las lecciones: no cuenta como tecla del alumno.
#[tauri::command]
fn preview(p: State<Shared>, pitch: u8, on: bool) {
    let cmd = if on { Cmd::On { pitch, vel: 80, app: true } } else { Cmd::Off { pitch, app: true } };
    p.lock().unwrap().audio.send(cmd);
}

#[tauri::command]
fn set_volume(p: State<Shared>, volume: f32) {
    p.lock().unwrap().audio.send(Cmd::Volume(volume));
}

/// Carga las grabaciones fuera de los hilos de audio e interfaz y cambia de piano.
#[tauri::command]
async fn set_piano(app: tauri::AppHandle, p: State<'_, Shared>, name: String) -> Result<(), String> {
    // Lista fija: el nombre nunca se usa como ruta libre. La ganancia iguala volúmenes.
    let (file, gain) = match name.as_str() {
        "grand" => ("grand.sf2", 0.85),
        "upright" => ("upright.sf2", 0.85),
        "saloon" => ("saloon.sf2", 0.85),
        "electric" => ("electric.sf2", 0.85),
        _ => return Err("piano_failed".into()),
    };
    let path = app.path().resource_dir().map_err(|_| "piano_failed")?.join("sounds").join(file);
    let audio = p.lock().unwrap().audio.clone();
    let rate = audio.rate;
    let piano = tauri::async_runtime::spawn_blocking(move || {
        let mut file = std::io::BufReader::new(std::fs::File::open(path).map_err(|e| e.to_string())?);
        let font = SoundFont::new(&mut file).map_err(|e| e.to_string())?;
        Piano::new(&Arc::new(font), rate, gain)
    })
    .await
    .map_err(|_| "piano_failed")?
    .map_err(|e| {
        eprintln!("piano: {e}");
        "piano_failed"
    })?;
    audio.send(Cmd::Load(piano));
    Ok(())
}

#[tauri::command]
fn select_port(p: State<Shared>, name: String) {
    p.lock().unwrap().wanted_port = Some(name);
}

#[tauri::command]
fn inspect_midi(bytes: Vec<u8>) -> Result<Vec<midi_file::TrackInfo>, String> {
    midi_file::inspect(&bytes)
}

#[tauri::command]
fn import_midi(p: State<Shared>, bytes: Vec<u8>, parts: Vec<midi_file::Choice>, title: String) -> Result<String, String> {
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis());
    let title = title.trim();
    let title = if title.is_empty() { "MIDI" } else { title };
    let id = format!("midi-{now}");
    let song = midi_file::import(&bytes, &parts, &id, &title.chars().take(80).collect::<String>())?;
    let mut p = p.lock().unwrap();
    p.imported.push(song);
    store::save(&p.dir.join("library.json"), &p.imported).map_err(|_| "save_failed")?;
    Ok(id)
}

fn fetch(url: &str) -> Result<Vec<u8>, ureq::Error> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .https_only(true)
        .timeout_global(Some(Duration::from_secs(20)))
        .build()
        .into();
    agent
        .get(url)
        .header("User-Agent", "OpenKeys")
        .call()?
        .body_mut()
        .with_config()
        .limit(midi_file::MAX_BYTES as u64)
        .read_to_vec()
}

/// Descarga una pieza del catálogo fijo y la guarda para usarla sin conexión.
#[tauri::command]
async fn download_song(p: State<'_, Shared>, id: String) -> Result<(), String> {
    let entry = catalog::catalog().into_iter().find(|e| e.id == id).ok_or("unknown_song")?;
    let url = entry.url.clone();
    let bytes = tauri::async_runtime::spawn_blocking(move || fetch(&url))
        .await
        .map_err(|_| "download_failed")?
        .map_err(|e| {
            eprintln!("descarga: {e}");
            "download_failed"
        })?;
    let song = catalog::to_song(&entry, &bytes)?;
    let mut p = p.lock().unwrap();
    p.imported.retain(|s| s.id != song.id);
    p.imported.push(song);
    store::save(&p.dir.join("library.json"), &p.imported).map_err(|_| "save_failed".into())
}

#[tauri::command]
fn delete_song(p: State<Shared>, id: String) -> Result<(), String> {
    let mut p = p.lock().unwrap();
    p.stop();
    p.imported.retain(|s| s.id != id);
    store::save(&p.dir.join("library.json"), &p.imported).map_err(|_| "save_failed".into())
}

#[tauri::command]
fn complete_lesson(p: State<Shared>, id: String) -> Result<(), String> {
    let mut p = p.lock().unwrap();
    p.progress.complete_lesson(&id);
    store::save(&p.dir.join("progress.json"), &p.progress).map_err(|_| "save_failed".into())
}

fn main() {
    tauri::Builder::default()
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            let player: Shared = Arc::new(Mutex::new(Player {
                audio: audio::start(),
                imported: store::load(&dir.join("library.json")),
                progress: store::load::<Progress>(&dir.join("progress.json")),
                dir,
                running: None,
                ports: vec![],
                port: None,
                wanted_port: None,
            }));
            app.manage(player.clone());
            // En macOS el primer cliente MIDI debe crearse en el hilo principal para ver conexiones en caliente.
            midi::start(app.handle().clone(), player.clone());
            player::start_clock(app.handle().clone(), player);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            app_state, practice_start, practice_stop, practice_pause, practice_seek, note, preview, set_volume, set_piano, select_port,
            inspect_midi, import_midi, download_song, delete_song, complete_lesson
        ])
        .run(tauri::generate_context!())
        .expect("no se pudo iniciar Open Keys");
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Usa la red: `cargo test -p open-keys -- --ignored`.
    #[test]
    #[ignore]
    fn every_catalog_piece_downloads_and_imports() {
        for entry in catalog::catalog() {
            let bytes = fetch(&entry.url).unwrap_or_else(|e| panic!("{}: {e}", entry.id));
            let song = catalog::to_song(&entry, &bytes).unwrap_or_else(|e| panic!("{}: {e}", entry.id));
            assert!(!song.notes.is_empty(), "{}", entry.id);
        }
    }
}
