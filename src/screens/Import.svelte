<script lang="ts">
  import { CircleCheck, Play, Upload } from "@lucide/svelte";
  import type { Backend } from "../lib/backend";
  import { noteName } from "../lib/notes";
  import { settings, t } from "../lib/settings.svelte";
  import type { TrackInfo } from "../lib/types";

  let { backend, onadded, onsong }: { backend: Backend; onadded: () => Promise<void>; onsong: (id: string) => void } = $props();
  let bytes: number[] = [];
  let tracks = $state.raw<TrackInfo[]>([]);
  let title = $state("");
  let right = $state(0);
  let left = $state(-1);
  let error = $state("");
  let added = $state<{ id: string; title: string } | null>(null);
  let busy = $state(false);

  async function choose(input: HTMLInputElement) {
    const file = input.files?.[0];
    input.value = "";
    if (!file) return;
    tracks = [];
    error = "";
    added = null;
    if (file.size > 5 * 1024 * 1024) return void (error = t("too_large"));
    try {
      bytes = Array.from(new Uint8Array(await file.arrayBuffer()));
      const found = await backend.inspect(bytes);
      // La pista más aguda suele ser la mano derecha.
      const sorted = found.toSorted((a, b) => b.low + b.high - (a.low + a.high));
      right = sorted[0].index;
      // Con varias pistas, la más grave es la izquierda; con una sola muy ancha, se separa.
      const low = sorted.at(-1)!;
      left = sorted.length > 1 ? low.index : low.low < 55 && low.high >= 60 ? low.index : -1;
      title = file.name.replace(/\.midi?$/i, "");
      tracks = found;
    } catch (e) {
      error = t(String(e));
    }
  }

  async function add() {
    busy = true;
    error = "";
    try {
      const id = await backend.importMidi(bytes, right, left < 0 ? null : left, title);
      tracks = [];
      // Primero se refresca la biblioteca, para que "Practicar" ya encuentre la canción.
      await onadded();
      added = { id, title: title.trim() || "MIDI" };
    } catch (e) {
      error = t(String(e));
    } finally {
      busy = false;
    }
  }

  const label = (tr: TrackInfo) =>
    `${tr.name || `${t("track")} ${tr.index + 1}`} · ${tr.notes} ${t("notes")} · ${noteName(tr.low, settings.naming)}${Math.floor(tr.low / 12) - 1}–${noteName(tr.high, settings.naming)}${Math.floor(tr.high / 12) - 1}`;
</script>

<div class="page">
  <h1>{t("import")}</h1>
  <section class="card">
    <p>{t("importHelp")}</p>
    <label class="file"><Upload size={18} />{t("choose")}<input type="file" accept=".mid,.midi,audio/midi" onchange={(e) => choose(e.currentTarget)} /></label>
    {#if !backend.native}<p class="muted">{t("preview")}</p>{/if}
    {#if error}<p class="error" role="alert">{error}</p>{/if}
    {#if tracks.length}
      <form onsubmit={(e) => { e.preventDefault(); void add(); }}>
        <label>{t("name")}<input type="text" bind:value={title} maxlength="80" required /></label>
        <label>{t("rightHand")}
          <select bind:value={right} onchange={() => (left = -1)}>{#each tracks as tr}<option value={tr.index}>{label(tr)}</option>{/each}</select>
        </label>
        <label>{t("leftHand")}
          <select bind:value={left}>
            <option value={-1}>{t("none")}</option>
            <option value={right}>{t("splitHands")}</option>
            {#each tracks.filter((x) => x.index !== right) as tr}<option value={tr.index}>{label(tr)}</option>{/each}
          </select>
        </label>
        <button class="primary" disabled={busy}>{t("add")}</button>
      </form>
    {/if}
  </section>
  <div role="status">
    {#if added}
      <div class="card done">
        <CircleCheck size={28} />
        <div>
          <h2>{t("added", { name: added.title })}</h2>
          <p class="muted">{t("addedHelp")}</p>
        </div>
        <button class="primary" onclick={() => onsong(added!.id)}><Play size={16} />{t("practice")}</button>
      </div>
    {/if}
  </div>
</div>

<style>
  .done { display: flex; gap: 14px; align-items: center; border-color: var(--accent); }
  .done h2, .done p { margin: 0; overflow-wrap: anywhere; }
  .done button { margin-left: auto; flex: none; }
  .done :global(svg) { flex: none; }
  .file { display: inline-flex; gap: 8px; align-items: center; padding: 10px 20px; border: 1px solid transparent; border-radius: 999px; background: var(--fill); cursor: pointer; font-weight: 700; margin-bottom: 12px; position: relative; }
  .file:hover { background: var(--fill-hover); }
  .file:focus-within { outline: 3px solid var(--ink); outline-offset: 2px; }
  .file input { position: absolute; inset: 0; opacity: 0; cursor: pointer; }
  form { display: grid; gap: 14px; max-width: 520px; margin-top: 8px; }
  form label { display: grid; gap: 6px; font-weight: 600; }
  form button { justify-self: start; }
</style>
