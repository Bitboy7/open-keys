import type { Text } from "./types";

export interface Step {
  text: Text;
  /** "seq": en orden. "chord": a la vez. */
  kind: "seq" | "chord";
  pitches: number[];
  anyOctave?: boolean;
}
export interface Lesson { id: string; title: Text; idea: Text; steps: Step[]; song?: string }

const t = (es: string, en: string): Text => ({ es, en });
const seq = (es: string, en: string, pitches: number[], anyOctave = false): Step => ({ text: t(es, en), kind: "seq", pitches, anyOctave });
const chord = (es: string, en: string, pitches: number[]): Step => ({ text: t(es, en), kind: "chord", pitches });

export const LESSONS: Lesson[] = [
  {
    id: "find-c", title: t("Encuentra el Do", "Find C"),
    idea: t("Las teclas negras van en grupos de dos y tres. Do es la blanca justo a la izquierda de cada grupo de dos.", "Black keys come in groups of two and three. C is the white key just left of each group of two."),
    steps: [
      seq("Toca cualquier Do.", "Play any C.", [60], true),
      seq("Ahora el Do grave y el Do agudo.", "Now the low C, then the high C.", [48, 72]),
      seq("Vuelve al Do central.", "Back to middle C.", [60]),
    ],
  },
  {
    id: "five", title: t("Cinco dedos: Do a Sol", "Five fingers: C to G"),
    idea: t("Pon el pulgar en el Do central. Cada dedo cuida una tecla blanca, sin mover la mano.", "Put your thumb on middle C. Each finger looks after one white key; the hand stays still."),
    steps: [
      seq("Sube: Do, Re, Mi, Fa, Sol.", "Go up: C, D, E, F, G.", [60, 62, 64, 65, 67]),
      seq("Baja hasta el Do.", "Come back down to C.", [67, 65, 64, 62, 60]),
      seq("Salta: Do, Mi, Sol, Mi, Do.", "Skip: C, E, G, E, C.", [60, 64, 67, 64, 60]),
    ],
  },
  {
    id: "semitones", title: t("Semitonos y sostenidos", "Semitones and sharps"),
    idea: t("Un semitono es la distancia a la tecla vecina, sea blanca o negra. El sostenido (♯) sube un semitono.", "A semitone is the distance to the very next key, black or white. A sharp (♯) raises a note by one semitone."),
    steps: [
      seq("Do y su vecino, Do♯.", "C and its neighbour, C♯.", [60, 61]),
      seq("Fa, Fa♯, Sol.", "F, F♯, G.", [65, 66, 67]),
      seq("Mi y Fa son vecinas: no hay negra entre ellas.", "E and F are neighbours: no black key between them.", [64, 65]),
    ],
  },
  {
    id: "intervals", title: t("Intervalos", "Intervals"),
    idea: t("Un intervalo es la distancia entre dos notas. Se cuenta incluyendo la primera: Do a Mi es una tercera.", "An interval is the distance between two notes. Count the first one: C to E is a third."),
    steps: [
      seq("Segunda: Do y Re.", "Second: C and D.", [60, 62]),
      chord("Tercera: Do y Mi a la vez.", "Third: C and E together.", [60, 64]),
      chord("Quinta: Do y Sol a la vez.", "Fifth: C and G together.", [60, 67]),
      chord("Octava: dos Do a la vez.", "Octave: two Cs together.", [60, 72]),
    ],
  },
  {
    id: "scale", title: t("Escala de Do mayor", "C major scale"),
    idea: t("La escala mayor sigue este patrón: tono, tono, semitono, tono, tono, tono, semitono.", "The major scale follows this pattern: tone, tone, semitone, tone, tone, tone, semitone."),
    steps: [
      seq("Sube la escala.", "Play the scale upwards.", [60, 62, 64, 65, 67, 69, 71, 72]),
      seq("Ahora baja.", "Now downwards.", [72, 71, 69, 67, 65, 64, 62, 60]),
      seq("Misma receta desde Sol: necesitas Fa♯.", "Same recipe from G: you need F♯.", [55, 57, 59, 60, 62, 64, 66, 67]),
    ],
  },
  {
    id: "chords", title: t("Tus primeros acordes", "Your first chords"),
    idea: t("Un acorde mayor o menor tiene tres notas: la fundamental, la tercera y la quinta.", "A major or minor chord has three notes: the root, the third and the fifth."),
    steps: [
      chord("Do mayor: Do, Mi, Sol.", "C major: C, E, G.", [60, 64, 67]),
      chord("Fa mayor: Fa, La, Do.", "F major: F, A, C.", [65, 69, 72]),
      chord("Sol mayor: Sol, Si, Re.", "G major: G, B, D.", [55, 59, 62]),
      chord("Vuelve a casa: Do mayor.", "Back home: C major.", [60, 64, 67]),
    ],
  },
  {
    id: "minor", title: t("Mayor y menor", "Major and minor"),
    idea: t("Baja un semitono la tercera de un acorde mayor y se vuelve menor. Escucha cómo cambia el ánimo.", "Lower the third of a major chord by a semitone and it turns minor. Hear the mood change."),
    steps: [
      chord("Do mayor.", "C major.", [60, 64, 67]),
      chord("Do menor: el Mi baja a Mi♭ (la negra).", "C minor: E drops to E♭ (the black key).", [60, 63, 67]),
      chord("La menor, solo con blancas.", "A minor, white keys only.", [57, 60, 64]),
    ],
  },
  {
    id: "rhythm", title: t("El pulso", "The beat"),
    idea: t("El pulso es el latido constante. Una redonda dura cuatro pulsos, una blanca dos y una negra uno.", "The beat is the steady heartbeat. A whole note lasts four beats, a half note two, a quarter note one."),
    steps: [seq("Calienta: toca cuatro veces el Do central.", "Warm up: play middle C four times.", [60, 60, 60, 60])],
    song: "pulse",
  },
];

export interface Progress { index: number; held: Set<number>; wrong: boolean; complete: boolean }
export const startStep = (): Progress => ({ index: 0, held: new Set(), wrong: false, complete: false });

/** Avanza un paso de lección con cada tecla pulsada o soltada. */
export function press(step: Step, state: Progress, pitch: number, on: boolean): Progress {
  if (state.complete) return state;
  const held = new Set(state.held);
  if (!on) {
    held.delete(pitch);
    return { ...state, held };
  }
  held.add(pitch);
  if (step.kind === "chord") {
    const complete = step.pitches.every((p) => held.has(p));
    return { index: state.index, held, wrong: !step.pitches.includes(pitch), complete };
  }
  const want = step.pitches[state.index];
  const ok = step.anyOctave ? pitch % 12 === want % 12 : pitch === want;
  const index = ok ? state.index + 1 : state.index;
  return { index, held, wrong: !ok, complete: index === step.pitches.length };
}
