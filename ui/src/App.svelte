<script lang="ts">
  import { onMount } from "svelte";
  import { app, refresh, setSetting } from "./lib/store.svelte";
  import { t, lang } from "./lib/i18n.svelte";
  import Home from "./pages/Home.svelte";
  import Build from "./pages/Build.svelte";
  import Forge from "./pages/Forge.svelte";
  import Codex from "./pages/Codex.svelte";
  import Partners from "./pages/Partners.svelte";
  import Community from "./pages/Community.svelte";
  import Settings from "./pages/Settings.svelte";
  import Welcome from "./pages/Welcome.svelte";
  import Feedback from "./lib/Feedback.svelte";
  import { configured } from "./lib/community";
  const FB_ICON = "M3.5 4.5h13v9h-7l-3.5 3v-3h-2.5z";
  const PARTNERS_ICON = "M2.5 8.5 6 5l3 1.5L12 5l5.5 3.5M2.5 8.5 6 12M17.5 8.5 14 12M6 12l2.2 2.2a1.2 1.2 0 0 0 1.7 0L14 10.2M8 10l2.5 2.5M10 8.5l2.5 2.5";

  onMount(refresh);

  const NAV = [
    { id: "home", key: "nav_home", d: "M3 10.5 10 4l7 6.5V17h-4.5v-4h-5v4H3z" },
    { id: "mine", key: "nav_mine", d: "M3 12h9l2-3h3M3 12v3h4M12 12l1 3" },
    { id: "build", key: "nav_build", d: "M10 3v9M6 8l4 4 4-4M4 16h12" },
    { id: "community", key: "nav_community", d: "M7 9a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5zM2.5 16c0-2.5 2-4.5 4.5-4.5s4.5 2 4.5 4.5M13.5 9a2 2 0 1 0 0-4M14.5 11.6c1.8.4 3 2 3 4.4" },
    { id: "forge", key: "nav_forge", d: "M4 8h12l-2 4H6zM8 12v4M12 12v4M6 16h8M10 3v3" },
    { id: "codex", key: "nav_codex", d: "M4 4h5a2 2 0 0 1 2 2v10a2 2 0 0 0-2-2H4zM16 4h-5" },
    { id: "partners", key: "nav_partners", d: PARTNERS_ICON },
  ] as const;
</script>

<div class="shell">
  <header class="top">
    <div class="mark"><span class="logo">ZCD</span><span class="sub">Analytics</span></div>
    {#if configured}
      <button class="fb-top" onclick={() => (app.feedback = true)} aria-label={t("fb_open")} title={t("fb_open")}>
        <svg viewBox="0 0 20 20" aria-hidden="true"><path d={FB_ICON} /></svg><span class="tlabel">{t("fb_open_short")}</span>
      </button>
    {/if}
    <button class="fb-top p-top" class:on={app.page === "partners"} onclick={() => (app.page = "partners")}>
      <svg viewBox="0 0 20 20" aria-hidden="true"><path d={PARTNERS_ICON} /></svg>{t("nav_partners")}
    </button>
    <div class="lang" role="group" aria-label={t("language")}>
      {#each [["en", "EN"], ["fr", "FR"]] as [code, label]}
        <button class:on={lang.code === code} aria-pressed={lang.code === code}
          onclick={() => { lang.code = code as "en" | "fr"; setSetting("language", code); }}>{label}</button>
      {/each}
    </div>
  </header>
  <nav aria-label="Navigation">
    <div class="mark">
      <span class="logo">ZCD</span>
      <span class="sub">Analytics</span>
    </div>
    {#each NAV as n}
      <button class="nav n-{n.id}" class:on={app.page === n.id} onclick={() => (app.page = n.id)} aria-current={app.page === n.id}>
        <svg viewBox="0 0 20 20" aria-hidden="true"><path d={n.d} /></svg>
        <span class="long">{t(n.key)}</span><span class="short">{t(`${n.key}_short` as any)}</span>
      </button>
    {/each}
    <div class="spacer"></div>
    {#if configured}
      <button class="nav fb" onclick={() => (app.feedback = true)}>
        <svg viewBox="0 0 20 20" aria-hidden="true"><path d={FB_ICON} /></svg>
        <span class="long">{t("fb_open")}</span>
      </button>
    {/if}
    <button class="nav" class:on={app.page === "settings"} onclick={() => (app.page = "settings")}>
      <svg viewBox="0 0 20 20" aria-hidden="true"><circle cx="10" cy="10" r="2.6" /><path d="M10 2.5v2.2M10 15.3v2.2M2.5 10h2.2M15.3 10h2.2M4.7 4.7l1.6 1.6M13.7 13.7l1.6 1.6M4.7 15.3l1.6-1.6M13.7 6.3l1.6-1.6" /></svg>
      <span class="long">{t("nav_settings")}</span><span class="short">{t("nav_settings_short")}</span>
    </button>
    <div class="lang" role="group" aria-label={t("language")}>
      {#each [["en", "EN"], ["fr", "FR"]] as [code, label]}
        <button class:on={lang.code === code} aria-pressed={lang.code === code}
          onclick={() => { lang.code = code as "en" | "fr"; setSetting("language", code); }}>{label}</button>
      {/each}
    </div>
    <p class="passive">{t("passive")}</p>
  </nav>

  <main>
    {#if app.error}
      <p class="error">{app.error}</p>
    {:else if !app.loaded}
      <p class="muted">…</p>
    {:else if app.page === "home"}<Home />
    {:else if app.page === "mine"}<Build mode="mine" />
    {:else if app.page === "build"}<Build mode="publish" />
    {:else if app.page === "community"}<Community />
    {:else if app.page === "forge"}<Forge />
    {:else if app.page === "codex"}<Codex />
    {:else if app.page === "partners"}<Partners />
    {:else}<Settings />{/if}
  </main>
</div>

{#if app.loaded && app.state?.first_run}<Welcome />{/if}
{#if app.feedback}<Feedback onclose={() => (app.feedback = false)} />{/if}

<style>
  .shell { display: grid; grid-template-columns: 196px 1fr; height: 100vh; }
  nav { display: flex; flex-direction: column; gap: 2px; padding: 1.25rem 0.75rem; border-right: 1px solid var(--rule); background: var(--steel-1); }
  .mark { display: flex; align-items: baseline; gap: 0.4rem; padding: 0 0.6rem 1.4rem; }
  .logo { font: 700 1.55rem/1 var(--f-cond); letter-spacing: 0.04em; color: var(--text); }
  .sub { font: 500 0.95rem var(--f-cond); color: var(--brass); }
  .nav { display: flex; align-items: center; gap: 0.7rem; width: 100%; text-align: left; background: transparent; border: none;
    border-radius: 6px; padding: 0.55rem 0.6rem; color: var(--muted); font: 500 var(--step-0) var(--f-body); position: relative; }
  .nav:hover { color: var(--text); background: var(--steel-2); }
  .nav.on { color: var(--text); background: var(--steel-2); }
  .nav.on::before { content: ""; position: absolute; left: -0.75rem; top: 8px; bottom: 8px; width: 3px; border-radius: 0 2px 2px 0; background: var(--brass); }
  svg { width: 18px; height: 18px; fill: none; stroke: currentColor; stroke-width: 1.5; stroke-linecap: round; stroke-linejoin: round; flex: none; }
  .spacer { flex: 1; }
  .lang { display: flex; gap: 0.3rem; margin: 0.6rem 0.6rem 0; }
  .lang button { flex: 1; padding: 0.3rem 0; font-size: var(--step--1); background: transparent; color: var(--muted); border: 1px solid var(--rule); border-radius: 5px; }
  .lang button.on { color: var(--text); border-color: var(--brass); }
  .passive { margin: 0.8rem 0.6rem 0; font-size: var(--step--1); color: var(--faint); line-height: 1.35; }
  main { overflow-y: auto; padding: 2rem 2.4rem 3rem; }
  .error { color: var(--bad); }
  .top { display: none; }
  .fb-top { display: inline-flex; align-items: center; gap: 0.35rem; margin-right: 0.4rem; padding: 0.3rem 0.55rem;
    background: transparent; color: var(--muted); font-size: var(--step--1); }
  .fb-top:first-of-type { margin-left: auto; }
  .fb-top.on { color: var(--brass); border-color: var(--brass); }
  .short { display: none; }
  @media (max-width: 760px) {
    .shell { grid-template-columns: 1fr; grid-template-rows: auto 1fr auto; height: 100dvh; }
    .top { display: flex; align-items: center; justify-content: space-between; padding: 0.6rem 1rem;
      padding-top: max(0.6rem, env(safe-area-inset-top)); border-bottom: 1px solid var(--rule); background: var(--steel-1); }
    .top .mark { padding: 0; }
    .shell > * { min-width: 0; }
    .top .lang button { padding: 0.3rem 0.55rem; }
  }
  @media (max-width: 430px) {
    .top .sub { display: none; }
    .fb-top .tlabel { display: none; }
  }
  @media (max-width: 760px) {
    .top .lang { margin: 0; }
    .top .lang button { padding: 0.3rem 0.7rem; }
    nav { grid-row: 3; flex-direction: row; gap: 0; padding: 0.25rem 0.25rem max(0.25rem, env(safe-area-inset-bottom));
      border-right: none; border-top: 1px solid var(--rule); }
    nav > .mark, nav > .lang, .spacer, .passive, .nav.fb, .nav.n-partners { display: none; }
    .nav { flex: 1 1 0; min-width: 0; flex-direction: column; gap: 0.2rem; padding: 0.45rem 0.1rem; text-align: center;
      font-size: 0.6875rem; line-height: 1.1; border-radius: 8px; }
    .nav.on { background: transparent; color: var(--brass); }
    .nav.on::before { display: none; }
    .long { display: none; }
    .short { display: block; max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
    svg { width: 21px; height: 21px; }
    main { grid-row: 2; padding: 1.1rem 1rem 2rem; }
  }
</style>
