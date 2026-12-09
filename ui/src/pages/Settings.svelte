<script lang="ts">
  import { app, setSetting } from "../lib/store.svelte";
  import { t, lang } from "../lib/i18n.svelte";
  import Info from "../lib/Info.svelte";
  import Boosts from "../lib/Boosts.svelte";
  import { adminCheck, adminKey, configured } from "../lib/community";
  import { WEB } from "../lib/api";
  import { refresh } from "../lib/store.svelte";
  import AdminFeedback from "../lib/AdminFeedback.svelte";

  let dataMsg = $state("");
  async function saveCopy() {
    const { exportData } = await import("../lib/engine");
    const blob = new Blob([await exportData()], { type: "application/json" });
    const a = document.createElement("a");
    a.href = URL.createObjectURL(blob);
    a.download = `zcd-analytics-${new Date().toISOString().slice(0, 10)}.json`;
    a.click();
    setTimeout(() => URL.revokeObjectURL(a.href), 1000);
  }
  async function loadCopy(e: Event) {
    const f = (e.target as HTMLInputElement).files?.[0];
    (e.target as HTMLInputElement).value = "";
    if (!f) return;
    const { importData } = await import("../lib/engine");
    try {
      const text = await f.text();
      if (!JSON.parse(text)?.tables) throw new Error("bad");
      await importData(text);
      await refresh();
      dataMsg = t("data_loaded");
    } catch { dataMsg = t("data_bad"); }
  }

  let keyText = $state("");
  let keyErr = $state("");
  let busy = $state(false);
  async function enableAdmin() {
    keyErr = ""; busy = true;
    try {
      if (await adminCheck(keyText.trim())) { await setSetting("admin_key", keyText.trim()); keyText = ""; }
      else keyErr = t("admin_refused");
    } catch (e: any) { keyErr = String(e.message ?? e); }
    busy = false;
  }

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
    <h2>{t("boss_range")}<Info text={t("boss_range_info")} /></h2>
    <div class="seg">
      {#each [["near", "range_near"], ["mid", "range_mid"], ["far", "range_far"]] as [v, key]}
        <button class:on={(model.range ?? "mid") === v} onclick={() => setSetting("dps_model", { ...model, range: v })}>{t(key as any)}</button>
      {/each}
    </div>
    <label class="check" style="margin-top: 0.8rem">
      <input type="checkbox" checked={model.combo !== false} onchange={(e) => setSetting("dps_model", { ...model, combo: (e.target as HTMLInputElement).checked })} />
      {t("combo_on")}<Info text={t("combo_on_info")} />
    </label>
  </section>

  <section>
    <label class="check">
      <input type="checkbox" checked={gsTank} onchange={(e) => setSetting("dps_model", { ...model, giant_slayer_vs_tank: (e.target as HTMLInputElement).checked })} />
      {t("gs_tank")}<Info text={t("gs_tank_info")} />
    </label>
  </section>


  {#if WEB}
    <section>
      <h2>{t("my_data")}</h2>
      <p class="muted note">{t("my_data_info")}</p>
      <div class="row">
        <button onclick={saveCopy}>{t("data_save")}</button>
        <label class="file">{t("data_load")}<input type="file" accept="application/json,.json" onchange={loadCopy} /></label>
        {#if dataMsg}<span class="muted">{dataMsg}</span>{/if}
      </div>
    </section>
  {/if}

  {#if configured}
    <section>
      <h2>{t("fb_title")}</h2>
      <p class="muted note">{t("fb_sub")}</p>
      <button onclick={() => (app.feedback = true)}>{t("fb_open")}</button>
    </section>

    <section>
      <h2>{t("admin")}<Info text={t("admin_info")} /></h2>
      {#if adminKey()}
        <div class="row">
          <span class="ok">{t("admin_on")}</span>
          <button class="ghost" onclick={() => setSetting("admin_key", null)}>{t("admin_off")}</button>
        </div>
        <AdminFeedback />
      {:else}
        <div class="row">
          <input type="password" bind:value={keyText} placeholder={t("admin_key")} aria-label={t("admin_key")} autocomplete="off" style="width: 22rem; max-width: 100%" />
          <button onclick={enableAdmin} disabled={busy || keyText.trim().length < 32}>{t("admin_enable")}</button>
          {#if keyErr}<span class="err">{keyErr}</span>{/if}
        </div>
      {/if}
    </section>
  {/if}
</div>

<style>
  .rows { display: grid; gap: 2.2rem; max-width: 720px; margin-top: 1.6rem; }
  h2 { margin-bottom: 0.8rem; }
  .seg { display: inline-flex; max-width: 100%; border: 1px solid var(--rule); border-radius: 6px; overflow: hidden; }
  .seg button { border: 0; border-radius: 0; background: transparent; color: var(--muted); padding: 0.5rem 1rem; }
  .seg button + button { border-left: 1px solid var(--rule); }
  .seg button.on { background: var(--steel-2); color: var(--text); box-shadow: inset 0 -2px var(--brass); }
  .check { display: flex; align-items: center; gap: 0.6rem; }
  .row { display: flex; align-items: center; gap: 0.7rem; flex-wrap: wrap; }
  .ok { color: var(--good); }
  .err { color: var(--bad); }
  .note { margin: 0 0 0.8rem; max-width: 60ch; }
  .file { position: relative; overflow: hidden; display: inline-block; font: 500 var(--step-0) var(--f-body); background: var(--steel-2);
    border: 1px solid var(--rule); border-radius: 6px; padding: 0.45rem 0.9rem; cursor: pointer; }
  .file:hover { border-color: #46505e; }
  .file:focus-within { outline: 2px solid var(--brass); outline-offset: 2px; }
  .file input { position: absolute; inset: 0; opacity: 0; cursor: pointer; }
</style>
