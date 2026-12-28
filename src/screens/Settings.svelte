<script lang="ts">
  import type { Backend } from "../lib/backend";
  import { noteName } from "../lib/notes";
  import { persist, settings, t } from "../lib/settings.svelte";

  let { backend, ports, port }: { backend: Backend; ports: string[]; port: string | null } = $props();
</script>

<div class="page">
  <h1>{t("settings")}</h1>
  <form class="card" onchange={persist}>
    <label>{t("language")}
      <select bind:value={settings.lang}><option value="es">Español</option><option value="en">English</option></select>
    </label>
    <label>{t("theme")}
      <select bind:value={settings.theme}><option value="night">{t("night")}</option><option value="midnight">{t("midnight")}</option></select>
    </label>
    <label>{t("noteNames")}
      <select bind:value={settings.naming}><option value="solfege">Do Re Mi</option><option value="letters">C D E</option></select>
    </label>
    <label>{t("keyboard")}
      <select bind:value={settings.keys}>{#each [25, 37, 49, 61] as k}<option value={k}>{k}</option>{/each}</select>
    </label>
    <label>{t("lowest")}
      <select bind:value={settings.low}>{#each [36, 48, 60] as p}<option value={p}>{noteName(p, settings.naming)}{p / 12 - 1}</option>{/each}</select>
    </label>
    <label>{t("volume")}
      <input type="range" min="0" max="1" step="0.05" bind:value={settings.volume} oninput={() => backend.volume(settings.volume)} />
    </label>
    <label>{t("midiPort")}
      <select value={port ?? ""} disabled={!ports.length} onchange={(e) => backend.selectPort(e.currentTarget.value)}>
        {#each ports as p}<option value={p}>{p}</option>{/each}
      </select>
    </label>
    {#if !ports.length}<p class="muted">{t("noPorts")}</p>{/if}
    <p class="muted">{t("padsHelp")}</p>
    <p class="muted">{t("pcHelp")}</p>
  </form>
</div>

<style>
  form { display: grid; gap: 16px; max-width: 560px; }
  label { display: grid; grid-template-columns: 200px 1fr; align-items: center; gap: 12px; font-weight: 600; }
  p { margin: 0; }
</style>
