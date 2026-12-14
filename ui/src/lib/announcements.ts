// Updates shown on the Home page, newest first. Add a new entry at the top for each release.
export interface Announcement {
  date: string; // YYYY-MM-DD
  version: string;
  title: { en: string; fr: string };
  items: { en: string; fr: string }[];
}

export const ANNOUNCEMENTS: Announcement[] = [
  {
    date: "2026-12-14",
    version: "1.0.0-alpha.2",
    title: { en: "New rarities, feedback and a web version", fr: "Nouvelles raretés, avis et version web" },
    items: [
      { en: "Primordial and Sacred rarities, above Ethereal: in your builds, the Players filter and the Forge, with the first world 9 forge readings.",
        fr: "Raretés Primordial et Sacred, au-dessus d'Ethereal : dans tes builds, le filtre des joueurs et la Forge, avec les premiers relevés de forge du monde 9." },
      { en: "Give feedback: tell us about a bug, an idea or your opinion from the menu.",
        fr: "Donne ton avis : un bug, une idée ou ton ressenti, depuis le menu." },
      { en: "Web version for phones and any computer, no install.",
        fr: "Version web pour téléphone et tout ordinateur, sans installation." },
      { en: "Partners section, starting with the OCT Discord server.",
        fr: "Section Partenaires, avec le serveur Discord OCT pour commencer." },
      { en: "Stat names in French, and screenshots from iPhone can be published.",
        fr: "Noms des stats en français, et les captures d'iPhone peuvent être publiées." },
    ],
  },
];
