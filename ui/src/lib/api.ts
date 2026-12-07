// Accès au moteur : dans l'application, via Tauri ; dans un navigateur (développement), via le serveur local.
type Json = any;

export async function call<T = Json>(cmd: string, args: Json = {}): Promise<T> {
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
