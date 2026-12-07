import { lang } from "./i18n.svelte";

const GAME: [string, number][] = [["Dc", 1e33], ["No", 1e30], ["Oc", 1e27], ["Sp", 1e24], ["Sx", 1e21], ["Qi", 1e18],
  ["Qa", 1e15], ["T", 1e12], ["B", 1e9], ["M", 1e6], ["K", 1e3]];
const FR: [string, number][] = [["Qd", 1e24], ["Td", 1e21], ["Tn", 1e18], ["Bd", 1e15], ["Bn", 1e12], ["Md", 1e9], ["M", 1e6], ["k", 1e3]];

export const settings = $state({ notation: "game" as "game" | "fr" });

function dec(s: string) { return lang.code === "fr" ? s.replace(".", ",") : s; }

/** 2243936853 -> "2.24 B" ("2,24 B" in French). */
export function big(v: number | null | undefined, digits = 2): string {
  if (v == null || !isFinite(v)) return "—";
  const a = Math.abs(v);
  if (a >= 1e36) return dec(v.toExponential(digits));
  const units = settings.notation === "fr" ? FR : GAME;
  for (const [u, f] of units) if (a >= f) return `${dec((v / f).toFixed(digits))} ${u}`;
  return a >= 100 || Number.isInteger(v) ? Math.round(v).toLocaleString(lang.code === "fr" ? "fr-FR" : "en-US") : dec(v.toFixed(digits));
}

export function pct(v: number | null | undefined, digits = 1): string {
  if (v == null || !isFinite(v)) return "—";
  if (v > 0 && v < 0.01) return "< " + dec("0.01") + " %";
  return `${dec(v.toFixed(digits))} %`;
}

export function signed(v: number | null | undefined, digits = 1): string {
  if (v == null || !isFinite(v)) return "—";
  return (v > 0 ? "+" : "") + pct(v, digits);
}

/** Reads numbers as the game prints them: 47,245 / 1.5M / 8433.3M / 0,16. */
export function parseGame(text: string): number | null {
  let s = text.trim().replace(/^[×xX+]/, "").replace(/[\s%\u00a0]/g, "").replace(/\/min$/i, "").replace(/(\d)s$/i, "$1");
  if (!s) return null;
  const m = s.match(/^(-?[\d.,]+)([a-zA-Z]{1,2})?$/);
  if (!m) return null;
  let [, num, suf] = m;
  const mult: Record<string, number> = { k: 1e3, m: 1e6, b: 1e9, t: 1e12, qa: 1e15, qi: 1e18, md: 1e9 };
  const f = suf ? mult[suf.toLowerCase()] : 1;
  if (!f) return null;
  const commas = (num.match(/,/g) || []).length, dots = (num.match(/\./g) || []).length;
  if (commas && dots) num = num.lastIndexOf(".") > num.lastIndexOf(",") ? num.replace(/,/g, "") : num.replace(/\./g, "").replace(",", ".");
  else if (commas) {
    const parts = num.split(",");
    num = commas > 1 || (parts[1].length === 3 && !["", "0"].includes(parts[0]) && !suf) ? num.replace(/,/g, "") : num.replace(",", ".");
  }
  const v = parseFloat(num);
  return isFinite(v) ? v * f : null;
}

export function seconds(s: number | null | undefined): string {
  if (s == null || !isFinite(s)) return "—";
  if (s < 60) return `${dec(s.toFixed(2))} s`;
  const m = Math.floor(s / 60), r = Math.round(s % 60);
  if (m < 60) return `${m} min ${String(r).padStart(2, "0")}`;
  return `${Math.floor(m / 60)} h ${String(m % 60).padStart(2, "0")}`;
}

/** Ratio as "×2.35", or "×0.013" when small. */
export function ratio(v: number | null | undefined): string {
  if (v == null || !isFinite(v)) return "—";
  if (v > 0 && v < 0.001) return "< ×" + dec("0.001");
  return "×" + dec(v >= 0.1 ? v.toFixed(2) : v.toPrecision(2));
}
