import { call } from "./api";
import { lang } from "./i18n.svelte";
import { settings } from "./format.svelte";

export const app = $state({
  loaded: false,
  error: "",
  page: "home" as "home" | "mine" | "build" | "community" | "forge" | "codex" | "partners" | "settings",
  state: null as any,
  feedback: false, // the feedback form is open
});

export async function refresh() {
  try {
    app.state = await call("state");
    const s = app.state.settings;
    if (s.language === "en" || s.language === "fr") lang.code = s.language;
    settings.notation = s.notation === "fr" ? "fr" : "game";
    app.loaded = true;
    app.error = "";
  } catch (e: any) {
    app.error = String(e?.message ?? e);
  }
}

export async function setSetting(key: string, value: unknown) {
  await call("set_setting", { key, value });
  await refresh();
}
