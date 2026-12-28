<script lang="ts">
  import { onMount } from "svelte";

  /** Destellos estelares que suben desde una tecla, con el color de su nota. */
  let canvas: HTMLCanvasElement;
  const MAX = 420;
  /** Distancia del borde inferior del lienzo al origen, sobre el canto de la tecla. */
  const BASE = 16;

  interface Spark { x: number; y: number; vx: number; vy: number; age: number; life: number; size: number; color: string; star: boolean; spin: number }
  interface Flash { x: number; age: number; color: string; width: number }
  let sparks: Spark[] = [];
  let flashes: Flash[] = [];
  let frame = 0;
  let last = 0;
  let still = false;

  /** `left` y `width` van en % del teclado. */
  export function burst(left: number, width: number, color: string) {
    if (still || !canvas) return;
    const w = canvas.clientWidth;
    const x = ((left + width / 2) / 100) * w;
    flashes.push({ x, age: 0, color, width: (width / 100) * w });
    for (let i = 0; i < 22; i++) {
      const angle = -Math.PI / 2 + (Math.random() - 0.5) * 1.7;
      const speed = 70 + Math.random() * 190;
      const star = i % 3 === 0;
      sparks.push({
        x: x + (Math.random() - 0.5) * 14, y: canvas.clientHeight - BASE,
        vx: Math.cos(angle) * speed, vy: Math.sin(angle) * speed,
        age: 0, life: 0.55 + Math.random() * 0.6, size: star ? 4 + Math.random() * 5 : 1 + Math.random() * 2,
        color: i % 5 === 0 ? "#ffffff" : color, star, spin: Math.random() * Math.PI,
      });
    }
    if (sparks.length > MAX) sparks.splice(0, sparks.length - MAX);
    if (!frame) {
      last = performance.now();
      frame = requestAnimationFrame(draw);
    }
  }

  /** Estrella de cuatro puntas. */
  function star(ctx: CanvasRenderingContext2D, x: number, y: number, r: number, turn: number) {
    ctx.beginPath();
    for (let i = 0; i < 8; i++) {
      const a = turn + (i * Math.PI) / 4;
      const d = i % 2 ? r * 0.28 : r;
      ctx.lineTo(x + Math.cos(a) * d, y + Math.sin(a) * d);
    }
    ctx.fill();
  }

  function draw(now: number) {
    const dt = Math.min(0.05, Math.max(0, (now - last) / 1000));
    last = now;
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
    ctx.globalCompositeOperation = "lighter";

    flashes = flashes.filter((f) => (f.age += dt) < 0.35);
    for (const f of flashes) {
      const fade = 1 - f.age / 0.35;
      const r = f.width * (0.7 + f.age * 3);
      const glow = ctx.createRadialGradient(f.x, h - BASE, 0, f.x, h - BASE, r);
      glow.addColorStop(0, f.color);
      glow.addColorStop(1, `${f.color}00`);
      ctx.globalAlpha = fade * 0.8;
      ctx.fillStyle = glow;
      // Solo la mitad superior: no mancha las teclas vecinas.
      ctx.fillRect(f.x - r, h - BASE - r, r * 2, r);
    }

    sparks = sparks.filter((s) => (s.age += dt) < s.life);
    for (const s of sparks) {
      s.vy += 130 * dt;
      s.vx *= 1 - 1.4 * dt;
      s.x += s.vx * dt;
      s.y += s.vy * dt;
      const fade = 1 - s.age / s.life;
      ctx.globalAlpha = fade * (s.star ? 0.75 + 0.25 * Math.sin(s.age * 28 + s.spin) : 1);
      ctx.fillStyle = s.color;
      if (s.star) star(ctx, s.x, s.y, s.size * (0.5 + fade * 0.5), s.spin + s.age * 3);
      else {
        ctx.beginPath();
        ctx.arc(s.x, s.y, s.size * fade + 0.4, 0, Math.PI * 2);
        ctx.fill();
      }
    }
    ctx.globalAlpha = 1;
    frame = sparks.length || flashes.length ? requestAnimationFrame(draw) : 0;
    if (!frame) ctx.clearRect(0, 0, w, h);
  }

  onMount(() => {
    still = matchMedia("(prefers-reduced-motion: reduce)").matches;
    return () => cancelAnimationFrame(frame);
  });
</script>

<canvas bind:this={canvas} aria-hidden="true"></canvas>

<style>
  canvas { position: absolute; left: 0; bottom: calc(100% - 16px); width: 100%; height: 210px; z-index: 3; pointer-events: none; }
</style>
