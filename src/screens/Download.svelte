<script lang="ts">
  import { Check, CloudDownload } from "@lucide/svelte";
  import type { Backend } from "../lib/backend";
  import { settings, t } from "../lib/settings.svelte";
  import type { Entry, Song } from "../lib/types";

  let { backend, catalog, songs, ondone }: { backend: Backend; catalog: Entry[]; songs: Song[]; ondone: () => Promise<void> } = $props();
  let busy = $state("");
  let failed = $state<{ id: string; key: string } | null>(null);

  async function get(entry: Entry) {
    busy = entry.id;
    failed = null;
    try {
      await backend.download(entry.id);
      await ondone();
    } catch (e) {
      failed = { id: entry.id, key: String(e) };
    } finally {
      busy = "";
    }
  }
</script>

<div class="page">
  <h1>{t("download")}</h1>
  <p class="muted">{t("downloadHelp")}</p>
  <table class="glass">
    <thead>
      <tr><th>{t("grade")}</th><th>{t("name")}</th><th>{t("license")}</th><th></th></tr>
    </thead>
    <tbody>
      {#each catalog as e (e.id)}
        <tr>
          <td><b>{e.grade}</b></td>
          <td>
            <b>{e.title[settings.lang]}</b><br /><span class="muted">{e.composer}</span><br /><small class="muted" title={e.page}>Mutopia · n.º {e.page.split("id=")[1]}</small>
            {#if failed?.id === e.id}<p class="error" role="alert">{t(failed.key)}</p>{/if}
          </td>
          <td>{e.license === "Public Domain" ? t("publicDomain") : e.license}</td>
          <td class="actions">
            {#if songs.some((s) => s.id === e.id)}
              <span class="have"><Check size={16} />{t("inLibrary")}</span>
            {:else}
              <button class="primary" disabled={!!busy} onclick={() => get(e)}>
                <CloudDownload size={16} />{busy === e.id ? t("downloading") : t("download")}
              </button>
            {/if}
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
</div>

<style>
  table { width: 100%; border-collapse: separate; border-spacing: 0; border-radius: 16px; flex: none; }
  th { text-align: left; font-weight: 600; color: var(--muted); }
  th, td { padding: 12px 16px; border-bottom: 1px solid var(--line); }
  tbody tr:last-child td { border-bottom: 0; }
  small { font-size: 0.75rem; user-select: text; overflow-wrap: anywhere; }
  p.error { margin: 6px 0 0; }
  .actions { text-align: right; white-space: nowrap; }
  .have { display: inline-flex; gap: 6px; align-items: center; color: var(--muted); }
</style>
