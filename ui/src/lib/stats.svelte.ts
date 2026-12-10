// Weapon stat names in the interface language. The game itself writes them in English (that's what the
// screenshot reader looks for), so the French names keep the English one as a tooltip.
import { lang } from "./i18n.svelte";

const EN: Record<string, string> = {
  damage: "Damage", fire_rate: "Fire Rate", magazine: "Magazine Size", reload: "Reload Speed", accuracy: "Accuracy",
  crit_chance: "Crit Chance", crit_damage: "Crit Damage", double_shot: "Double Shot", bounce: "Bounce", piercing: "Piercing",
  giant_slayer: "Giant Slayer", drop_chance: "Drop Chance", gold_drop: "Gold Drop",
};
const FR: Record<string, string> = {
  damage: "Dégâts", fire_rate: "Cadence de tir", magazine: "Taille du chargeur", reload: "Vitesse de rechargement", accuracy: "Précision",
  crit_chance: "Chance de critique", crit_damage: "Dégâts critiques", double_shot: "Double tir", bounce: "Rebond", piercing: "Perforation",
  giant_slayer: "Tueur de géants", drop_chance: "Chance de drop", gold_drop: "Gain d'or",
};
// The codex keys its weapon bars by the game's English name.
const BY_GAME_NAME = Object.fromEntries(Object.entries(EN).map(([k, v]) => [v, k]));

/** Name of a stat (`fire_rate`, or the game's "Fire Rate") in the current language. */
export function statName(key: string): string {
  const k = EN[key] ? key : BY_GAME_NAME[key] ?? key;
  return (lang.code === "fr" ? FR[k] : EN[k]) ?? key;
}

/** The game's English name, shown as a tooltip when the interface is in French. */
export function gameName(key: string): string | undefined {
  const k = EN[key] ? key : BY_GAME_NAME[key];
  return lang.code === "fr" && k ? EN[k] : undefined;
}
