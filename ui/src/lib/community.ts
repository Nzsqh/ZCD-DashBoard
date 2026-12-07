// Base communautaire : lecture des builds publiés, publication, suppression des siens, signalement.
import { SUPABASE_URL, SUPABASE_ANON_KEY } from "./community.config";
import { app, setSetting } from "./store.svelte";

export const WEAPONS = ["Pistol", "Deagle", "SCAR", "AK47", "M16", "P90", "LMG", "Barrett", "Pumpgun", "SPAS-12"] as const;
export type Role = "boss" | "farm" | "hybrid";
export interface CommunityBuild {
  id: number; created_at: string; player: string; weapon: string; skin: string | null; rarity: string;
  role: Role; stats: Record<string, number>; note: string | null; app_version: string | null;
}

const url = (import.meta.env.VITE_SUPABASE_URL as string | undefined) || SUPABASE_URL;
const key = (import.meta.env.VITE_SUPABASE_ANON_KEY as string | undefined) || SUPABASE_ANON_KEY;
export const configured = Boolean(url && key);

async function rest(path: string, body?: unknown): Promise<any> {
  const r = await fetch(`${url.replace(/\/$/, "")}/rest/v1/${path}`, {
    method: body === undefined ? "GET" : "POST",
    // Les nouvelles clés « sb_publishable_… » vont seulement dans apikey ; les anciennes clés anon (JWT) aussi en Bearer.
    headers: { apikey: key, ...(key.startsWith("sb_") ? {} : { Authorization: `Bearer ${key}` }), "Content-Type": "application/json" },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  const text = await r.text();
  const data = text ? JSON.parse(text) : null;
  if (!r.ok) throw new Error(data?.message ?? `HTTP ${r.status}`);
  return data;
}

export async function listBuilds(): Promise<CommunityBuild[]> {
  return rest("builds_public?select=*&order=created_at.desc&limit=1000");
}

/** Jeton secret propre à cet ordinateur : il prouve que tu es l'auteur de tes builds (pour les supprimer). */
async function token(): Promise<string> {
  const t = app.state?.settings?.community_token;
  if (typeof t === "string" && /^[0-9a-f]{64}$/.test(t)) return t;
  const b = crypto.getRandomValues(new Uint8Array(32));
  const fresh = Array.from(b, (x) => x.toString(16).padStart(2, "0")).join("");
  await setSetting("community_token", fresh);
  return fresh;
}

export function mine(): number[] { return (app.state?.settings?.community_mine as number[]) ?? []; }

export async function publish(b: { player: string; weapon: string; skin: string | null; rarity: string; role: Role;
  stats: Record<string, number>; note: string | null }): Promise<number> {
  const id: number = await rest("rpc/publish_build", {
    p_player: b.player, p_weapon: b.weapon, p_rarity: b.rarity, p_stats: b.stats, p_token: await token(),
    p_skin: b.skin, p_role: b.role, p_note: b.note, p_version: "1.0.0-alpha.1",
  });
  await setSetting("community_mine", [...mine(), id]);
  await setSetting("community_player", b.player);
  return id;
}

export async function removeBuild(id: number): Promise<boolean> {
  const ok: boolean = await rest("rpc/delete_build", { p_id: id, p_token: await token() });
  if (ok) await setSetting("community_mine", mine().filter((x) => x !== id));
  return ok;
}

export async function reportBuild(id: number): Promise<boolean> { return rest("rpc/report_build", { p_id: id }); }

/** « Frostbite Barrett » -> arme Barrett, skin Frostbite. */
export function splitName(name: string): { weapon: string | null; skin: string | null } {
  const n = name.trim();
  const w = WEAPONS.find((x) => new RegExp(`(^|\\s)${x.replace("-", "\\-")}$`, "i").test(n));
  if (!w) return { weapon: null, skin: null };
  const skin = n.slice(0, n.length - w.length).trim();
  return { weapon: w, skin: skin || null };
}

/** Build de la base -> snapshot compris par le moteur. */
export function toSnapshot(b: CommunityBuild) {
  return { name: b.weapon, label: `${b.skin ? b.skin + " " : ""}${b.weapon} — ${b.player}`, rarity: b.rarity, owner: b.player,
    values: b.stats, absent: ["piercing", "bounce", "drop_chance", "gold_drop"].filter((k) => !(k in b.stats)) };
}
