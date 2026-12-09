// The web version: the same engine as the desktop app, compiled to WebAssembly (crate `web`),
// with the player's data kept in this browser (IndexedDB).
type Exports = {
  memory: WebAssembly.Memory;
  zcd_alloc(len: number): number;
  zcd_free(ptr: number, len: number): void;
  zcd_out_ptr(): number;
  zcd_out_len(): number;
  zcd_open(ptr: number, len: number): number;
  zcd_call(cmd: number, cmdLen: number, args: number, argsLen: number): number;
  zcd_save(): number;
};

const enc = new TextEncoder();
const dec = new TextDecoder();
const DB = "zcd-analytics";
const KEY = "data";

let ready: Promise<Exports> | null = null;

function idb(): Promise<IDBDatabase> {
  return new Promise((ok, fail) => {
    const r = indexedDB.open(DB, 1);
    r.onupgradeneeded = () => r.result.createObjectStore("kv");
    r.onsuccess = () => ok(r.result);
    r.onerror = () => fail(r.error);
  });
}

async function readSaved(): Promise<string> {
  try {
    const db = await idb();
    return await new Promise((ok) => {
      const r = db.transaction("kv").objectStore("kv").get(KEY);
      r.onsuccess = () => ok(typeof r.result === "string" ? r.result : "");
      r.onerror = () => ok("");
    });
  } catch {
    return "";
  }
}

async function writeSaved(text: string): Promise<void> {
  const db = await idb();
  await new Promise<void>((ok, fail) => {
    const tx = db.transaction("kv", "readwrite");
    tx.objectStore("kv").put(text, KEY);
    tx.oncomplete = () => ok();
    tx.onerror = () => fail(tx.error);
  });
}

function run(ex: Exports, f: (...a: number[]) => number, ...texts: string[]): string {
  const bufs = texts.map((t) => {
    const b = enc.encode(t);
    const p = ex.zcd_alloc(b.length);
    new Uint8Array(ex.memory.buffer, p, b.length).set(b);
    return [p, b.length] as const;
  });
  const code = f(...bufs.flat());
  // The memory may have grown during the call: read through a fresh view.
  const out = dec.decode(new Uint8Array(ex.memory.buffer, ex.zcd_out_ptr(), ex.zcd_out_len()).slice());
  for (const [p, n] of bufs) ex.zcd_free(p, n);
  if (code !== 0) throw new Error(out);
  return out;
}

async function load(): Promise<Exports> {
  const url = `${import.meta.env.BASE_URL}engine/zcd.wasm`;
  const { instance } = await WebAssembly.instantiateStreaming(fetch(url), {}).catch(async () => {
    // Some hosts serve .wasm without its content type.
    const bytes = await (await fetch(url)).arrayBuffer();
    return WebAssembly.instantiate(bytes, {});
  });
  const ex = instance.exports as unknown as Exports;
  const saved = await readSaved();
  try {
    run(ex, ex.zcd_open, saved);
  } catch (e) {
    console.error("Saved data could not be read; starting fresh.", e);
    run(ex, ex.zcd_open, "");
  }
  // Ask the browser not to clear this site's data when space runs low.
  navigator.storage?.persist?.().catch(() => {});
  return ex;
}

let timer: ReturnType<typeof setTimeout> | undefined;
function scheduleSave(ex: Exports) {
  clearTimeout(timer);
  timer = setTimeout(() => {
    writeSaved(run(ex, ex.zcd_save)).catch((e) => console.error("Could not save", e));
  }, 250);
}

// Commands that only read; everything else is saved right after.
const READ_ONLY = new Set(["state", "snapshots", "compute", "compute_many", "compare", "compare_raw", "forge", "knowledge",
  "get_setting", "runs", "attachments", "stack", "required"]);

export async function engineCall<T>(cmd: string, args: unknown): Promise<T> {
  ready ??= load();
  const ex = await ready;
  const out = run(ex, ex.zcd_call, cmd, JSON.stringify(args ?? {}));
  if (!READ_ONLY.has(cmd)) scheduleSave(ex);
  return JSON.parse(out) as T;
}

/** Everything this browser holds, to keep as a file. */
export async function exportData(): Promise<string> {
  ready ??= load();
  const ex = await ready;
  return run(ex, ex.zcd_save);
}

/** Replaces this browser's data with a file made by `exportData`. */
export async function importData(text: string): Promise<void> {
  ready ??= load();
  const ex = await ready;
  run(ex, ex.zcd_open, text);
  await writeSaved(run(ex, ex.zcd_save));
}
