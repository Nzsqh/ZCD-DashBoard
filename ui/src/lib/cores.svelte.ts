// The 16 cores (values per tier come from the engine, texts from the seed), loaded once.
import { call } from "./api";
import { lang } from "./i18n.svelte";

export interface CoreDef {
  key: string; min_tier: number; values: (number | null)[]; effect: string;
  name: string; name_fr: string; text: string; text_fr: string; notes: string; notes_fr: string;
}
export interface CoreSlot { key: string; tier: number }

export const cores = $state<{ list: CoreDef[] }>({ list: [] });
let loading: Promise<void> | null = null;
export function loadCores() {
  loading ??= call("knowledge").then((k: any) => { cores.list = k.cores ?? []; });
  return loading;
}

export const coreDef = (key: string) => cores.list.find((c) => c.key === key);
export const coreName = (key: string) => {
  const d = coreDef(key);
  return d ? (lang.code === "fr" ? d.name_fr : d.name) : key;
};
/** "+48%", "512%", "-36%" as the core book prints it. */
export function coreValue(key: string, tier: number): string {
  const v = coreDef(key)?.values[tier - 1];
  if (v == null) return "—";
  const plus = ["drop_chance", "vitality", "long_range", "luck", "close_combat", "combo"].includes(key) && v > 0 ? "+" : "";
  return `${plus}${v}%`;
}
/** Tier colours of the core book. */
export const TIER_COLOR = ["#3e8a4f", "#2aa3a3", "#9a6a35", "#c4473f", "#7b4fd6", "#7f8ea3", "#3b5fd1", "#9cc8ef"];
