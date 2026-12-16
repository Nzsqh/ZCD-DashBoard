// Partner servers shown on the Partners page. To add one: put its logo in ui/public/partners/ and add an entry here.
export interface Partner {
  name: string;
  logo: string; // file in ui/public/partners/
  invite: string; // https://discord.gg/... only
  text: { en: string; fr: string };
}

export const PARTNERS: Partner[] = [];

/** Opens a partner's Discord invite: in the browser on the web, in the default browser from the desktop app. */
export async function openInvite(url: string) {
  if (!/^https:\/\/discord\.gg\/[A-Za-z0-9-]+$/.test(url)) return;
  const w = window as any;
  if (w.__TAURI_INTERNALS__) {
    await w.__TAURI_INTERNALS__.invoke("open_invite", { url });
  } else {
    window.open(url, "_blank", "noopener");
  }
}
