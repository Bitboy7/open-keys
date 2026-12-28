<script lang="ts">
  import { onDestroy, untrack } from "svelte";
  import { Check, Play, Volume2 } from "@lucide/svelte";
  import type { Backend } from "../lib/backend";
  import Keyboard from "../lib/Keyboard.svelte";
  import { LESSONS, press, startStep } from "../lib/lessons";
  import { noteColor, noteName } from "../lib/notes";
  import { settings, t } from "../lib/settings.svelte";

  let { backend, done, pressed, showPc, onnote, ondone, onsong }: {
    backend: Backend; done: string[]; pressed: Set<number>; showPc: boolean;
    onnote: (pitch: number, on: boolean) => void; ondone: (id: string) => void; onsong: (id: string) => void;
  } = $props();

  let current = $state(0);
  let stepIndex = $state(0);
  let progress = $state.raw(startStep());
  let finished = $state(false);
  const lesson = $derived(LESSONS[current]);
  const step = $derived(lesson.steps[stepIndex]);
  const targets = $derived(finished ? [] : step.kind === "chord" ? step.pitches : [step.pitches[Math.min(progress.index, step.pitches.length - 1)]]);
  let timers: number[] = [];

  function open(i: number) {
    current = i;
    stepIndex = 0;
    progress = startStep();
    finished = false;
  }

  function listen() {
    timers.forEach(clearTimeout);
    timers = [];
    step.pitches.forEach((p, i) => {
      const at = step.kind === "chord" ? 0 : i * 420;
      timers.push(window.setTimeout(() => void backend.preview(p, true), at));
      timers.push(window.setTimeout(() => void backend.preview(p, false), at + (step.kind === "chord" ? 900 : 360)));
    });
  }

  // El backend no cambia durante la vida de la pantalla.
  const off = untrack(() => backend).on("key", ({ pitch, on }) => {
    if (finished) return;
    progress = press(step, progress, pitch, on);
    if (!progress.complete) return;
    if (stepIndex + 1 < lesson.steps.length) {
      stepIndex += 1;
      progress = startStep();
    } else {
      finished = true;
      ondone(lesson.id);
    }
  });
  onDestroy(() => {
    off();
    timers.forEach(clearTimeout);
  });
</script>

<div class="page">
  <h1>{t("theory")}</h1>
  <div class="split">
    <nav aria-label={t("lessons")}>
      {#each LESSONS as l, i (l.id)}
        <button aria-current={i === current} onclick={() => open(i)}>
          <span>{l.title[settings.lang]}</span>
          {#if done.includes(l.id)}<Check size={18} aria-label={t("done")} />{/if}
        </button>
      {/each}
    </nav>
    <section class="card">
      <h2>{lesson.title[settings.lang]}</h2>
      <p>{lesson.idea[settings.lang]}</p>
      {#if finished}
        <p class="big" role="status">{t("lessonDone")}</p>
        <div class="row">
          <button onclick={() => open(current)}>{t("restart")}</button>
          {#if lesson.song}<button class="primary" onclick={() => onsong(lesson.song!)}><Play size={16} />{t("practice")}</button>{/if}
          {#if current + 1 < LESSONS.length}<button class="primary" onclick={() => open(current + 1)}>{t("next")}</button>{/if}
        </div>
      {:else}
        <p class="muted">{t("step")} {stepIndex + 1} {t("of")} {lesson.steps.length}</p>
        <p class="big">{step.text[settings.lang]}</p>
        <ol>
          {#each step.pitches as p, i}
            {const ok = $derived( step.kind === "chord" ? progress.held.has(p) : i < progress.index)}
            <li class={{ ok }} style:--c={noteColor(p)}>{#if ok}<Check size={16} />{/if}{noteName(p, settings.naming)}</li>
          {/each}
        </ol>
        <p class="error" role="status">{progress.wrong ? t("notQuite") : ""}</p>
        <button onclick={listen} disabled={!backend.native}><Volume2 size={16} />{t("listen")}</button>
      {/if}
    </section>
  </div>
  <Keyboard {pressed} {targets} {showPc} {onnote} />
</div>

<style>
  .page { overflow: hidden; }
  .split { flex: 1; min-height: 0; display: grid; grid-template-columns: 260px minmax(0, 1fr); gap: 14px; }
  nav { display: flex; flex-direction: column; gap: 4px; overflow: auto; padding: 4px 10px 10px 4px; }
  nav button { justify-content: space-between; text-align: left; flex: none; }
  section { overflow: auto; }
  .big { font-size: 1.5rem; font-weight: 700; line-height: 1.25; margin: 4px 0 14px; }
  ol { display: flex; flex-wrap: wrap; gap: 8px; list-style: none; padding: 0; margin: 0 0 8px; }
  li { min-width: 52px; padding: 10px 12px; border-radius: 8px; border: 3px solid var(--c); font-weight: 800; display: flex; justify-content: center; gap: 4px; }
  li.ok { background: var(--c); color: #10132a; }
</style>
