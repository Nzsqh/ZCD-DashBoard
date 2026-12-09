// Players page: reads published builds from Supabase, publishes, deletes your own, reports others.
import { SUPABASE_URL, SUPABASE_ANON_KEY } from "./community.config";
import { app, setSetting } from "./store.svelte";
import { t } from "./i18n.svelte";

export const WEAPONS = ["Pistol", "Deagle", "SCAR", "AK47", "M16", "P90", "LMG", "Barrett", "Pumpgun", "SPAS-12"] as const;
export type Role = "boss" | "farm" | "hybrid";
export interface CommunityBuild {
  id: number; created_at: string; player: string; weapon: string; skin: string | null; rarity: string;
  role: Role; stats: Record<string, number>; note: string | null; app_version: string | null; has_card: boolean;
  cores?: { key: string; tier: number }[];
  reports?: number; hidden?: boolean; // admin list only
}

const url = (import.meta.env.VITE_SUPABASE_URL as string | undefined) || SUPABASE_URL;
const key = (import.meta.env.VITE_SUPABASE_ANON_KEY as string | undefined) || SUPABASE_ANON_KEY;
export const configured = Boolean(url && key);

// Error codes raised by supabase/schema.sql.
const ERRORS: Record<string, string> = {
  invalid_stats: "c_err_stats", invalid_token: "c_err_generic", rate_limited: "c_err_rate", build_limit: "c_err_limit",
  not_admin: "admin_refused", invalid_feedback: "fb_err_invalid",
};

async function rest(path: string, body?: unknown): Promise<any> {
  const r = await fetch(`${url.replace(/\/$/, "")}/rest/v1/${path}`, {
    method: body === undefined ? "GET" : "POST",
    // Publishable keys (sb_publishable_...) go in apikey only; legacy anon keys are JWTs and also go in Authorization.
    headers: { apikey: key, ...(key.startsWith("sb_") ? {} : { Authorization: `Bearer ${key}` }), "Content-Type": "application/json" },
    body: body === undefined ? undefined : JSON.stringify(body),
  });
  const text = await r.text();
  const data = text ? JSON.parse(text) : null;
  if (!r.ok) throw new Error(t((ERRORS[data?.message] ?? "c_err_generic") as any));
  return data;
}

export async function listBuilds(): Promise<CommunityBuild[]> {
  return rest("builds_public?select=*&order=created_at.desc&limit=1000");
}

// Random secret kept on this computer. Only its hash is stored online, and it's what lets you delete your builds.
async function token(): Promise<string> {
  const saved = app.state?.settings?.community_token;
  if (typeof saved === "string" && /^[0-9a-f]{64}$/.test(saved)) return saved;
  const bytes = crypto.getRandomValues(new Uint8Array(32));
  const fresh = Array.from(bytes, (x) => x.toString(16).padStart(2, "0")).join("");
  await setSetting("community_token", fresh);
  return fresh;
}

export function mine(): number[] { return (app.state?.settings?.community_mine as number[]) ?? []; }

export async function publish(b: { player: string; weapon: string; skin: string | null; rarity: string; role: Role;
  stats: Record<string, number>; note: string | null; card?: string | null; cores?: { key: string; tier: number }[] }): Promise<number> {
  const id: number = await rest("rpc/publish_build", {
    p_player: b.player, p_weapon: b.weapon, p_rarity: b.rarity, p_stats: b.stats, p_token: await token(),
    p_skin: b.skin, p_role: b.role, p_note: b.note, p_version: "1.0.0-alpha.1", p_card: b.card ?? null,
    p_admin_key: adminKey(), p_cores: b.cores ?? [],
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

/** The screenshot published with a build, as a data URL, or null. */
export async function getCard(id: number): Promise<string | null> { return rest("rpc/build_card", { p_id: id }); }

export async function reportBuild(id: number): Promise<boolean> { return rest("rpc/report_build", { p_id: id }); }

/** "Frostbite Barrett" -> { weapon: "Barrett", skin: "Frostbite" }. */
export function splitName(name: string): { weapon: string | null; skin: string | null } {
  const n = name.trim();
  const w = WEAPONS.find((x) => new RegExp(`(^|\\s)${x.replace("-", "\\-")}$`, "i").test(n));
  if (!w) return { weapon: null, skin: null };
  return { weapon: w, skin: n.slice(0, n.length - w.length).trim() || null };
}

export function toSnapshot(b: CommunityBuild) {
  return { name: b.weapon, label: `${b.skin ? b.skin + " " : ""}${b.weapon} (${b.player})`, rarity: b.rarity, owner: b.player,
    values: b.stats, cores: b.cores ?? [], absent: ["piercing", "bounce", "drop_chance", "gold_drop"].filter((k) => !(k in b.stats)) };
}

// Moderation, for the owner of the database. The key never leaves this computer except to call these functions.
export function adminKey(): string | null {
  const k = app.state?.settings?.admin_key;
  return typeof k === "string" && k.length >= 32 ? k : null;
}
export async function adminCheck(key: string): Promise<boolean> { return rest("rpc/admin_check", { p_key: key }); }
export async function adminList(): Promise<CommunityBuild[]> { return rest("rpc/admin_list", { p_key: adminKey() }); }
export async function adminDelete(id: number): Promise<boolean> { return rest("rpc/admin_delete", { p_id: id, p_key: adminKey() }); }
export async function adminHide(id: number, hidden: boolean): Promise<boolean> {
  return rest("rpc/admin_set_hidden", { p_id: id, p_hidden: hidden, p_key: adminKey() });
}
export async function adminSetCard(id: number, card: string): Promise<boolean> {
  return rest("rpc/admin_set_card", { p_id: id, p_card: card, p_key: adminKey() });
}
export async function adminCard(id: number): Promise<string | null> { return rest("rpc/admin_card", { p_id: id, p_key: adminKey() }); }

// Feedback: anyone can send, only the admin key can read.
export type FeedbackKind = "bug" | "idea" | "other";
export interface Feedback {
  id: number; created_at: string; kind: FeedbackKind; rating: number | null; message: string; contact: string | null;
  platform: string | null; app_version: string | null; lang: string | null; done: boolean;
}
export async function sendFeedback(f: { kind: FeedbackKind; message: string; rating: number | null; contact: string | null;
  platform: "web" | "windows"; lang: string }): Promise<boolean> {
  return rest("rpc/send_feedback", { p_kind: f.kind, p_message: f.message, p_rating: f.rating, p_contact: f.contact,
    p_platform: f.platform, p_version: "1.0.0-alpha.1", p_lang: f.lang });
}
export async function adminFeedback(): Promise<Feedback[]> { return rest("rpc/admin_feedback", { p_key: adminKey() }); }
export async function adminFeedbackDone(id: number, done: boolean): Promise<boolean> {
  return rest("rpc/admin_feedback_done", { p_id: id, p_done: done, p_key: adminKey() });
}
export async function adminFeedbackDelete(id: number): Promise<boolean> {
  return rest("rpc/admin_feedback_delete", { p_id: id, p_key: adminKey() });
}
