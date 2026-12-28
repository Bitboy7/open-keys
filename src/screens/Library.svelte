<script lang="ts">
  import { Play, Star, Trash2 } from "@lucide/svelte";
  import { settings, t } from "../lib/settings.svelte";
  import type { Song } from "../lib/types";

  let { songs, onopen, onremove }: { songs: Song[]; onopen: (s: Song) => void; onremove: (s: Song) => void } = $props();
  let grade = $state(0);
  let confirming = $state("");
  const shown = $derived(songs.filter((s) => !grade || s.grade === grade).toSorted((a, b) => a.grade - b.grade));
</script>

<div class="page">
  <header class="row">
    <h1>{t("songs")}</h1>
    <div class="seg" role="group" aria-label={t("grade")} style="margin-left:auto">
      {#each [0, 1, 2, 3, 4, 5] as g}
        <button aria-pressed={grade === g} onclick={() => (grade = g)}>{g || t("allGrades")}</button>
      {/each}
    </div>
  </header>

  {#if !shown.length}
    <p class="muted">{t("noSongs")}</p>
  {:else}
    <table class="glass">
      <thead>
        <tr><th>{t("grade")}</th><th>{t("name")}</th><th>{t("best")}</th><th></th></tr>
      </thead>
      <tbody>
        {#each shown as s (s.id)}
          <tr>
            <td><span class="grade">{s.grade}</span></td>
            <td><b>{s.title[settings.lang]}</b><br /><span class="muted">{s.imported && s.composer === "MIDI" ? t("yours") : s.composer === "Tradicional" ? t("traditional") : s.composer} · {Math.round(s.bpm)} BPM</span></td>
            <td>
              {#if s.best === null}<span class="muted">{t("new")}</span>
              {:else}
                <span class="row">{s.best} %
                  <span aria-label="{s.stars}/3">{#each [1, 2, 3] as i}<Star size={16} fill={i <= s.stars ? "currentColor" : "none"} />{/each}</span>
                </span>
              {/if}
            </td>
            <td class="actions">
              {#if s.imported}
                <button onclick={() => (confirming === s.id ? onremove(s) : (confirming = s.id))} onblur={() => (confirming = "")}>
                  <Trash2 size={16} />{confirming === s.id ? t("confirmDelete") : t("delete")}
                </button>
              {/if}
              <button class="primary" onclick={() => onopen(s)}><Play size={16} />{t("practice")}</button>
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}
</div>

<style>
  table { width: 100%; border-collapse: separate; border-spacing: 0; border-radius: 16px; flex: none; }
  th { text-align: left; font-weight: 600; color: var(--muted); }
  th, td { padding: 12px 16px; border-bottom: 1px solid var(--line); }
  td:nth-child(3) { font-variant-numeric: tabular-nums; }
  tbody tr:last-child td { border-bottom: 0; }
  tbody tr:hover { background: rgb(255 255 255 / 0.07); }
  .grade { display: inline-grid; place-items: center; width: 32px; height: 32px; border-radius: 8px; background: var(--raise); border: 1px solid var(--line); font-weight: 800; }
  .actions { text-align: right; white-space: nowrap; }
</style>
