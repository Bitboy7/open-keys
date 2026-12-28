export type Lang = "es" | "en";
export type Naming = "solfege" | "letters";
export type Hand = "right" | "left";
export type PianoKind = "grand" | "upright" | "saloon" | "electric";
export type Mode = "wait" | "tempo";
export type NoteState = "pending" | "hit" | "early" | "late" | "missed" | "auto";
export type Text = Record<Lang, string>;

export interface Note { pitch: number; start: number; dur: number; hand: Hand }
export interface Song {
  id: string; title: Text; composer: string; grade: number; bpm: number; beats: number;
  notes: Note[]; imported: boolean; best: number | null; stars: number;
}
export interface PlayNote {
  pitch: number; start_ms: number; dur_ms: number; hand: Hand; bar: number;
  state: NoteState; offset_ms: number; wrong: number;
}
export interface SessionView {
  notes: PlayNote[]; pos_ms: number; start_ms: number; end_ms: number;
  beat_ms: number; beats: number; shift: number; folded: number;
}
export interface Options { mode: Mode; speed: number; low: number; high: number; bars: [number, number] | null; hands: Hands; listen?: boolean }
export type Tip =
  | { kind: "bar"; bar: number; errors: number }
  | { kind: "timing"; offset_ms: number; bar: number }
  | { kind: "note"; pitch: number; played: number | null; errors: number; bar: number }
  | { kind: "extra"; count: number }
  | { kind: "speed_up"; speed: number }
  | { kind: "try_tempo" }
  | { kind: "next_grade" };
export interface Report {
  score: number; stars: number; hit: number; early: number; late: number; missed: number; extra: number; tips: Tip[];
}
export interface Entry { id: string; title: Text; composer: string; grade: number; license: string; url: string; page: string }
export type Hands = "both" | "right" | "left";
export interface AppState { catalog: Entry[]; songs: Song[]; lessons: string[]; ports: string[]; port: string | null; audio_error: string | null }
export type Assign = "right" | "left" | "split";
export interface Choice { index: number; hand: Assign }
export interface TrackInfo { index: number; name: string; channel: number; program: number | null; notes: number; low: number; high: number; suggested: Assign }
export interface Events {
  frame: { pos_ms: number; waiting: boolean; notes: PlayNote[] | null };
  done: { report: Report; again: SessionView | null };
  key: { pitch: number; on: boolean };
  midi: { ports: string[]; port: string | null };
}
