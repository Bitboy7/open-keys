<script lang="ts">
  import electric from "../assets/pianos/electric.jpg";
  import grand from "../assets/pianos/grand.jpg";
  import saloon from "../assets/pianos/saloon.jpg";
  import upright from "../assets/pianos/upright.jpg";
  import type { Backend } from "../lib/backend";
  import { noteName } from "../lib/notes";
  import { persist, settings, t } from "../lib/settings.svelte";

  let { backend, ports, port }: { backend: Backend; ports: string[]; port: string | null } = $props();
  const PIANOS = [["grand", grand], ["upright", upright], ["saloon", saloon], ["electric", electric]] as const;
  let loading = $state(false);
  let error = $state("");

  async function choosePiano() {
    loading = true;
    error = "";
    try {
      await backend.piano(settings.piano);
      // Un acorde para oír el piano elegido.
      const chord = [60, 64, 67];
      chord.forEach((p) => void backend.preview(p, true));
      setTimeout(() => chord.forEach((p) => void backend.preview(p, false)), 900);
    } catch (e) {
      error = t(String(e));
    } finally {
      loading = false;
    }
  }
</script>

<div class="page">
  <h1>{t("settings")}</h1>
  <form onchange={persist}>
    <section class="card" aria-labelledby="general">
      <h2 id="general">{t("general")}</h2>
      <label class="field">{t("language")}
        <select bind:value={settings.lang}><option value="es">Español</option><option value="en">English</option></select>
      </label>
      <label class="field">{t("theme")}
        <select bind:value={settings.theme}><option value="night">{t("night")}</option><option value="midnight">{t("midnight")}</option></select>
      </label>
      <label class="field">{t("noteNames")}
        <select bind:value={settings.naming}><option value="solfege">Do Re Mi</option><option value="letters">C D E</option></select>
      </label>
    </section>

    <section class="card" aria-labelledby="keys">
      <h2 id="keys">{t("keyboardSection")}</h2>
      <label class="field">{t("keyboard")}
        <select bind:value={settings.keys}>{#each [25, 37, 49, 61] as k}<option value={k}>{k}</option>{/each}</select>
      </label>
      <label class="field">{t("lowest")}
        <select bind:value={settings.low}>{#each [36, 48, 60] as p}<option value={p}>{noteName(p, settings.naming)}{p / 12 - 1}</option>{/each}</select>
      </label>
      <label class="field">{t("midiPort")}
        <select value={port ?? ""} disabled={!ports.length} onchange={(e) => backend.selectPort(e.currentTarget.value)}>
          {#each ports as p}<option value={p}>{p}</option>{/each}
        </select>
      </label>
      {#if !ports.length}<p class="muted">{t("noPorts")}</p>{/if}
    </section>

    <section class="card wide" aria-labelledby="sound">
      <header>
        <h2 id="sound">{t("sound")}</h2>
        <label class="volume">{t("volume")}
          <input type="range" min="0" max="1" step="0.05" bind:value={settings.volume} oninput={() => backend.volume(settings.volume)} />
        </label>
      </header>
      <fieldset disabled={loading}>
        <legend>{t("piano")}</legend>
        <div class="pianos">
          {#each PIANOS as [kind, photo] (kind)}
            <label class="piano">
              <input type="radio" name="piano" value={kind} bind:group={settings.piano} onchange={choosePiano} />
              <img src={photo} alt="" />
              <span>{t(`piano_${kind}`)}</span>
            </label>
          {/each}
        </div>
      </fieldset>
      {#if loading}<p class="muted" role="status">{t("pianoLoading")}</p>{/if}
      {#if error}<p class="error" role="alert">{error}</p>{/if}
    </section>

    <footer class="wide muted">
      <p>{t("padsHelp")}</p>
      <p>{t("pcHelp")}</p>
      <p><small>{t("pianoCredits")}</small></p>
    </footer>
  </form>
</div>

<style>
  form { display: grid; grid-template-columns: 1fr 1fr; gap: 14px; max-width: 1120px; }
  .wide { grid-column: 1 / -1; }
  section { display: flex; flex-direction: column; gap: 12px; min-width: 0; }
  h2, p { margin: 0; }
  .field { display: grid; grid-template-columns: minmax(0, 1fr) minmax(0, 1.4fr); align-items: center; gap: 12px; font-weight: 600; }
  header { display: flex; justify-content: space-between; align-items: center; gap: 12px 24px; flex-wrap: wrap; }
  .volume { display: flex; align-items: center; gap: 12px; font-weight: 600; }
  .volume input { width: 240px; }
  fieldset { border: 0; margin: 0; padding: 0; min-width: 0; }
  legend { font-weight: 600; margin-bottom: 8px; padding: 0; }
  .pianos { display: grid; grid-template-columns: repeat(4, minmax(0, 1fr)); gap: 12px; }
  .piano { display: flex; flex-direction: column; gap: 8px; position: relative; padding: 8px 8px 10px; border: 2px solid transparent; border-radius: 16px; background: var(--fill); cursor: pointer; text-align: center; font-weight: 600; text-wrap: balance; }
  .piano:hover { background: var(--fill-hover); }
  .piano:has(input:checked) { border-color: var(--accent); }
  .piano:has(input:focus-visible) { outline: 3px solid var(--ink); outline-offset: 2px; }
  fieldset:disabled .piano { cursor: progress; opacity: 0.6; }
  .piano input { position: absolute; opacity: 0; pointer-events: none; }
  img { width: 100%; aspect-ratio: 4 / 3; object-fit: contain; background: #000; border-radius: 10px; }
  footer { display: grid; gap: 4px; font-size: 0.85rem; }
  footer p { max-width: none; }
</style>
