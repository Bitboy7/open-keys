import type { Lang, Naming, Tip } from "./types";
import { noteName } from "./notes";

const es = {
  artist: "Artista", state: "Estado", allFem: "Todas", playedOnes: "Tocadas", slow: "Lento", medium: "Medio", fast: "Rápido", clearFilters: "Quitar filtros", shownCount: "{n} de {total}",
  search: "Buscar canción", space: "Espacio",
  songs: "Canciones", theory: "Teoría", import: "Importar MIDI", settings: "Ajustes",
  connected: "conectado", noMidi: "Sin teclado MIDI", usePc: "Puedes tocar con el teclado del PC",
  grade: "Grado", allGrades: "Todos", best: "Mejor", new: "Sin tocar", practice: "Practicar", yours: "Importada",
  delete: "Borrar", download: "Descargar", downloading: "Descargando…", inLibrary: "En tu biblioteca",
  downloadHelp: "Piezas de Mutopia Project. Necesitas internet solo para descargar. El grado es orientativo y se refiere a la mano derecha.",
  download_failed: "No se pudo descargar. Revisa tu conexión y vuelve a intentarlo.", license: "Licencia", publicDomain: "Dominio público",
  handsLabel: "Manos", bothHands: "Ambas", rightOnly: "Derecha", leftOnly: "Izquierda", unknown_song: "Esa canción ya no está. Vuelve a Canciones.",
  theme: "Tema", night: "Noche", midnight: "Medianoche", hideMenu: "Ocultar menú", showMenu: "Mostrar menú", leftMark: "izq.", traditional: "Tradicional", confirmDelete: "Sí, borrar", noSongs: "Ninguna canción coincide. Quita algún filtro.",
  wait: "Esperar", tempoMode: "Tempo", speed: "Velocidad", metronome: "Metrónomo", start: "Empezar", stop: "Detener",
  pause: "Pausa", resume: "Continuar", back: "Canciones", bar: "Compás", of: "de", loop: "En bucle", endLoop: "Quitar bucle",
  waitHelp: "Toca la nota marcada; la canción te espera.", tempoHelp: "Toca cada nota cuando cruce la línea.",
  viewLabel: "Vista", horizontal: "Horizontal", falling: "Cascada", tips: "Consejos", hideTips: "Ocultar consejos", tipsIdle: "Al terminar verás aquí qué compás y qué nota repetir.", playing: "Sigue la línea blanca.", listening: "Escucha y observa las teclas marcadas. Después, pulsa Empezar.",
  score: "Puntuación", hit: "A tiempo", early: "Temprano", late: "Tarde", missed: "Falladas", extra: "Teclas de más",
  again: "Otra vez", clean: "Intento limpio.", noTip: "Sin un patrón claro. Repite con la velocidad un poco más baja.",
  shifted: "Se toca {n} octava(s) {dir} para caber en tu teclado.", up: "más arriba", down: "más abajo",
  autoNotes: "La app toca {n} nota(s) de la otra mano.",
  folded: "{n} nota(s) se movieron de octava para caber en tu teclado.",
  piano: "Tipo de piano", piano_grand: "Piano de cola", piano_upright: "Piano vertical", piano_saloon: "Piano antiguo (honky-tonk)", piano_electric: "Piano eléctrico",
  pianoLoading: "Cargando piano…", piano_failed: "No se pudo cargar el piano. Elige otro o reinicia la app.", splitHands: "Separar la pista derecha en el Do central",
  pianoCredits: "Muestras de FreePats. Piano de cola: Zenph Studios (CC BY 3.0); los demás, dominio público (CC0). Fotos: piano de cola de Jsteeber (CC BY 3.0), DX7 de Niels Heidenreich y colaboradores (CC BY-SA 2.0), ambas en Wikimedia Commons; las otras, FreePats (CC0).",
  lessons: "Lecciones", done: "Completada", listen: "Escuchar", restart: "Empezar de nuevo", next: "Siguiente lección",
  lessonDone: "Lección completada.", step: "Paso", notQuite: "Esa no. Busca la tecla marcada.",
  importHelp: "Elige un archivo .mid. Se queda en tu computadora.", choose: "Elegir archivo", name: "Nombre",
  parts: "Pistas: {n} de {total}", partsHelp: "Marca las que quieras importar y elige qué mano toca cada una.", selectAll: "Todas", selectNone: "Ninguna", channel: "Canal", handFor: "Mano para",
  assign_right: "Mano derecha", assign_left: "Mano izquierda", assign_split: "Repartir en dos manos", repeat: "Repetir al escuchar", timeline: "Posición en la canción",
  gm_0: "Piano", gm_1: "Percusión cromática", gm_2: "Órgano", gm_3: "Guitarra", gm_4: "Bajo", gm_5: "Cuerdas", gm_6: "Conjunto", gm_7: "Metales", gm_8: "Lengüetas", gm_9: "Vientos", gm_10: "Sintetizador solista", gm_11: "Colchón de sintetizador", gm_12: "Efectos", gm_13: "Étnico", gm_14: "Percusivo", gm_15: "Efectos de sonido",
  add: "Añadir a canciones",
  added: "«{name}» se añadió a tus canciones.", addedHelp: "Se guardó en tu computadora. La encuentras en Canciones.", track: "Pista", notes: "notas",
  general: "General", keyboardSection: "Teclado", sound: "Sonido",
  language: "Idioma", noteNames: "Nombres de las notas", keyboard: "Tamaño del teclado", lowest: "Nota más grave",
  volume: "Volumen", midiPort: "Puerto MIDI", noPorts: "No se detecta ningún puerto. Conecta el teclado por USB.",
  pcHelp: "Teclado del PC: la fila Z es la octava grave y la fila Q la aguda. Flechas ← → cambian de octava.",
  padsHelp: "Arturia MiniLab 3: usa el puerto «Minilab3 MIDI». Los pads no cuentan como teclas.",
  preview: "Vista previa en navegador: sin sonido ni MIDI.",
  audioError: "No se pudo abrir la salida de audio", errorLabel: "Algo falló",
  invalid: "No se pudo leer el archivo. Elige un .mid válido.", too_large: "El archivo pasa de 5 MB. Elige uno más pequeño.", too_many_notes: "El archivo tiene demasiadas notas. Elige uno más corto.",
  smpte: "Este MIDI usa tiempo SMPTE, que aún no se admite.", no_notes: "No tiene notas tocables (la percusión se ignora).",
  save_failed: "No se pudo guardar. Vuelve a intentarlo.",
};
export type Key = keyof typeof es;

const en: Record<Key, string> = {
  artist: "Artist", state: "Status", allFem: "All", playedOnes: "Played", slow: "Slow", medium: "Medium", fast: "Fast", clearFilters: "Clear filters", shownCount: "{n} of {total}",
  search: "Search songs", space: "Space",
  songs: "Songs", theory: "Theory", import: "Import MIDI", settings: "Settings",
  connected: "connected", noMidi: "No MIDI keyboard", usePc: "You can play with the computer keyboard",
  grade: "Grade", allGrades: "All", best: "Best", new: "Not played", practice: "Practise", yours: "Imported",
  delete: "Delete", download: "Download", downloading: "Downloading…", inLibrary: "In your library",
  downloadHelp: "Pieces from the Mutopia Project. You only need internet to download. Grades are approximate and refer to the right hand.",
  download_failed: "Could not download. Check your connection and try again.", license: "Licence", publicDomain: "Public domain",
  handsLabel: "Hands", bothHands: "Both", rightOnly: "Right", leftOnly: "Left", unknown_song: "That song is gone. Go back to Songs.",
  theme: "Theme", night: "Night", midnight: "Midnight", hideMenu: "Hide menu", showMenu: "Show menu", leftMark: "L", traditional: "Traditional", confirmDelete: "Yes, delete", noSongs: "No songs match. Remove a filter.",
  wait: "Wait", tempoMode: "Tempo", speed: "Speed", metronome: "Metronome", start: "Start", stop: "Stop",
  pause: "Pause", resume: "Resume", back: "Songs", bar: "Bar", of: "of", loop: "Looping", endLoop: "End loop",
  waitHelp: "Play the marked note; the song waits for you.", tempoHelp: "Play each note as it crosses the line.",
  viewLabel: "View", horizontal: "Horizontal", falling: "Falling", tips: "Tips", hideTips: "Hide tips", tipsIdle: "When you finish, the bar and note to repeat show up here.", playing: "Follow the white line.", listening: "Listen and watch the marked keys. Then press Start.",
  score: "Score", hit: "On time", early: "Early", late: "Late", missed: "Missed", extra: "Extra keys",
  again: "Again", clean: "Clean take.", noTip: "No clear pattern. Repeat at a slightly lower speed.",
  shifted: "Played {n} octave(s) {dir} to fit your keyboard.", up: "higher", down: "lower",
  autoNotes: "The app plays {n} note(s) of the other hand.",
  folded: "{n} note(s) moved by an octave to fit your keyboard.",
  piano: "Piano type", piano_grand: "Grand piano", piano_upright: "Upright piano", piano_saloon: "Old piano (honky-tonk)", piano_electric: "Electric piano",
  pianoLoading: "Loading piano…", piano_failed: "Could not load the piano. Choose another or restart the app.", splitHands: "Split the right-hand track at middle C",
  pianoCredits: "Samples from FreePats. Grand piano: Zenph Studios (CC BY 3.0); the others are public domain (CC0). Photos: grand piano by Jsteeber (CC BY 3.0), DX7 by Niels Heidenreich and others (CC BY-SA 2.0), both on Wikimedia Commons; the rest from FreePats (CC0).",
  lessons: "Lessons", done: "Done", listen: "Listen", restart: "Start over", next: "Next lesson",
  lessonDone: "Lesson complete.", step: "Step", notQuite: "Not that one. Find the marked key.",
  importHelp: "Choose a .mid file. It stays on your computer.", choose: "Choose file", name: "Name",
  parts: "Tracks: {n} of {total}", partsHelp: "Tick the ones to import and choose which hand plays each.", selectAll: "All", selectNone: "None", channel: "Channel", handFor: "Hand for",
  assign_right: "Right hand", assign_left: "Left hand", assign_split: "Split between hands", repeat: "Repeat while listening", timeline: "Position in the song",
  gm_0: "Piano", gm_1: "Chromatic percussion", gm_2: "Organ", gm_3: "Guitar", gm_4: "Bass", gm_5: "Strings", gm_6: "Ensemble", gm_7: "Brass", gm_8: "Reed", gm_9: "Pipe", gm_10: "Synth lead", gm_11: "Synth pad", gm_12: "Synth effects", gm_13: "Ethnic", gm_14: "Percussive", gm_15: "Sound effects",
  add: "Add to songs",
  added: "“{name}” was added to your songs.", addedHelp: "Saved on your computer. You will find it under Songs.", track: "Track", notes: "notes",
  general: "General", keyboardSection: "Keyboard", sound: "Sound",
  language: "Language", noteNames: "Note names", keyboard: "Keyboard size", lowest: "Lowest note",
  volume: "Volume", midiPort: "MIDI port", noPorts: "No port detected. Connect the keyboard over USB.",
  pcHelp: "Computer keyboard: the Z row is the low octave, the Q row the high one. ← → shift octave.",
  padsHelp: "Arturia MiniLab 3: use the “Minilab3 MIDI” port. Pads do not count as keys.",
  preview: "Browser preview: no sound or MIDI.",
  audioError: "Could not open the audio output", errorLabel: "Something failed",
  invalid: "Could not read the file. Choose a valid .mid.", too_large: "The file is over 5 MB. Choose a smaller one.", too_many_notes: "The file has too many notes. Choose a shorter one.",
  smpte: "This MIDI file uses SMPTE timing, not supported yet.", no_notes: "It has no playable notes (drums are ignored).",
  save_failed: "Could not save. Try again.",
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
