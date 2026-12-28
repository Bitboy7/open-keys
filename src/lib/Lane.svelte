<script lang="ts">
  import { onMount } from "svelte";
  import { noteColor, noteName, staffStep } from "./notes";
  import { settings, t } from "./settings.svelte";
  import type { PlayNote, SessionView } from "./types";

  let { view, notes, position }: { view: SessionView; notes: PlayNote[]; position: () => number } = $props();
  let canvas: HTMLCanvasElement;

  /** Línea de ejecución y píxeles por pulso. */
  const HEAD = 150;
  const BEAT_PX = 96;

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
      const mark = { hit: "✓", early: "‹", late: "›", missed: "✕", pending: "", auto: "" }[n.state];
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

  onMount(() => {
    let id = 0;
    const loop = () => { draw(); id = requestAnimationFrame(loop); };
    loop();
    return () => cancelAnimationFrame(id);
  });
</script>

<canvas bind:this={canvas} aria-hidden="true"></canvas>

<style>
  canvas { display: block; width: 100%; height: 100%; font-family: inherit; }
</style>
