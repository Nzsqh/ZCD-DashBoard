// Reads a weapon card from a screenshot: OCR runs locally (Tesseract), then each stat line is matched by its label.
import { parseGame } from "./format.svelte";
import { WEAPONS } from "./community";

export interface CardReading { weapon: string | null; skin: string | null; values: Record<string, number>; text: string }

// Order matters: "Crit Damage" must be tried before "Damage".
const LABELS: [string, RegExp][] = [
  ["crit_damage", /crit\s*dam[a-z]*/i], ["crit_chance", /crit\s*chan[a-z]*/i], ["double_shot", /double\s*sh[o0]t/i],
  ["giant_slayer", /giant\s*slay[a-z]*/i], ["fire_rate", /fire\s*rate/i], ["drop_chance", /drop\s*chan[a-z]*/i],
  ["gold_drop", /gold\s*drop/i], ["damage", /damage/i], ["magazine", /magazine/i], ["reload", /reload/i],
  ["accuracy", /accuracy/i], ["bounce", /bounce/i], ["piercing", /piercing/i],
];
const NUMBER = /[x×+]?\d[\d.,\s]*\d?\s*(%|\/min|s\b)?/gi;

export function parseCard(text: string): CardReading {
  const values: Record<string, number> = {};
  for (const line of text.split("\n")) {
    for (const [key, re] of LABELS) {
      const m = line.match(re);
      if (!m || key in values) continue;
      const rest = line.slice((m.index ?? 0) + m[0].length);
      const nums = rest.match(NUMBER);
      const v = nums ? parseGame(nums[nums.length - 1].replace(/\s+(?=\d)/g, "")) : null;
      if (v != null) values[key] = v;
      break;
    }
  }
  let weapon: string | null = null, skin: string | null = null;
  for (const line of text.split("\n").slice(0, 4)) {
    const w = WEAPONS.find((x) => new RegExp(`\\b${x.replace("-", "\\-")}\\b`, "i").test(line));
    if (!w) continue;
    weapon = w;
    const before = line.slice(0, line.search(new RegExp(w.replace("-", "\\-"), "i"))).replace(/[^A-Za-z\s'-]/g, "").trim();
    skin = before.split(/\s+/).filter((x) => x.length > 1).slice(-2).join(" ") || null;
    break;
  }
  return { weapon, skin, values, text };
}

let worker: Promise<any> | null = null;
function getWorker() {
  if (!worker) {
    const base = new URL("ocr/", document.baseURI).href;
    worker = import("tesseract.js").then(({ createWorker }) =>
      createWorker("eng", 1, { workerPath: base + "worker.min.js", corePath: base, langPath: base, gzip: true, cacheMethod: "none" }));
  }
  return worker;
}

/**
 * Two passes: the whole image first, to find where the stat lines are; then that area alone, enlarged 4x
 * with more contrast and read as one block of text. Small digits ("311", "110") are only reliable in the second pass.
 */
export async function readCard(image: Blob): Promise<CardReading> {
  const w = await getWorker();
  await w.setParameters({ tessedit_pageseg_mode: "3" });
  const { data } = await w.recognize(image, {}, { text: true, blocks: true });
  const first = parseCard(data.text);

  const lines: any[] = (data.blocks ?? []).flatMap((b: any) => b.paragraphs.flatMap((p: any) => p.lines));
  const hits = lines.filter((l) => LABELS.some(([, re]) => re.test(l.text)));
  if (hits.length < 3) return first;
  const bmp = await createImageBitmap(image);
  const x0 = Math.max(0, Math.min(...hits.map((l) => l.bbox.x0)) - 40);
  const y0 = Math.max(0, Math.min(...hits.map((l) => l.bbox.y0)) - 20);
  const x1 = bmp.width; // values sit to the right of the labels
  const y1 = Math.min(bmp.height, Math.max(...hits.map((l) => l.bbox.y1)) + 20);
  const scale = Math.min(4, 3000 / (x1 - x0));
  const c = document.createElement("canvas");
  c.width = Math.round((x1 - x0) * scale); c.height = Math.round((y1 - y0) * scale);
  const ctx = c.getContext("2d")!;
  ctx.imageSmoothingQuality = "high";
  ctx.drawImage(bmp, x0, y0, x1 - x0, y1 - y0, 0, 0, c.width, c.height);
  contrast(ctx, c.width, c.height);
  await w.setParameters({ tessedit_pageseg_mode: "6" });
  const second = parseCard((await w.recognize(c)).data.text);
  await w.setParameters({ tessedit_pageseg_mode: "3" });
  const values = { ...first.values };
  for (const [k, v] of Object.entries(second.values)) {
    const f = first.values[k];
    // The enlarged pass sometimes loses a decimal point ("0.32" read as "32"): keep the first reading then.
    const lostPoint = f != null && !Number.isInteger(f) && Number.isInteger(v) && Math.abs(Math.log10(v / f) % 1) < 1e-9;
    if (!lostPoint && !(k === "reload" && v > 10)) values[k] = v;
  }
  // Reload is always a few tenths of a second: "32" is "0.32" with the point lost.
  if (values.reload != null && values.reload >= 10 && Number.isInteger(values.reload)) {
    values.reload = values.reload / 10 ** String(values.reload).length;
  }
  return { ...first, values };
}

/** Grayscale, then stretch the darkest and lightest tones to black and white. */
function contrast(ctx: CanvasRenderingContext2D, w: number, h: number) {
  const img = ctx.getImageData(0, 0, w, h);
  const d = img.data;
  let lo = 255, hi = 0;
  for (let i = 0; i < d.length; i += 4) {
    const v = (d[i] * 299 + d[i + 1] * 587 + d[i + 2] * 114) / 1000;
    d[i] = v; if (v < lo) lo = v; if (v > hi) hi = v;
  }
  const k = hi > lo ? 255 / (hi - lo) : 1;
  for (let i = 0; i < d.length; i += 4) { const v = (d[i] - lo) * k; d[i] = d[i + 1] = d[i + 2] = v; }
  ctx.putImageData(img, 0, 0);
}

/** Shrinks a screenshot to a WebP (or a JPEG where the browser can't write WebP, as on iPhone)
 *  small enough to store with a public build. */
export async function compress(image: Blob, maxChars = 380_000): Promise<string> {
  const bmp = await createImageBitmap(image);
  for (const [width, q] of [[1100, 0.8], [900, 0.7], [700, 0.6], [600, 0.5]] as const) {
    const scale = Math.min(1, width / bmp.width);
    const c = document.createElement("canvas");
    c.width = Math.round(bmp.width * scale); c.height = Math.round(bmp.height * scale);
    c.getContext("2d")!.drawImage(bmp, 0, 0, c.width, c.height);
    for (const type of ["image/webp", "image/jpeg"]) {
      const url = c.toDataURL(type, q);
      if (url.startsWith(`data:${type};`) && url.length <= maxChars) return url;
    }
  }
  throw new Error("image too large");
}
