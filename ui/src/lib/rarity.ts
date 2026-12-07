// Raretés du jeu (ordre d'affichage de la forge) et leurs couleurs.
export const RARITIES = ["Common", "Uncommon", "Rare", "Epic", "Legendary", "Mythic", "Ancient", "Celestial", "Immortal",
  "Suprême", "Éternel", "Divin", "Cosmic", "Transcendant", "Ethereal"] as const;

const VAR: Record<string, string> = {
  Common: "common", Uncommon: "uncommon", Rare: "rare", Epic: "epic", Legendary: "legendary", Mythic: "mythic",
  Ancient: "ancient", Celestial: "celestial", Immortal: "immortal", "Suprême": "supreme", "Éternel": "eternal",
  Divin: "divine", Cosmic: "cosmic", Transcendant: "transcendant", Ethereal: "ethereal",
};

export function rarityColor(r: string): string {
  if (r === "Ethereal") return "linear-gradient(90deg,#9fd3ff,#f6b7ff,#fff3a8,#a8ffd8)";
  if (r === "Transcendant") return "linear-gradient(90deg,#ff6b6b,#ffd36b,#6bff9d,#6bb8ff,#c86bff)";
  if (r === "Cosmic") return "linear-gradient(90deg,#7b5cff,#ff5ccf)";
  return `var(--r-${VAR[r] ?? "common"})`;
}

const EN: Record<string, string> = { "Suprême": "Supreme", "Éternel": "Eternal", Divin: "Divine" };
export function rarityName(r: string, code: string): string { return code === "en" ? EN[r] ?? r : r; }
