import type { Lang, Naming } from "./types";
import { translate } from "./i18n";

interface Settings { lang: Lang; naming: Naming; keys: number; low: number; volume: number; metronome: boolean; pcBase: number; hideNav: boolean; theme: "night" | "midnight" }
const defaults: Settings = { lang: "es", naming: "solfege", keys: 25, low: 48, volume: 0.8, metronome: true, pcBase: 48, hideNav: false, theme: "night" };

function saved(): Partial<Settings> {
  try {
    return JSON.parse(localStorage.getItem("openkeys") ?? "{}");
  } catch {
    return {};
  }
}

export const settings = $state<Settings>({ ...defaults, ...saved() });
export const persist = () => localStorage.setItem("openkeys", JSON.stringify(settings));
export const t = (key: string, vars?: Record<string, string | number>) => translate(settings.lang, key, vars);
