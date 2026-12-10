// Partner servers shown on the Partners page. To add one: put its logo in ui/public/partners/ and add an entry here.
export interface Partner {
  name: string;
  logo: string; // file in ui/public/partners/
  invite: string; // https://discord.gg/... only
  text: { en: string; fr: string };
}

export const PARTNERS: Partner[] = [
  {
    name: "OCT | Zombie Castle Defense",
    logo: "oct.webp",
    invite: "https://discord.gg/G9SCZ5h5N",
    text: {
      en: "A competitive Zombie Castle Defense clan with an active community. Free and paid carries (paid with tokens gifted in the game).",
      fr: "Un clan compétitif de Zombie Castle Defense avec une communauté active. Carries gratuites et payantes (payées en tokens offerts dans le jeu).",
    },
  },
];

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
