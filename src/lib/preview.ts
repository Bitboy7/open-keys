// Backend simulado para ver la interfaz en un navegador. La evaluación real vive en Rust.
import catalog from "../../crates/core/data/catalog.json";
import songs from "../../crates/core/data/songs.json";
import type { Backend } from "./backend";
import type { Events, Hand, PlayNote, SessionView, Song } from "./types";

const STEPS: Record<string, number> = { C: 0, D: 2, E: 4, F: 5, G: 7, A: 9, B: 11 };

function line(text: string, hand: Hand) {
  let at = 0;
  return text.split(/\s+/).filter(Boolean).flatMap((token) => {
    const [names, d] = token.split(":");
    const dur = d ? Number(d) : 1;
    const start = at;
    at += dur;
    if (names === "r") return [];
    return names.split("+").map((n) => ({
      pitch: (Number(n.slice(-1)) + 1) * 12 + STEPS[n[0]] + (n[1] === "#" ? 1 : n[1] === "b" ? -1 : 0),
      start, dur, hand,
    }));
  });
}

export function preview(): Backend {
  const all: Song[] = songs.map((s) => ({
    ...s, notes: [...line(s.right, "right"), ...line(s.left, "left")].sort((a, b) => a.start - b.start),
    imported: false, best: null, stars: 0,
  }));
  const handlers = new Map<keyof Events, Set<(p: never) => void>>();
  let session: SessionView | null = null;
  let timer = 0;
  let base: PlayNote["state"][] = [];
  let wait = true;
  const emit = <K extends keyof Events>(k: K, p: Events[K]) => handlers.get(k)?.forEach((h) => h(p as never));
  // Solo el consejo por compás, para poder ver el panel de resultados.
  const worst = (notes: PlayNote[]) => {
    const bars = new Map<number, number>();
    notes.filter((n) => n.state === "missed").forEach((n) => bars.set(n.bar, (bars.get(n.bar) ?? 0) + 1));
    const [bar, errors] = [...bars].sort((a, b) => b[1] - a[1])[0] ?? [];
    return bar ? [{ kind: "bar" as const, bar, errors }] : [];
  };
  const next = () => session?.notes.find((n) => n.state === "pending");
  const stop = async () => { clearInterval(timer); session = null; };
  const run = () => {
    timer = window.setInterval(() => {
      if (!session) return;
      const n = next();
      session.pos_ms = wait && n ? Math.min(session.pos_ms + 33, Math.max(n.start_ms, session.pos_ms)) : session.pos_ms + 33;
      if (!wait) session.notes.forEach((m) => { if (m.state === "pending" && session!.pos_ms > m.start_ms + 220) m.state = "missed"; });
      emit("frame", { pos_ms: session.pos_ms, waiting: wait && !!n && session.pos_ms >= n.start_ms, notes: [...session.notes] });
      if (!next() && session.pos_ms >= session.end_ms) {
        const hit = session.notes.filter((m) => m.state === "hit").length;
        const score = Math.round((hit / session.notes.length) * 100);
        emit("done", { report: { score, stars: score >= 95 ? 3 : score >= 80 ? 2 : score >= 60 ? 1 : 0, hit, early: 0, late: 0, missed: session.notes.length - hit, extra: 0, tips: worst(session.notes) }, again: null });
        void stop();
      }
    }, 33);
  };
  const press = (pitch: number, on: boolean) => {
    emit("key", { pitch, on });
    const n = next();
    if (on && session && n && n.pitch === pitch && Math.abs(session.pos_ms - n.start_ms) <= 220) n.state = "hit";
  };
  return {
    native: false,
    state: async () => ({ catalog, songs: all, lessons: [], ports: [], port: null, audio_error: null }),
    start: async (id, o, _metronome) => {
      await stop();
      const song = all.find((s) => s.id === id)!;
      const beat = 60000 / (song.bpm * o.speed);
      wait = o.mode === "wait";
      const notes: PlayNote[] = song.notes
        .map((n) => ({ pitch: n.pitch, start_ms: n.start * beat, dur_ms: n.dur * beat, hand: n.hand, bar: Math.floor(n.start / song.beats) + 1, state: (!o.listen && (o.hands === "both" || o.hands === n.hand) ? "pending" : "auto") as PlayNote["state"], offset_ms: 0, wrong: 0 }))
        .filter((n) => !o.bars || (n.bar >= o.bars[0] && n.bar <= o.bars[1]));
      const start = o.bars ? (o.bars[0] - 1) * song.beats * beat : 0;
      const lead = o.listen ? 300 : song.beats * beat;
      session = { notes, pos_ms: start - lead, start_ms: start, end_ms: Math.max(...notes.map((n) => n.start_ms + n.dur_ms)), beat_ms: beat, beats: song.beats, shift: 0, folded: 0 };
      base = notes.map((n) => n.state);
      run();
      return { ...session };
    },
    stop,
    seek: async (ms) => {
      if (!session) return null;
      session.pos_ms = ms;
      session.notes.forEach((n, i) => { n.state = n.start_ms < ms - 1 || base[i] === "auto" ? "auto" : "pending"; });
      return { ...session, notes: [...session.notes] };
    },
    pause: async (paused) => { clearInterval(timer); if (!paused) run(); },
    note: async (pitch, on) => press(pitch, on),
    preview: async () => {},
    volume: async () => {},
    piano: async () => {},
    selectPort: async () => {},
    inspect: async () => { throw "invalid"; },
    importMidi: async () => { throw "invalid"; },
    remove: async () => {},
    download: async () => { throw "download_failed"; },
    completeLesson: async () => {},
    on: (event, handler) => {
      const set = handlers.get(event) ?? new Set();
      handlers.set(event, set.add(handler as never));
      return () => void set.delete(handler as never);
    },
  };
}
