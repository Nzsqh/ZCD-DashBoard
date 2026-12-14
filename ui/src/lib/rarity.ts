// Rarities in the forge's order, lowest first.
export const RARITIES = ["Common", "Uncommon", "Rare", "Epic", "Legendary", "Mythic", "Ancient", "Celestial", "Immortal",
  "Supreme", "Eternal", "Divine", "Cosmic", "Transcendent", "Ethereal", "Primordial", "Sacred"] as const;

// The top four rarities have gradient frames in the game.
const GRADIENTS: Record<string, string> = {
  Divine: "linear-gradient(90deg,#fde29d,#f4bd54)",
  Cosmic: "linear-gradient(90deg,#ff5fb4,#b77ee0,#8fb4ff)",
  Transcendent: "linear-gradient(90deg,#ffb347,#d6e05a,#62e6a0,#5cc8ff)",
  Ethereal: "linear-gradient(90deg,#9fd3ff,#f6b7ff,#fff3a8,#a8ffd8)",
};

export function rarityColor(r: string): string {
  return GRADIENTS[r] ?? `var(--r-${RARITIES.includes(r as any) ? r.toLowerCase() : "common"})`;
}

// The French game client names four rarities differently.
const FR: Record<string, string> = { Supreme: "Suprême", Eternal: "Éternel", Divine: "Divin", Transcendent: "Transcendant" };
export function rarityName(r: string, code: string): string { return code === "fr" ? FR[r] ?? r : r; }

/** Accepts either spelling ("Divin" or "Divine"), any case. */
export function parseRarity(text: string): (typeof RARITIES)[number] | null {
  const t = text.trim().toLowerCase();
  return RARITIES.find((r) => r.toLowerCase() === t || FR[r]?.toLowerCase() === t) ?? null;
}
