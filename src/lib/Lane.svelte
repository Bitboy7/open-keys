<script lang="ts">
  import { onMount } from "svelte";
  import { isBlack, keyBox, noteColor, noteName, staffStep } from "./notes";
  import { settings, t } from "./settings.svelte";
  import type { PlayNote, SessionView } from "./types";

  let { view, notes, position, vertical = false, onscrub, onseek }: {
    view: SessionView; notes: PlayNote[]; position: () => number; vertical?: boolean;
    onscrub: (ms: number) => void; onseek: (ms: number) => void;
  } = $props();
  let canvas: HTMLCanvasElement;

  /** Línea de ejecución y píxeles por pulso. */
  const HEAD = 150;
  const BEAT_PX = 96;
  const MARKS = { hit: "✓", early: "‹", late: "›", missed: "✕", pending: "", auto: "" };

  function draw() {
    const ctx = canvas.getContext("2d")!;
    const dpr = window.devicePixelRatio || 1;
    const w = canvas.clientWidth;
    const h = canvas.clientHeight;
    if (canvas.width !== Math.round(w * dpr) || canvas.height !== Math.round(h * dpr)) {
      canvas.width = Math.round(w * dpr);
      canvas.height = Math.round(h * dpr);
    }
    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, w, h);
    const pos = position();
    if (vertical) return fall(ctx, w, h, pos);
    const x = (ms: number) => HEAD + ((ms - pos) / view.beat_ms) * BEAT_PX;
    const steps = notes.map((n) => staffStep(n.pitch));
    const top = Math.max(...steps) + 1;
    const bottom = Math.min(...steps) - 1;
    const row = Math.min(64, (h - 40) / Math.max(1, top - bottom));
    const pad = (h - (top - bottom) * row) / 2;
    const y = (pitch: number) => pad + (top - staffStep(pitch)) * row;
    const font = getComputedStyle(canvas).fontFamily;

    // Compases y pulsos.
    const first = Math.floor((pos - (HEAD / BEAT_PX) * view.beat_ms) / view.beat_ms);
    for (let b = first; x(b * view.beat_ms) < w; b++) {
      const bar = b % view.beats === 0;
      ctx.fillStyle = bar ? "#4a5390" : "#262c50";
      ctx.fillRect(x(b * view.beat_ms), 0, bar ? 2 : 1, h);
      if (bar && b >= 0 && b * view.beat_ms < view.end_ms) {
        ctx.fillStyle = "#a9afd4";
        ctx.font = `600 12px ${font}`;
        ctx.textAlign = "left";
        ctx.fillText(String(b / view.beats + 1), x(b * view.beat_ms) + 6, 14);
      }
    }

    const nextStart = notes.find((n) => n.state === "pending")?.start_ms;
    const size = Math.max(18, Math.min(42, row * 1.5));
    for (const n of notes) {
      const left = x(n.start_ms);
      const width = Math.max(size, (n.dur_ms / view.beat_ms) * BEAT_PX - 4);
      if (left > w || left + width < 0) continue;
      const cy = y(n.pitch);
      const color = noteColor(n.pitch);
      ctx.beginPath();
      ctx.roundRect(left, cy - size / 2, width, size, 8);
      ctx.lineWidth = 2;
      ctx.setLineDash(n.state === "missed" ? [5, 4] : []);
      if (n.state === "missed" || n.state === "auto") {
        ctx.strokeStyle = n.state === "missed" ? "#ff8587" : color;
        ctx.stroke();
      } else {
        ctx.fillStyle = color;
        ctx.fill();
      }
      ctx.setLineDash([]);
      // Anillo blanco: la que toca ahora.
      if (n.state === "pending" && n.start_ms === nextStart) {
        ctx.beginPath();
        ctx.roundRect(left - 4, cy - size / 2 - 4, width + 8, size + 8, 11);
        ctx.strokeStyle = "#fff";
        ctx.lineWidth = 3;
        ctx.stroke();
      }
      // El estado se distingue por forma además de color.
      const mark = MARKS[n.state];
      ctx.fillStyle = n.state === "missed" ? "#ff8587" : n.state === "auto" ? color : "#10132a";
      ctx.font = `700 ${Math.round(size * 0.45)}px ${font}`;
      ctx.textAlign = "left";
      ctx.textBaseline = "middle";
      ctx.fillText(`${mark}${mark ? " " : ""}${noteName(n.pitch, settings.naming)}${n.hand === "left" ? ` ·${t("leftMark")}` : ""}`, left + 6, cy + 1);
      ctx.textBaseline = "alphabetic";
    }
    ctx.fillStyle = "#fff";
    ctx.fillRect(HEAD - 2, 0, 3, h);
  }

  /** Cascada: cada nota cae sobre su tecla y suena al tocar el borde inferior. */
  function fall(ctx: CanvasRenderingContext2D, w: number, h: number, pos: number) {
    const font = getComputedStyle(canvas).fontFamily;
    const line = h - 3;
    const y = (ms: number) => line - ((ms - pos) / view.beat_ms) * BEAT_PX;
    // Guías de tecla: una columna por cada Do y Fa.
    for (let p = settings.low; p < settings.low + settings.keys; p++) {
      if (p % 12 !== 0 && p % 12 !== 5) continue;
      ctx.fillStyle = p % 12 === 0 ? "#4a5390" : "#262c50";
      ctx.fillRect((keyBox(p, settings.low, settings.keys)!.left / 100) * w, 0, 1, h);
    }
    const first = Math.floor(pos / view.beat_ms);
    for (let b = first; y(b * view.beat_ms) > 0; b++) {
      const bar = b % view.beats === 0;
      ctx.fillStyle = bar ? "#4a5390" : "#262c50";
      ctx.fillRect(0, y(b * view.beat_ms), w, bar ? 2 : 1);
      if (bar && b >= 0 && b * view.beat_ms < view.end_ms) {
        ctx.fillStyle = "#a9afd4";
        ctx.font = `600 12px ${font}`;
        ctx.textAlign = "left";
        ctx.fillText(String(b / view.beats + 1), 6, y(b * view.beat_ms) - 5);
      }
    }
    const nextStart = notes.find((n) => n.state === "pending")?.start_ms;
    // Las negras van encima, como en el teclado.
    for (const n of [...notes].sort((a, b) => Number(isBlack(a.pitch)) - Number(isBlack(b.pitch)))) {
      const box = keyBox(n.pitch, settings.low, settings.keys);
      if (!box) continue;
      const height = Math.max(22, (n.dur_ms / view.beat_ms) * BEAT_PX - 4);
      const bottom = y(n.start_ms);
      if (bottom < 0 || bottom - height > h) continue;
      const left = (box.left / 100) * w + 2;
      const width = (box.width / 100) * w - 4;
      const color = noteColor(n.pitch);
      ctx.beginPath();
      ctx.roundRect(left, bottom - height, width, height, 6);
      ctx.lineWidth = 2;
      ctx.setLineDash(n.state === "missed" ? [5, 4] : []);
      if (n.state === "missed" || n.state === "auto") {
        ctx.fillStyle = "#0c0f22";
        ctx.fill();
        ctx.strokeStyle = n.state === "missed" ? "#ff8587" : color;
        ctx.stroke();
      } else {
        ctx.fillStyle = color;
        ctx.fill();
      }
      ctx.setLineDash([]);
      if (n.state === "pending" && n.start_ms === nextStart) {
        ctx.beginPath();
        ctx.roundRect(left - 3, bottom - height - 3, width + 6, height + 6, 9);
        ctx.strokeStyle = "#fff";
        ctx.lineWidth = 3;
        ctx.stroke();
      }
      ctx.fillStyle = n.state === "missed" ? "#ff8587" : n.state === "auto" ? color : "#10132a";
      ctx.font = `700 ${Math.round(Math.max(9, Math.min(15, width * 0.38)))}px ${font}`;
      ctx.textAlign = "center";
      const x = left + width / 2;
      ctx.fillText(noteName(n.pitch, settings.naming), x, bottom - 6, width);
      const extra = [MARKS[n.state], n.hand === "left" ? t("leftMark") : ""].filter(Boolean).join(" ");
      if (extra && height >= 36) ctx.fillText(extra, x, bottom - 22, width);
    }
    ctx.fillStyle = "#fff";
    ctx.fillRect(0, line, w, 3);
  }

  /** Arrastrar mueve la pista como si se empujara; un clic lleva ese punto a la línea. */
  let drag: { at: number; pos: number; moved: boolean } | null = null;
  const axis = (e: PointerEvent) => (vertical ? e.offsetY : e.offsetX);
  const target = (e: PointerEvent, d: NonNullable<typeof drag>) =>
    d.pos + ((vertical ? 1 : -1) * (axis(e) - d.at) / BEAT_PX) * view.beat_ms;

  function down(e: PointerEvent) {
    drag = { at: axis(e), pos: position(), moved: false };
    canvas.setPointerCapture(e.pointerId);
  }
  function move(e: PointerEvent) {
    if (!drag) return;
    drag.moved ||= Math.abs(axis(e) - drag.at) > 4;
    if (drag.moved) onscrub(target(e, drag));
  }
  function up(e: PointerEvent) {
    if (!drag) return;
    const clicked = vertical ? canvas.clientHeight - 3 - e.offsetY : e.offsetX - HEAD;
    onseek(drag.moved ? target(e, drag) : drag.pos + (clicked / BEAT_PX) * view.beat_ms);
    drag = null;
  }

  onMount(() => {
    let id = 0;
    const loop = () => { draw(); id = requestAnimationFrame(loop); };
    loop();
    return () => cancelAnimationFrame(id);
  });
</script>

<canvas bind:this={canvas} aria-hidden="true" onpointerdown={down} onpointermove={move} onpointerup={up} onpointercancel={() => (drag = null)}></canvas>

<style>
  canvas { display: block; width: 100%; height: 100%; font-family: inherit; cursor: grab; touch-action: none; }
  canvas:active { cursor: grabbing; }
</style>
