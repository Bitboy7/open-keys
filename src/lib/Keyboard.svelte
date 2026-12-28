<script lang="ts">
  import { isBlack, noteColor, noteName, pcLabel } from "./notes";
  import { settings } from "./settings.svelte";

  let { pressed, targets = [], showPc, onnote }: {
    pressed: Set<number>;
    targets?: number[];
    showPc: boolean;
    onnote: (pitch: number, on: boolean) => void;
  } = $props();

  const pitches = $derived(Array.from({ length: settings.keys }, (_, i) => settings.low + i));
  const whites = $derived(pitches.filter((p) => !isBlack(p)));
  const width = $derived(100 / whites.length);
  const left = (p: number) => whites.filter((w) => w < p).length * width;
</script>

<div class="kb">
  {#each pitches as p (p)}
    <button
      class={{ black: isBlack(p), down: pressed.has(p), target: targets.includes(p) }}
      style:left="{isBlack(p) ? left(p) - width * 0.3 : left(p)}%"
      style:width="{isBlack(p) ? width * 0.6 : width}%"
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
