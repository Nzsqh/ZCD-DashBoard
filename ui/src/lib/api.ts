// Calls the engine: through Tauri in the desktop app, in WebAssembly in the web version,
// through the dev server otherwise.
type Json = any;

export const WEB = import.meta.env.VITE_TARGET === "web";

export async function call<T = Json>(cmd: string, args: Json = {}): Promise<T> {
  if (WEB) {
    const { engineCall } = await import("./engine");
    return engineCall<T>(cmd, args);
  }
  const w = window as any;
  if (w.__TAURI_INTERNALS__) {
    const { invoke } = await import("@tauri-apps/api/core");
    return invoke<T>("call", { cmd, args });
  }
  const r = await fetch(`/api/${cmd}`, { method: "POST", body: JSON.stringify(args) });
  const j = await r.json();
  if (!r.ok) throw new Error(j.error ?? r.statusText);
  return j as T;
}
