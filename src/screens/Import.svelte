<script lang="ts">
  import { CircleCheck, Play, Upload } from "@lucide/svelte";
  import type { Backend } from "../lib/backend";
  import { noteName } from "../lib/notes";
  import { settings, t } from "../lib/settings.svelte";
  import type { Assign, TrackInfo } from "../lib/types";

  let { backend, onadded, onsong }: { backend: Backend; onadded: () => Promise<void>; onsong: (id: string) => void } = $props();
  let bytes: number[] = [];
  let tracks = $state.raw<TrackInfo[]>([]);
  let title = $state("");
  let picks = $state<{ on: boolean; hand: Assign }[]>([]);
  const chosen = $derived(picks.flatMap((p, index) => (p.on ? [{ index, hand: p.hand }] : [])));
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
      picks = found.map((tr) => ({ on: true, hand: tr.suggested }));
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
      const id = await backend.importMidi(bytes, chosen, title);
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

  const pitch = (p: number) => `${noteName(p, settings.naming)}${Math.floor(p / 12) - 1}`;
  const label = (tr: TrackInfo) => tr.name.trim() || (tr.program === null ? `${t("track")} ${tr.index + 1}` : t(`gm_${tr.program >> 3}`));
  const all = (on: boolean) => picks.forEach((p) => (p.on = on));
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
        <fieldset>
          <legend>{t("parts", { n: chosen.length, total: tracks.length })}</legend>
          <p class="muted">{t("partsHelp")}</p>
          {#if tracks.length > 1}
            <div class="row">
              <button type="button" onclick={() => all(true)}>{t("selectAll")}</button>
              <button type="button" onclick={() => all(false)}>{t("selectNone")}</button>
            </div>
          {/if}
          <ul>
            {#each tracks as tr, i (tr.index)}
              <li class={{ off: !picks[i].on }}>
                <label class="part">
                  <input type="checkbox" bind:checked={picks[i].on} />
                  <span><b>{label(tr)}</b><small class="muted">{t("channel")} {tr.channel} · {tr.notes} {t("notes")} · {pitch(tr.low)}–{pitch(tr.high)}</small></span>
                </label>
                <select aria-label="{t('handFor')} {label(tr)}" bind:value={picks[i].hand} disabled={!picks[i].on}>
                  <option value="right">{t("assign_right")}</option>
                  <option value="left">{t("assign_left")}</option>
                  <option value="split">{t("assign_split")}</option>
                </select>
              </li>
            {/each}
          </ul>
        </fieldset>
        <button class="primary" disabled={busy || !chosen.length}>{t("add")}</button>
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
  form { display: grid; gap: 14px; max-width: 720px; margin-top: 8px; }
  form > label { display: grid; gap: 6px; font-weight: 600; }
  fieldset { border: 0; margin: 0; padding: 0; min-width: 0; display: grid; gap: 10px; }
  legend { font-weight: 700; margin-bottom: 6px; padding: 0; }
  fieldset p { margin: 0; }
  ul { list-style: none; margin: 0; padding: 0; display: grid; gap: 6px; }
  li { display: flex; gap: 12px; align-items: center; justify-content: space-between; padding: 8px 12px; border: 1px solid var(--edge); border-radius: var(--r); }
  li.off .part { opacity: 0.55; }
  li select { flex: none; }
  .part { display: flex; gap: 10px; align-items: center; min-width: 0; overflow-wrap: anywhere; cursor: pointer; }
  .part span { display: grid; }
  form > button { justify-self: start; }
</style>
