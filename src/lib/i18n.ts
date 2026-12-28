import type { Lang, Naming, Tip } from "./types";
import { noteName } from "./notes";

const es = {
  songs: "Canciones", theory: "Teoría", import: "Importar MIDI", settings: "Ajustes",
  connected: "conectado", noMidi: "Sin teclado MIDI", usePc: "Puedes tocar con el teclado del PC",
  grade: "Grado", allGrades: "Todos", best: "Mejor", new: "Sin tocar", practice: "Practicar", yours: "Importada",
  delete: "Borrar", download: "Descargar", downloading: "Descargando…", inLibrary: "En tu biblioteca",
  downloadHelp: "Piezas de Mutopia Project. Necesitas internet solo para descargar. El grado es orientativo y se refiere a la mano derecha.",
  download_failed: "No se pudo descargar. Revisa tu conexión e inténtalo de nuevo.", license: "Licencia", publicDomain: "Dominio público",
  handsLabel: "Manos", bothHands: "Ambas", rightOnly: "Derecha", leftOnly: "Izquierda", unknown_song: "Esa canción ya no está.",
  theme: "Tema", night: "Noche", midnight: "Medianoche", hideMenu: "Ocultar menú", showMenu: "Mostrar menú", leftMark: "izq.", traditional: "Tradicional", confirmDelete: "¿Borrar?", noSongs: "No hay canciones de este grado.",
  wait: "Esperar", tempoMode: "Tempo", speed: "Velocidad", metronome: "Metrónomo", start: "Empezar", stop: "Detener",
  pause: "Pausa", resume: "Continuar", back: "Canciones", bar: "Compás", of: "de", loop: "En bucle", endLoop: "Quitar bucle",
  waitHelp: "La canción se detiene hasta que toques la nota correcta.", tempoHelp: "La canción sigue; toca cada nota al cruzar la línea.",
  tips: "Consejos", tipsIdle: "Al terminar verás aquí qué compás y qué nota repetir.", playing: "Sigue la línea blanca.",
  score: "Puntuación", hit: "A tiempo", early: "Temprano", late: "Tarde", missed: "Falladas", extra: "Teclas de más",
  again: "Otra vez", clean: "Intento limpio.", noTip: "Sin un patrón claro. Repite con la velocidad un poco más baja.",
  shifted: "Se toca {n} octava(s) {dir} para caber en tu teclado.", up: "más arriba", down: "más abajo",
  autoNotes: "{n} nota(s) no caben y las toca la app.",
  lessons: "Lecciones", done: "Completada", listen: "Escuchar", restart: "Empezar de nuevo", next: "Siguiente lección",
  lessonDone: "Lección completada.", step: "Paso", notQuite: "Esa no. Busca la tecla marcada.",
  importHelp: "Elige un archivo .mid. Se queda en tu computadora.", choose: "Elegir archivo", name: "Nombre",
  rightHand: "Mano derecha (la tocas tú)", leftHand: "Mano izquierda", none: "Ninguna", add: "Añadir a canciones",
  added: "«{name}» se añadió a tus canciones.", addedHelp: "Se guardó en tu computadora. La encuentras en Canciones.", track: "Pista", notes: "notas",
  language: "Idioma", noteNames: "Nombres de las notas", keyboard: "Tamaño del teclado", lowest: "Nota más grave",
  volume: "Volumen", midiPort: "Puerto MIDI", noPorts: "No se detecta ningún puerto. Conecta el teclado por USB.",
  pcHelp: "Teclado del PC: la fila Z es la octava grave y la fila Q la aguda. Flechas ← → cambian de octava.",
  padsHelp: "Arturia MiniLab 3: usa el puerto «Minilab3 MIDI». Los pads no cuentan como teclas.",
  preview: "Vista previa en navegador: sin sonido ni MIDI.",
  audioError: "No se pudo abrir la salida de audio", errorLabel: "Algo falló",
  invalid: "Ese archivo no es un MIDI válido.", too_large: "El archivo pasa de 5 MB.", too_many_notes: "El archivo tiene demasiadas notas.",
  smpte: "Este MIDI usa tiempo SMPTE, que aún no se admite.", no_notes: "No tiene notas tocables (la percusión se ignora).",
  save_failed: "No se pudo guardar en disco.",
};
export type Key = keyof typeof es;

const en: Record<Key, string> = {
  songs: "Songs", theory: "Theory", import: "Import MIDI", settings: "Settings",
  connected: "connected", noMidi: "No MIDI keyboard", usePc: "You can play with the computer keyboard",
  grade: "Grade", allGrades: "All", best: "Best", new: "Not played", practice: "Practise", yours: "Imported",
  delete: "Delete", download: "Download", downloading: "Downloading…", inLibrary: "In your library",
  downloadHelp: "Pieces from the Mutopia Project. You only need internet to download. Grades are approximate and refer to the right hand.",
  download_failed: "Could not download. Check your connection and try again.", license: "Licence", publicDomain: "Public domain",
  handsLabel: "Hands", bothHands: "Both", rightOnly: "Right", leftOnly: "Left", unknown_song: "That song is gone.",
  theme: "Theme", night: "Night", midnight: "Midnight", hideMenu: "Hide menu", showMenu: "Show menu", leftMark: "L", traditional: "Traditional", confirmDelete: "Delete?", noSongs: "No songs at this grade.",
  wait: "Wait", tempoMode: "Tempo", speed: "Speed", metronome: "Metronome", start: "Start", stop: "Stop",
  pause: "Pause", resume: "Resume", back: "Songs", bar: "Bar", of: "of", loop: "Looping", endLoop: "End loop",
  waitHelp: "The song stops until you play the right note.", tempoHelp: "The song keeps going; play each note as it crosses the line.",
  tips: "Tips", tipsIdle: "When you finish, the bar and note to repeat show up here.", playing: "Follow the white line.",
  score: "Score", hit: "On time", early: "Early", late: "Late", missed: "Missed", extra: "Extra keys",
  again: "Again", clean: "Clean take.", noTip: "No clear pattern. Repeat at a slightly lower speed.",
  shifted: "Played {n} octave(s) {dir} to fit your keyboard.", up: "higher", down: "lower",
  autoNotes: "{n} note(s) do not fit; the app plays them.",
  lessons: "Lessons", done: "Done", listen: "Listen", restart: "Start over", next: "Next lesson",
  lessonDone: "Lesson complete.", step: "Step", notQuite: "Not that one. Find the marked key.",
  importHelp: "Choose a .mid file. It stays on your computer.", choose: "Choose file", name: "Name",
  rightHand: "Right hand (you play it)", leftHand: "Left hand", none: "None", add: "Add to songs",
  added: "“{name}” was added to your songs.", addedHelp: "Saved on your computer. You will find it under Songs.", track: "Track", notes: "notes",
  language: "Language", noteNames: "Note names", keyboard: "Keyboard size", lowest: "Lowest note",
  volume: "Volume", midiPort: "MIDI port", noPorts: "No port detected. Connect the keyboard over USB.",
  pcHelp: "Computer keyboard: the Z row is the low octave, the Q row the high one. ← → shift octave.",
  padsHelp: "Arturia MiniLab 3: use the “Minilab3 MIDI” port. Pads do not count as keys.",
  preview: "Browser preview: no sound or MIDI.",
  audioError: "Could not open the audio output", errorLabel: "Something failed",
  invalid: "That file is not a valid MIDI file.", too_large: "The file is over 5 MB.", too_many_notes: "The file has too many notes.",
  smpte: "This MIDI file uses SMPTE timing, not supported yet.", no_notes: "It has no playable notes (drums are ignored).",
  save_failed: "Could not save to disk.",
};

export const DICT: Record<Lang, Record<Key, string>> = { es, en };

export function translate(lang: Lang, key: string, vars: Record<string, string | number> = {}): string {
  const text = DICT[lang][key as Key] ?? `${DICT[lang].errorLabel}: ${key}`;
  return text.replace(/\{(\w+)\}/g, (_, v) => String(vars[v] ?? ""));
}

export interface Advice {
  text: string;
  action: string;
  apply: { bar: number } | { speed: number } | { mode: "tempo" } | { library: true };
}

/** Convierte un consejo calculado en Rust en frase y acción. */
export function advise(tip: Tip, lang: Lang, naming: Naming, speed: number): Advice {
  const isEs = lang === "es";
  const n = (p: number) => noteName(p, naming);
  const loop = (bar: number) => ({ action: isEs ? `Repetir compás ${bar}` : `Loop bar ${bar}`, apply: { bar } });
  const pct = Math.round(speed * 100);
  switch (tip.kind) {
    case "bar":
      return { text: isEs ? `Compás ${tip.bar}: ${tip.errors} fallos, el que más. Tócalo aparte.` : `Bar ${tip.bar}: ${tip.errors} mistakes, the most. Play it on its own.`, ...loop(tip.bar) };
    case "note": {
      const played = tip.played === null ? "" : isEs ? ` En su lugar sonó ${n(tip.played)}.` : ` You played ${n(tip.played)} instead.`;
      return { text: (isEs ? `${n(tip.pitch)} te costó ${tip.errors} veces (compás ${tip.bar}).` : `${n(tip.pitch)} tripped you ${tip.errors} times (bar ${tip.bar}).`) + played, ...loop(tip.bar) };
    }
    case "timing": {
      const ms = Math.abs(tip.offset_ms);
      const lower = Math.max(50, pct - 15);
      const late = tip.offset_ms > 0;
      const text = isEs
        ? `Tocas unos ${ms} ms ${late ? "tarde" : "antes de tiempo"}. ${late ? "Mira la nota siguiente, no la que suena." : "Cuenta el pulso y espera a que la nota toque la línea."}`
        : `You play about ${ms} ms ${late ? "late" : "early"}. ${late ? "Look at the next note, not the current one." : "Count the beat and wait for the note to reach the line."}`;
      return { text, action: isEs ? `Bajar a ${lower} %` : `Slow to ${lower}%`, apply: { speed: lower / 100 } };
    }
    case "extra":
      return { text: isEs ? `${tip.count} teclas de más. Apoya los dedos y pulsa solo la nota marcada.` : `${tip.count} extra keys. Rest your fingers and press only the marked note.`, action: isEs ? "Bajar a 60 %" : "Slow to 60%", apply: { speed: 0.6 } };
    case "speed_up":
      return { text: isEs ? `Salió bien a ${pct} %. Sube el ritmo.` : `That worked at ${pct}%. Push the pace.`, action: isEs ? `Probar a ${tip.speed} %` : `Try ${tip.speed}%`, apply: { speed: tip.speed / 100 } };
    case "try_tempo":
      return { text: isEs ? "Ya te sabes las notas. Ahora con el ritmo." : "You know the notes. Now add the rhythm.", action: isEs ? "Modo Tempo" : "Tempo mode", apply: { mode: "tempo" } };
    case "next_grade":
      return { text: isEs ? "Dominada a velocidad completa. Busca una de grado superior." : "Solid at full speed. Try a harder grade.", action: isEs ? "Ver canciones" : "See songs", apply: { library: true } };
  }
}
