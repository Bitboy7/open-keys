<script lang="ts">
  import { onMount } from "svelte";
  import { BookOpen, Cable, CloudDownload, Music, Settings as Gear, Unplug, Upload } from "@lucide/svelte";
  import { createBackend, type Backend } from "./lib/backend";
  import { follow, pcPitch } from "./lib/notes";
  import { persist, settings, t } from "./lib/settings.svelte";
  import type { AppState, Song } from "./lib/types";
  import Download from "./screens/Download.svelte";
  import Import from "./screens/Import.svelte";
  import Library from "./screens/Library.svelte";
  import Practice from "./screens/Practice.svelte";
  import Settings from "./screens/Settings.svelte";
  import Theory from "./screens/Theory.svelte";

  type Screen = "songs" | "theory" | "download" | "import" | "settings";
  const NAV = [["songs", Music], ["theory", BookOpen], ["download", CloudDownload], ["import", Upload], ["settings", Gear]] as const;

  let backend = $state.raw<Backend>();
  let data = $state.raw<AppState>({ catalog: [], songs: [], lessons: [], ports: [], port: null, audio_error: null });
  let screen = $state<Screen>("songs");
  let song = $state.raw<Song | null>(null);
  let pressed = $state.raw(new Set<number>());
  let failure = $state("");
  const held = new Map<string, number>();
  // Solo se oculta mientras hay una canción abierta; fuera de la práctica siempre se ve.
  const hideNav = $derived(!!song && settings.hideNav);

  async function refresh() {
    data = await backend!.state();
  }
  function go(next: Screen) {
    song = null;
    screen = next;
    void refresh();
  }
  function note(pitch: number, on: boolean) {
    void backend?.note(pitch, on);
  }

  function keydown(e: KeyboardEvent) {
    const target = e.target as HTMLElement;
    // Deslizadores y casillas no deben "robar" el teclado musical; los campos de texto sí.
    const typing = ["SELECT", "TEXTAREA"].includes(target.tagName) || (target instanceof HTMLInputElement && target.type === "text");
    if (e.repeat || e.metaKey || e.ctrlKey || e.altKey || typing) return;
    if (e.code === "ArrowLeft" || e.code === "ArrowRight") {
      if (target.tagName === "INPUT") return;
      settings.pcBase = Math.max(24, Math.min(72, settings.pcBase + (e.code === "ArrowLeft" ? -12 : 12)));
      settings.low = follow(settings.low, settings.keys, settings.pcBase);
      return persist();
    }
    const pitch = pcPitch(e.code, settings.pcBase);
    if (pitch === null) return;
    e.preventDefault();
    held.set(e.code, pitch);
    note(pitch, true);
  }
  function keyup(e: KeyboardEvent) {
    const pitch = held.get(e.code);
    if (pitch === undefined) return;
    held.delete(e.code);
    note(pitch, false);
  }
  function release() {
    held.forEach((pitch) => note(pitch, false));
    held.clear();
  }

  $effect(() => {
    document.documentElement.lang = settings.lang;
    document.documentElement.dataset.theme = settings.theme;
  });

  onMount(() => {
    const offs: (() => void)[] = [];
    void (async () => {
      try {
        backend = await createBackend();
        offs.push(backend.on("midi", (m) => (data = { ...data, ...m })));
        offs.push(backend.on("key", light));
        await refresh();
        await backend.volume(settings.volume);
        await backend.piano(settings.piano);
      } catch (e) {
        failure = String(e);
      }
    })();
    return () => offs.forEach((off) => off());
  });

  /** Ilumina el teclado dibujado y lo desplaza si tocas fuera de él. */
  function light({ pitch, on }: { pitch: number; on: boolean }) {
    const next = new Set(pressed);
    if (on) {
      next.add(pitch);
      if (!song) settings.low = follow(settings.low, settings.keys, pitch);
    } else next.delete(pitch);
    pressed = next;
  }
</script>

<svelte:window onkeydown={keydown} onkeyup={keyup} onblur={release} />

<div class={["shell", { focus: hideNav }]}>
  <nav class="glass" inert={hideNav}>
    <strong>Open Keys</strong>
    {#each NAV as [id, Icon]}
      <button aria-current={screen === id} onclick={() => go(id)}><Icon size={20} />{t(id)}</button>
    {/each}
    <div class="status" role="status">
      {#if data.port}<Cable size={18} /><span><b>{data.port}</b><br />{t("connected")}</span>
      {:else}<Unplug size={18} /><span><b>{t("noMidi")}</b><br />{t("usePc")}</span>{/if}
    </div>
  </nav>
  <main>
    {#if failure}<p class="banner error" role="alert">{t(failure)}</p>{/if}
    {#if data.audio_error !== null}<p class="banner error" role="alert">{t("audioError")}: {data.audio_error}</p>{/if}
    {#if backend}
      {#if song}
        <Practice {backend} {song} credit={data.catalog.find((e) => e.id === song!.id)?.license} {pressed} showPc={!data.port} onnote={note} onback={() => go("songs")} />
      {:else if screen === "songs"}
        <Library songs={data.songs} onopen={(s) => (song = s)} onremove={async (s) => { await backend!.remove(s.id); await refresh(); }} />
      {:else if screen === "theory"}
        <Theory {backend} done={data.lessons} {pressed} showPc={!data.port} onnote={note}
          ondone={async (id) => { await backend!.completeLesson(id); await refresh(); }}
          onsong={(id) => (song = data.songs.find((s) => s.id === id) ?? null)} />
      {:else if screen === "download"}
        <Download {backend} catalog={data.catalog} songs={data.songs} ondone={refresh} />
      {:else if screen === "import"}
        <Import {backend} onadded={refresh} onsong={(id) => (song = data.songs.find((s) => s.id === id) ?? null)} />
      {:else}
        <Settings {backend} ports={data.ports} port={data.port} />
      {/if}
    {/if}
  </main>
</div>

<style>
  .shell { display: grid; grid-template-columns: 232px minmax(0, 1fr); height: 100%; transition: grid-template-columns 0.2s ease-out; }
  .shell.focus { grid-template-columns: 0 minmax(0, 1fr); }
  .shell.focus nav { visibility: hidden; margin-inline: 0; padding-inline: 0; border-width: 0; }
  nav { background: var(--rail-glass); padding: 22px 14px; margin: 12px 0 12px 12px; border-radius: 20px; display: flex; flex-direction: column; gap: 4px; min-width: 0; overflow: hidden; }
  strong { font-size: 1.5rem; font-weight: 800; letter-spacing: -0.02em; margin: 0 8px 14px; white-space: nowrap; }
  nav button { justify-content: flex-start; padding: 11px 12px; white-space: nowrap; }

  .status { margin-top: auto; display: flex; gap: 10px; align-items: flex-start; font-size: 0.85rem; padding: 8px; overflow-wrap: anywhere; }
  .status :global(svg) { flex: none; margin-top: 2px; }
  main { min-height: 0; display: flex; flex-direction: column; }
  main > :global(.page) { flex: 1; min-height: 0; }
  .banner { margin: 0; padding: 10px 24px; background: var(--glass); }
</style>
