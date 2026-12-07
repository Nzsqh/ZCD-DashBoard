<script lang="ts">
  import { call } from "../lib/api";
  import { refresh } from "../lib/store.svelte";
  import { t, lang } from "../lib/i18n.svelte";
  import Boosts from "../lib/Boosts.svelte";

  let boosts: string[] = $state([]);
  let examples = $state(true);
  let busy = $state(false);
  async function go() {
    busy = true;
    await call("onboard", { language: lang.code, boosts, examples });
    await refresh();
  }
</script>

<div class="veil">
  <div class="card" role="dialog" aria-modal="true" aria-labelledby="wt">
    <div class="top">
      <h1 id="wt">{t("welcome")}</h1>
      <div class="lang">
        <button class:on={lang.code === "fr"} onclick={() => (lang.code = "fr")}>FR</button>
        <button class:on={lang.code === "en"} onclick={() => (lang.code = "en")}>EN</button>
      </div>
    </div>
    <p class="muted">{t("welcome_sub")}</p>
    <h2>{t("gamepasses")}</h2>
    <Boosts bind:value={boosts} />
    <label class="check"><input type="checkbox" bind:checked={examples} /> {t("examples")}</label>
    <div class="end">
      <span class="faint">{t("passive")}</span>
      <button class="primary" disabled={busy} onclick={go}>{t("continue")}</button>
    </div>
  </div>
</div>

<style>
  .veil { position: fixed; inset: 0; background: rgba(10, 12, 15, 0.78); display: grid; place-items: center; z-index: 50; padding: 1rem; }
  .card { width: min(640px, 100%); background: var(--steel-1); border: 1px solid var(--rule); border-radius: 8px; padding: 2rem 2.2rem;
    animation: rise 0.35s ease-out; }
  @keyframes rise { from { opacity: 0; transform: translateY(8px); } }
  .top { display: flex; justify-content: space-between; align-items: center; }
  .lang { display: flex; gap: 0.3rem; }
  .lang button { padding: 0.3rem 0.6rem; background: transparent; color: var(--muted); }
  .lang button.on { color: var(--text); border-color: var(--brass); }
  .card :global(.boosts) { grid-template-columns: repeat(5, 1fr); }
  @media (max-width: 600px) { .card :global(.boosts) { grid-template-columns: repeat(3, 1fr); } }
  h2 { margin: 1.6rem 0 0.8rem; }
  .check { display: flex; gap: 0.6rem; align-items: center; margin-top: 1.4rem; }
  .end { display: flex; justify-content: space-between; align-items: center; margin-top: 1.8rem; gap: 1rem; }
</style>
