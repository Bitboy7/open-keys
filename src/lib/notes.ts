import type { Naming } from "./types";

const NAMES: Record<Naming, string[]> = {
  solfege: ["Do", "Do♯", "Re", "Re♯", "Mi", "Fa", "Fa♯", "Sol", "Sol♯", "La", "La♯", "Si"],
  letters: ["C", "C♯", "D", "D♯", "E", "F", "F♯", "G", "G♯", "A", "A♯", "B"],
};
/** Un color por nota natural; el sostenido hereda el de la natural anterior. */
const COLORS = ["#ff5d5f", "#ff9a3d", "#ffd23f", "#3ecf8e", "#33c3d9", "#7d97ff", "#c77dff"];
const STEP = [0, 0, 1, 1, 2, 3, 3, 4, 4, 5, 5, 6];

export const noteName = (pitch: number, naming: Naming) => NAMES[naming][pitch % 12];
export const noteColor = (pitch: number) => COLORS[STEP[pitch % 12]];
export const isBlack = (pitch: number) => [1, 3, 6, 8, 10].includes(pitch % 12);
/** Posición vertical en grados de la escala; los sostenidos van a media altura. */
export const staffStep = (pitch: number) => Math.floor(pitch / 12) * 7 + STEP[pitch % 12] + (isBlack(pitch) ? 0.5 : 0);

/** Teclado del PC (por posición física): fila Z = octava grave, fila Q = octava aguda. */
export const PC_KEYS: Record<string, number> = {
  KeyZ: 0, KeyS: 1, KeyX: 2, KeyD: 3, KeyC: 4, KeyV: 5, KeyG: 6, KeyB: 7, KeyH: 8, KeyN: 9, KeyJ: 10, KeyM: 11,
  KeyQ: 12, Digit2: 13, KeyW: 14, Digit3: 15, KeyE: 16, KeyR: 17, Digit5: 18, KeyT: 19, Digit6: 20, KeyY: 21,
  Digit7: 22, KeyU: 23, KeyI: 24, Digit9: 25, KeyO: 26, Digit0: 27, KeyP: 28,
};
const PC_LABELS = Object.fromEntries(Object.entries(PC_KEYS).map(([code, n]) => [n, code.replace(/Key|Digit/, "")]));

export function pcPitch(code: string, base: number): number | null {
  const offset = PC_KEYS[code];
  return offset === undefined ? null : base + offset;
}
export const pcLabel = (pitch: number, base: number): string => PC_LABELS[pitch - base] ?? "";

/** Desplaza el teclado dibujado por octavas para incluir la tecla pulsada. */
export function follow(low: number, keys: number, pitch: number): number {
  let next = low;
  while (pitch < next) next -= 12;
  while (pitch > next + keys - 1) next += 12;
  return Math.max(0, next);
}

/** Posición y ancho (en %) de una tecla en el teclado dibujado; la pista en cascada usa la misma. */
export function keyBox(pitch: number, low: number, keys: number): { left: number; width: number } | null {
  if (pitch < low || pitch >= low + keys) return null;
  let before = 0;
  let whites = 0;
  for (let p = low; p < low + keys; p++) {
    if (isBlack(p)) continue;
    whites++;
    if (p < pitch) before++;
  }
  const width = 100 / whites;
  return isBlack(pitch) ? { left: (before - 0.3) * width, width: width * 0.6 } : { left: before * width, width };
}
