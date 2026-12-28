<script lang="ts">
  import { untrack } from "svelte";
  import { isBlack, keyBox, noteColor, noteName, pcLabel } from "./notes";
  import { settings } from "./settings.svelte";
  import Sparks from "./Sparks.svelte";

  let { pressed, targets = [], showPc, onnote }: {
    pressed: Set<number>;
    targets?: number[];
    showPc: boolean;
    onnote: (pitch: number, on: boolean) => void;
  } = $props();

  let sparks: Sparks;
  let before = new Set<number>();

  export function burst(pitch: number) {
    const box = keyBox(pitch, settings.low, settings.keys);
    if (box) sparks.burst(box.left, box.width, noteColor(pitch));
  }

  // Cada tecla recién pulsada (MIDI, PC o ratón) suelta su destello.
  $effect(() => {
    const now = pressed;
    untrack(() => now.forEach((p) => { if (!before.has(p)) burst(p); }));
    before = now;
  });

  const pitches = $derived(Array.from({ length: settings.keys }, (_, i) => settings.low + i));
</script>

<div class="kb">
  <Sparks bind:this={sparks} />
  {#each pitches as p (p)}
    <button
      class={{ black: isBlack(p), down: pressed.has(p), target: targets.includes(p) }}
      style:left="{keyBox(p, settings.low, settings.keys)!.left}%"
      style:width="{keyBox(p, settings.low, settings.keys)!.width}%"
      style:--c={noteColor(p)}
      tabindex="-1"
      aria-label={noteName(p, settings.naming)}
      onpointerdown={(e) => { e.preventDefault(); onnote(p, true); }}
      onpointerup={() => onnote(p, false)}
      onpointerleave={(e) => e.buttons && onnote(p, false)}
    >
      {#if showPc}<small>{pcLabel(p, settings.pcBase)}</small>{/if}
      <span>{noteName(p, settings.naming)}</span>
    </button>
  {/each}
</div>

<style>
  .kb { position: relative; height: clamp(120px, 21vh, 180px); flex: none; }
  button {
    position: absolute; top: 0; height: 100%; padding: 0 0 6px; border-radius: 0 0 8px 8px;
    border: 1px solid var(--bg); background: #e8eaf4; color: #10132a;
    display: flex; flex-direction: column; justify-content: flex-end; align-items: center; gap: 4px;
    box-shadow: inset 0 -10px 0 var(--c); touch-action: none; font-size: 0.8rem;
  }
  button.black { height: 60%; z-index: 1; background: #191d38; color: var(--ink); font-size: 0.65rem; box-shadow: inset 0 -6px 0 var(--c); }
  button:hover:not(:disabled) { border-color: var(--bg); }
  button.down { background: var(--c); color: #10132a; }
  button.target::after {
    content: ""; position: absolute; top: 56%; width: 18px; height: 18px; border-radius: 50%;
    background: var(--c); border: 3px solid #10132a; box-shadow: 0 0 0 3px #fff;
  }
  button.black.target::after { top: 30%; width: 12px; height: 12px; }
  small { opacity: 0.65; font-size: 0.7rem; }
  span { margin-bottom: 8px; font-weight: 700; }
</style>
