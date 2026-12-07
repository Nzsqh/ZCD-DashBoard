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

export async function readCard(image: Blob): Promise<CardReading> {
  const w = await getWorker();
  const { data } = await w.recognize(image);
  return parseCard(data.text);
}

/** Shrinks a screenshot to a WebP small enough to store with a public build. */
export async function compress(image: Blob, maxChars = 380_000): Promise<string> {
  const bmp = await createImageBitmap(image);
  for (const [width, q] of [[1100, 0.8], [900, 0.7], [700, 0.6]] as const) {
    const scale = Math.min(1, width / bmp.width);
    const c = document.createElement("canvas");
    c.width = Math.round(bmp.width * scale); c.height = Math.round(bmp.height * scale);
    c.getContext("2d")!.drawImage(bmp, 0, 0, c.width, c.height);
    const url = c.toDataURL("image/webp", q);
    if (url.startsWith("data:image/webp") && url.length <= maxChars) return url;
  }
  throw new Error("image too large");
}
