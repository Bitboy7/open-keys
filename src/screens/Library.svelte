<script lang="ts">
  import { Play, Search, Star, Trash2, X } from "@lucide/svelte";
  import { settings, t } from "../lib/settings.svelte";
  import type { Song } from "../lib/types";

  let { songs, onopen, onremove }: { songs: Song[]; onopen: (s: Song) => void; onremove: (s: Song) => void } = $props();
  let grade = $state(0);
  let confirming = $state("");
  let query = $state("");
  /** Sin tildes ni mayúsculas, para que «maria» encuentre «María». */
  const plain = (text: string) => text.normalize("NFD").replace(/\p{Diacritic}/gu, "").toLowerCase();
  const artistOf = (s: Song) => (s.imported && s.composer === "MIDI" ? t("yours") : s.composer === "Tradicional" ? t("traditional") : s.composer);
  const artists = $derived([...new Set(songs.map(artistOf))].sort((a, b) => a.localeCompare(b, settings.lang)));
  let artist = $state("");
  let played = $state<"" | "yes" | "no">("");
  /** Tramos de tempo: [desde, hasta] en BPM ya redondeados. */
  const TEMPOS = { slow: [0, 80], medium: [81, 110], fast: [111, Infinity] } as const;
  let tempo = $state<"" | keyof typeof TEMPOS>("");
  const filtering = $derived(!!(query || grade || artist || played || tempo));

  function clear() {
    query = artist = played = tempo = "";
    grade = 0;
  }

  const matches = (s: Song) =>
    (!grade || s.grade === grade) &&
    (!artist || artistOf(s) === artist) &&
    (!played || (s.best !== null) === (played === "yes")) &&
    (!tempo || (Math.round(s.bpm) >= TEMPOS[tempo][0] && Math.round(s.bpm) <= TEMPOS[tempo][1])) &&
    plain(`${s.title[settings.lang]} ${artistOf(s)}`).includes(plain(query.trim()));

  const shown = $derived(
    songs
      .filter(matches)
      // Lo que añadiste tú va primero; el resto, por grado.
      .toSorted((a, b) => Number(b.imported) - Number(a.imported) || a.grade - b.grade),
  );
</script>

<div class="page">
  <header class="row">
    <h1>{t("songs")}</h1>
    <label class="search"><Search size={16} /><input type="text" bind:value={query} placeholder={t("search")} aria-label={t("search")} /></label>
    <div class="grades">
      <span class="muted">{t("grade")}</span>
      <div class="seg" role="group" aria-label={t("grade")}>
        {#each [0, 1, 2, 3, 4, 5] as g}
          <button aria-pressed={grade === g} onclick={() => (grade = g)}>{g || t("allGrades")}</button>
        {/each}
      </div>
    </div>
  </header>

  <div class="row filters">
    <label class="row">{t("artist")}
      <select bind:value={artist}>
        <option value="">{t("allGrades")}</option>
        {#each artists as a (a)}<option value={a}>{a}</option>{/each}
      </select>
    </label>
    <label class="row">{t("state")}
      <select bind:value={played}>
        <option value="">{t("allFem")}</option>
        <option value="yes">{t("playedOnes")}</option>
        <option value="no">{t("new")}</option>
      </select>
    </label>
    <label class="row">BPM
      <select bind:value={tempo}>
        <option value="">{t("allGrades")}</option>
        <option value="slow">{t("slow")} (≤ 80)</option>
        <option value="medium">{t("medium")} (81–110)</option>
        <option value="fast">{t("fast")} (&gt; 110)</option>
      </select>
    </label>
    {#if filtering}
      <button onclick={clear}><X size={16} />{t("clearFilters")}</button>
    {/if}
    <span class="muted count" role="status">{t("shownCount", { n: shown.length, total: songs.length })}</span>
  </div>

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
            <td><b>{s.title[settings.lang]}</b><br /><span class="muted">{artistOf(s)} · {Math.round(s.bpm)} BPM</span></td>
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
  .search { margin-left: auto; position: relative; display: flex; align-items: center; }
  .search :global(svg) { position: absolute; left: 13px; color: var(--muted); pointer-events: none; }
  .search input { padding-left: 38px; width: 220px; color: var(--ink); font: inherit; }
  .grades { display: flex; align-items: center; gap: 10px; }
  .filters { gap: 10px 20px; font-weight: 600; }
  .filters select { font: inherit; font-weight: 400; max-width: 220px; }
  .count { margin-left: auto; font-weight: 400; font-variant-numeric: tabular-nums; }
  .actions { text-align: right; white-space: nowrap; }
</style>
