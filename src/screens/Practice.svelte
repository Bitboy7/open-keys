<script lang="ts">
  import { onDestroy, onMount, untrack } from "svelte";
  import { ArrowLeft, Headphones, Lightbulb, X, PanelLeftClose, PanelLeftOpen, Pause, Play, Square, Star } from "@lucide/svelte";
  import type { Backend } from "../lib/backend";
  import Keyboard from "../lib/Keyboard.svelte";
  import Lane from "../lib/Lane.svelte";
  import { advise, type Advice } from "../lib/i18n";
  import { persist, settings, t } from "../lib/settings.svelte";
  import type { Hands, Mode, PlayNote, Report, SessionView, Song } from "../lib/types";

  let { backend, song, credit, pressed, showPc, onback, onnote }: {
    backend: Backend; song: Song; credit?: string; pressed: Set<number>; showPc: boolean;
    onback: () => void; onnote: (pitch: number, on: boolean) => void;
  } = $props();

  let mode = $state<Mode>("wait");
  let speed = $state(0.8);
  const twoHands = $derived(song.notes.some((n) => n.hand === "left"));
  // Las piezas descargadas casi nunca caben a dos manos: se empieza por la derecha.
  let hands = $state<Hands>(untrack(() => (song.id.startsWith("mutopia-") ? "right" : "both")));
  let bars = $state<[number, number] | null>(null);
  let view = $state.raw<SessionView | null>(null);
  let notes = $state.raw<PlayNote[]>([]);
  let report = $state.raw<Report | null>(null);
  let playing = $state(false);
  let paused = $state(false);
  let listening = $state(false);
  /** Teclas que está tocando la app al escuchar. */
  let sounding = $state.raw<number[]>([]);
  let error = $state("");
  let bar = $state(1);
  let frame = { pos: 0, at: 0, waiting: false };

  const totalBars = $derived(Math.max(1, ...song.notes.map((n) => Math.floor(n.start / song.beats + 1e-6) + 1)));
  const targets = $derived.by(() => {
    const first = playing ? notes.find((n) => n.state === "pending") : undefined;
    return first ? notes.filter((n) => n.state === "pending" && n.start_ms - first.start_ms <= 30).map((n) => n.pitch) : [];
  });
  const advice = $derived(report?.tips.map((tip) => advise(tip, settings.lang, settings.naming, speed)) ?? []);
  const autoCount = $derived(notes.filter((n) => n.state === "auto").length);

  /** Posición suavizada entre los avisos del reloj de Rust. */
  function position() {
    if (!playing || paused || frame.waiting) return frame.pos;
    return frame.pos + Math.min(50, performance.now() - frame.at);
  }

  /** Tras el intento, la pista vuelve al compás a repetir (o al inicio) con sus marcas. */
  function review(r: Report) {
    if (!view) return;
    const tip = r.tips.find((x) => "bar" in x);
    bar = tip && "bar" in tip ? tip.bar : (notes[0]?.bar ?? 1);
    frame = { pos: Math.max(view.start_ms, (bar - 1) * song.beats * view.beat_ms), at: 0, waiting: false };
  }

  function load(v: SessionView) {
    view = v;
    notes = v.notes;
    frame = { pos: v.pos_ms, at: performance.now(), waiting: false };
    bar = 1;
  }

  async function prepare(run: boolean, listen = false) {
    listening = listen;
    sounding = [];
    report = null;
    error = "";
    paused = false;
    try {
      load(await backend.start(song.id, { listen, mode: listen ? "tempo" : mode, speed, low: settings.low, high: settings.low + settings.keys - 1, bars: bars && [...bars], hands }, !listen && settings.metronome));
      playing = run;
      // Antes de empezar, la primera nota espera en la línea, sin cuenta atrás.
      if (!run) {
        await backend.stop();
        frame.pos = view!.start_ms;
      }
    } catch (e) {
      error = t(String(e));
    }
  }

  async function stop() {
    await backend.stop();
    playing = false;
    await prepare(false);
  }

  async function togglePause() {
    paused = !paused;
    await backend.pause(paused);
    frame.at = performance.now();
  }

  function apply(a: Advice["apply"]) {
    if ("library" in a) return onback();
    if ("bar" in a) bars = [a.bar, a.bar];
    if ("speed" in a) speed = a.speed;
    if ("mode" in a) mode = a.mode;
    void prepare(true);
  }

  function change(next: () => void) {
    next();
    void prepare(false);
  }

  function showTips(show: boolean) {
    settings.hideTips = !show;
    persist();
  }

  const offs: (() => void)[] = [];
  onMount(() => {
    offs.push(backend.on("frame", (f) => {
      if (!playing) return;
      frame = { pos: f.pos_ms, at: performance.now(), waiting: f.waiting };
      if (f.notes) notes = f.notes;
      if (listening) sounding = notes.filter((n) => f.pos_ms >= n.start_ms && f.pos_ms < n.start_ms + n.dur_ms).map((n) => n.pitch);
      bar = Math.max(1, Math.min(totalBars, Math.floor(f.pos_ms / ((view?.beat_ms ?? 1) * song.beats)) + 1));
    }));
    offs.push(backend.on("done", (d) => {
      if (listening) {
        playing = false;
        return void prepare(false);
      }
      report = d.report;
      if (d.again) load(d.again);
      else {
        playing = false;
        review(d.report);
      }
    }));
  });
  $effect(() => {
    // Recalcula la vista si cambia el teclado.
    void settings.low;
    void settings.keys;
    untrack(() => !playing && void prepare(false));
  });
  onDestroy(() => {
    offs.forEach((off) => off());
    void backend.stop();
  });
</script>

<div class="page">
  <header class="row">
    <button aria-pressed={settings.hideNav} aria-label={t(settings.hideNav ? "showMenu" : "hideMenu")} title={t(settings.hideNav ? "showMenu" : "hideMenu")}
      onclick={() => { settings.hideNav = !settings.hideNav; persist(); }}>
      {#if settings.hideNav}<PanelLeftOpen size={18} />{:else}<PanelLeftClose size={18} />{/if}
    </button>
    <button onclick={onback}><ArrowLeft size={18} />{t("back")}</button>
    <div>
      <h1>{song.title[settings.lang]}</h1>
      <span class="muted">{t("grade")} {song.grade} · {t("bar")} {bar} {t("of")} {totalBars}{#if credit} · Mutopia · {credit === "Public Domain" ? t("publicDomain") : credit}{/if}</span>
    </div>
  </header>

  <div class="row">
    <div class="seg" role="group">
      <button aria-pressed={mode === "wait"} disabled={playing} onclick={() => change(() => (mode = "wait"))}>{t("wait")}</button>
      <button aria-pressed={mode === "tempo"} disabled={playing} onclick={() => change(() => (mode = "tempo"))}>{t("tempoMode")}</button>
    </div>
    <div class="seg" role="group" aria-label={t("viewLabel")}>
      {#each [[false, "horizontal"], [true, "falling"]] as const as [value, label]}
        <button aria-pressed={settings.vertical === value} onclick={() => { settings.vertical = value; persist(); }}>{t(label)}</button>
      {/each}
    </div>
    {#if twoHands}
      <div class="seg" role="group" aria-label={t("handsLabel")}>
        {#each [["both", "bothHands"], ["right", "rightOnly"], ["left", "leftOnly"]] as const as [id, label]}
          <button aria-pressed={hands === id} disabled={playing} onclick={() => change(() => (hands = id))}>{t(label)}</button>
        {/each}
      </div>
    {/if}
    <label class="row">{t("speed")}
      <input type="range" min="0.5" max="1" step="0.05" value={speed} disabled={playing} onchange={(e) => change(() => (speed = +e.currentTarget.value))} />
      <output>{Math.round(speed * 100)} %</output>
    </label>
    <label class="row"><input type="checkbox" bind:checked={settings.metronome} disabled={playing} onchange={persist} />{t("metronome")}</label>
    {#if bars}
      <button onclick={() => { bars = null; void stop(); }}>{t("loop")} {bars[0]} · {t("endLoop")}</button>
    {/if}
    <span style="margin-left:auto" class="row">
      {#if playing}
        <button class="pause" onclick={togglePause}>{#if paused}<Play size={18} />{t("resume")}{:else}<Pause size={18} />{t("pause")}{/if}</button>
        <button class="stop" onclick={stop}><Square size={18} />{t("stop")}</button>
      {:else}
        <button onclick={() => prepare(true, true)}><Headphones size={18} />{t("listen")}</button>
        <button class="go" onclick={() => prepare(true)}><Play size={18} />{report ? t("again") : t("start")}</button>
      {/if}
    </span>
  </div>

  {#if error}<p class="error" role="alert">{error}</p>{/if}

  <div class={["stage", { falling: settings.vertical }]}>
    <section class="card lane" aria-label={song.title[settings.lang]}>
      {#if view && notes.length}<Lane {view} {notes} {position} vertical={settings.vertical} />{/if}
    </section>
    {#if settings.hideTips}
      <button class="show-tips" onclick={() => showTips(true)}><Lightbulb size={16} />{t("tips")}{#if report} · {report.score} %{/if}</button>
    {/if}
    <aside class="card" aria-live="polite" hidden={settings.hideTips}>
      <button class="close" aria-label={t("hideTips")} title={t("hideTips")} onclick={() => showTips(false)}><X size={16} /></button>
      {#if report}
        <div class="score"><strong>{report.score} %</strong>
          <span aria-label="{report.stars}/3">{#each [1, 2, 3] as i}<Star size={24} fill={i <= report.stars ? "currentColor" : "none"} />{/each}</span>
        </div>
        <dl>
          <dt>✓ {t("hit")}</dt><dd>{report.hit}</dd>
          <dt>‹ {t("early")}</dt><dd>{report.early}</dd>
          <dt>› {t("late")}</dt><dd>{report.late}</dd>
          <dt>✕ {t("missed")}</dt><dd>{report.missed}</dd>
          <dt>{t("extra")}</dt><dd>{report.extra}</dd>
        </dl>
        <h2>{t("tips")}</h2>
        {#each advice as a}
          <div class="tip"><p>{a.text}</p><button class="primary" onclick={() => apply(a.apply)}>{a.action}</button></div>
        {:else}
          <p>{report.score >= 80 ? t("clean") : t("noTip")}</p>
        {/each}
      {:else}
        <h2>{t("tips")}</h2>
        <p class="muted">{listening ? t("listening") : playing ? t("playing") : t("tipsIdle")}</p>
        {#if !listening}<p>{mode === "wait" ? t("waitHelp") : t("tempoHelp")}</p>{/if}
        {#if view?.shift}<p class="muted">{t("shifted", { n: Math.abs(view.shift) / 12, dir: t(view.shift > 0 ? "up" : "down") })}</p>{/if}
        {#if view?.folded}<p class="muted">{t("folded", { n: view.folded })}</p>{/if}
        {#if autoCount && !listening}<p class="muted">{t("autoNotes", { n: autoCount })}</p>{/if}
      {/if}
    </aside>
  </div>

  <Keyboard {pressed} targets={listening ? sounding : targets} {showPc} {onnote} />
</div>

<style>
  .page { gap: 14px; overflow: hidden; }
  h1 { font-size: 1.6rem; }
  .stage { flex: 1; min-height: 0; position: relative; display: grid; grid-template: minmax(0, 1fr) / minmax(0, 1fr); }
  /* En cascada la línea queda pegada al teclado. */
  .stage.falling { margin-bottom: -12px; }
  .falling .lane { border-radius: 16px 16px 0 0; border-bottom: 0; }
  .lane { padding: 0; overflow: hidden; min-height: 0; background: var(--lane); -webkit-backdrop-filter: none; backdrop-filter: none; }
  /* Flota sobre la pista y mide lo que su texto; solo se desplaza si no cabe. */
  aside { position: absolute; top: 10px; right: 10px; width: min(280px, calc(100% - 20px)); max-height: calc(100% - 20px); overflow: auto; padding: 14px 16px; background: var(--panel); }
  aside :global(p:last-child) { margin-bottom: 0; }
  aside h2, .score { padding-right: 34px; }
  .close { position: absolute; top: 8px; right: 8px; padding: 6px; }
  .show-tips { position: absolute; top: 10px; right: 10px; background: var(--panel); }
  .score { display: flex; align-items: center; justify-content: space-between; margin-bottom: 8px; }
  .score strong { font-size: 2.2rem; font-variant-numeric: tabular-nums; }
  dl { display: grid; grid-template-columns: 1fr auto; gap: 2px 12px; margin: 0 0 16px; font-variant-numeric: tabular-nums; }
  dd { margin: 0; text-align: right; font-weight: 700; }
  .tip { border-top: 1px solid var(--line); padding: 12px 0; }
  output { min-width: 4ch; font-variant-numeric: tabular-nums; }
</style>
