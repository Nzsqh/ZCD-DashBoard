<script lang="ts">
  import { app, setSetting } from "../lib/store.svelte";
  import { t, lang } from "../lib/i18n.svelte";
  import Info from "../lib/Info.svelte";
  import Boosts from "../lib/Boosts.svelte";

  let boosts: string[] = $state([...(app.state?.settings?.boosts ?? [])]);
  const model = $derived(app.state?.settings?.model ?? {});
  const gsTank = $derived(model.giant_slayer_vs_tank === true);
</script>

<h1>{t("settings_title")}</h1>

<div class="rows">
  <section>
    <h2>{t("language")}</h2>
    <div class="seg">
      <button class:on={lang.code === "fr"} onclick={() => setSetting("language", "fr")}>Français</button>
      <button class:on={lang.code === "en"} onclick={() => setSetting("language", "en")}>English</button>
    </div>
  </section>

  <section>
    <h2>{t("gamepasses")}</h2>
    <Boosts bind:value={boosts} onchange={(v) => setSetting("boosts", v)} />
  </section>

  <section>
    <h2>{t("notation")}</h2>
    <div class="seg">
      <button class:on={app.state?.settings?.notation !== "fr"} onclick={() => setSetting("notation", "game")}>{t("notation_game")}</button>
      <button class:on={app.state?.settings?.notation === "fr"} onclick={() => setSetting("notation", "fr")}>{t("notation_fr")}</button>
    </div>
  </section>

  <section>
    <label class="check">
      <input type="checkbox" checked={gsTank} onchange={(e) => setSetting("dps_model", { ...model, giant_slayer_vs_tank: (e.target as HTMLInputElement).checked })} />
      {t("gs_tank")}<Info text={t("gs_tank_info")} />
    </label>
  </section>

</div>

<style>
  .rows { display: grid; gap: 2.2rem; max-width: 720px; margin-top: 1.6rem; }
  h2 { margin-bottom: 0.8rem; }
  .seg { display: inline-flex; border: 1px solid var(--rule); border-radius: 6px; overflow: hidden; }
  .seg button { border: 0; border-radius: 0; background: transparent; color: var(--muted); padding: 0.5rem 1rem; }
  .seg button + button { border-left: 1px solid var(--rule); }
  .seg button.on { background: var(--steel-2); color: var(--text); box-shadow: inset 0 -2px var(--brass); }
  .check { display: flex; align-items: center; gap: 0.6rem; }
</style>
