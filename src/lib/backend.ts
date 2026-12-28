import { invoke, isTauri } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type { AppState, Choice, Events, Options, PianoKind, SessionView, TrackInfo } from "./types";

export interface Backend {
  native: boolean;
  state(): Promise<AppState>;
  start(id: string, options: Options, metronome: boolean): Promise<SessionView>;
  stop(): Promise<void>;
  pause(paused: boolean): Promise<void>;
  seek(ms: number): Promise<SessionView | null>;
  note(pitch: number, on: boolean): Promise<void>;
  preview(pitch: number, on: boolean): Promise<void>;
  volume(volume: number): Promise<void>;
  piano(kind: PianoKind): Promise<void>;
  selectPort(name: string): Promise<void>;
  inspect(bytes: number[]): Promise<TrackInfo[]>;
  importMidi(bytes: number[], parts: Choice[], title: string): Promise<string>;
  remove(id: string): Promise<void>;
  download(id: string): Promise<void>;
  completeLesson(id: string): Promise<void>;
  on<K extends keyof Events>(event: K, handler: (payload: Events[K]) => void): () => void;
}

const native: Backend = {
  native: true,
  state: () => invoke("app_state"),
  start: (id, options, metronome) => invoke("practice_start", { id, options, metronome }),
  stop: () => invoke("practice_stop"),
  seek: (ms) => invoke("practice_seek", { ms }),
  pause: (paused) => invoke("practice_pause", { paused }),
  note: (pitch, on) => invoke("note", { pitch, vel: on ? 96 : 0, on }),
  preview: (pitch, on) => invoke("preview", { pitch, on }),
  volume: (volume) => invoke("set_volume", { volume }),
  piano: (name) => invoke("set_piano", { name }),
  selectPort: (name) => invoke("select_port", { name }),
  inspect: (bytes) => invoke("inspect_midi", { bytes }),
  importMidi: (bytes, parts, title) => invoke("import_midi", { bytes, parts, title }),
  remove: (id) => invoke("delete_song", { id }),
  download: (id) => invoke("download_song", { id }),
  completeLesson: (id) => invoke("complete_lesson", { id }),
  on: (event, handler) => {
    const off = listen(event, (e) => handler(e.payload as never));
    return () => void off.then((f) => f());
  },
};

export async function createBackend(): Promise<Backend> {
  return isTauri() ? native : (await import("./preview")).preview();
}
