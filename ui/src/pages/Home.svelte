<script lang="ts">
  import { statName, gameName } from "../lib/stats.svelte";
  import { app } from "../lib/store.svelte";
  import { t, lang } from "../lib/i18n.svelte";
  import { big, pct, signed, ratio } from "../lib/format.svelte";
  import { rarityColor, rarityName } from "../lib/rarity";
  import Info from "../lib/Info.svelte";
  import Announcements from "../lib/Announcements.svelte";
  import { onMount } from "svelte";
  import { loadCores, coreName, coreValue } from "../lib/cores.svelte";
  onMount(loadCores);

  const st = $derived(app.state);
  const ref = $derived(st?.reference);
  const d = $derived(st?.dps);
  const levers = $derived((st?.levers ?? []) as { key: string; gain_pct: number }[]);
  const maxGain = $derived(Math.max(1, ...levers.map((l) => l.gain_pct)));
  const coreOptions = $derived((st?.core_options ?? []) as { key: string; value: number; gain_pct: number }[]);
  const coreMax = $derived(Math.max(1, ...coreOptions.map((c) => c.gain_pct)));
  const coreShare = $derived(d && d.boss_dps > 0 ? d.boss_dps / (d.sustained_dps * d.boss_multiplier) : 1);
</script>

{#if !ref}
  <section class="empty">
    <h1>{t("no_build")}</h1>
    <button class="primary" onclick={() => (app.page = "mine")}>{t("no_build_cta")}</button>
  </section>
  <div class="solo"><Announcements /></div>
{:else}
  <section class="hero" style="--frame: {rarityColor(ref.rarity ?? 'Common')}">
    <div class="weapon">
      <h1 class="wname">{ref.name}</h1>
      <span class="rar">{rarityName(ref.rarity ?? "", lang.code)}</span>
    </div>
    <div class="figure">
      <span class="value num">{big(d?.boss_dps)}</span>
      <span class="label">{t("boss_dps")}<Info text={t("boss_dps_info")} /></span>
    </div>
    <dl class="side">
      <div><dt>{t("normal_dps")}</dt><dd class="num">{big(d?.sustained_dps)}</dd></div>
      <div><dt>{t("burst_dps")}</dt><dd class="num">{big(d?.burst_dps)}</dd></div>
      <div><dt>{t("uptime")}<Info text={t("uptime_info")} /></dt><dd class="num">{pct((d?.uptime ?? 0) * 100)}</dd></div>
    </dl>
  </section>

  <div class="cols">
    <div class="main">
    <section class="levers">
      <h2>{t("next_upgrade")}<Info text={t("next_upgrade_info")} /></h2>
      <ol>
        {#each levers as l, i}
          <li class:top={i === 0}>
            <span class="stat" title={gameName(l.key)}>{statName(l.key)}</span>
            <span class="bar"><span style="width: {(Math.max(0, l.gain_pct) / maxGain) * 100}%"></span></span>
            <span class="gain num">{signed(l.gain_pct)}</span>
          </li>
        {/each}
      </ol>
    </section>

    <section class="levers">
      <h2>{t("best_core")} (T{st.core_tier})<Info text={t("best_core_info")} /></h2>
      {#if (ref.cores ?? []).length}
        <p class="faint now">{t("cores_now")}: <span class="num">{ratio(coreShare)}</span>{#if d?.burn_dps > 0}, {t("burn_dps")} <span class="num">{big(d.burn_dps)}</span>{/if}</p>
      {/if}
      {#if coreOptions.length}
        <ol>
          {#each coreOptions as c, i}
            <li class:top={i === 0}>
              <span class="stat">{coreName(c.key)} <span class="faint">{coreValue(c.key, st.core_tier)}</span></span>
              <span class="bar"><span style="width: {(c.gain_pct / coreMax) * 100}%"></span></span>
              <span class="gain num">{signed(c.gain_pct)}</span>
            </li>
          {/each}
        </ol>
      {:else}
        <p class="faint">{t("best_core_none")}</p>
      {/if}
    </section>
    </div>
    <Announcements />
  </div>
{/if}

<style>
  .solo { max-width: 34rem; margin-top: 1.5rem; }
  .empty { display: grid; gap: 1rem; justify-items: start; padding-top: 3rem; }
  .hero { display: grid; grid-template-columns: minmax(0, 1fr) auto; grid-template-areas: "weapon side" "figure side";
    gap: 0.25rem 3rem; padding: 1.6rem 1.8rem 1.8rem; background: var(--steel-1); border: 1px solid var(--rule);
    border-radius: 12px; position: relative; overflow: hidden; }
  .hero::before { content: ""; position: absolute; left: 0; top: 0; bottom: 0; width: 5px; background: var(--frame); }
  .weapon { grid-area: weapon; display: flex; align-items: baseline; gap: 0.8rem; }
  .wname { font-size: var(--step-2); }
  .rar { font: 600 var(--step-0) var(--f-cond); background: var(--frame); -webkit-background-clip: text; background-clip: text; color: transparent; }
  .figure { grid-area: figure; display: grid; align-self: end; }
  .value { font-size: clamp(3rem, 7vw, 5.5rem); font-weight: 700; line-height: 0.95; letter-spacing: -0.01em; }
  .label { color: var(--muted); margin-top: 0.4rem; }
  .side { grid-area: side; margin: 0; display: grid; grid-template-columns: repeat(2, minmax(9rem, auto)); gap: 1.1rem 2rem; align-content: center; }
  .side div { display: grid; gap: 0.1rem; }
  dt { color: var(--muted); font-size: var(--step--1); }
  dd { margin: 0; font-size: var(--step-2); font-weight: 600; }
  .cols { display: grid; grid-template-columns: minmax(0, 720px) minmax(16rem, 24rem); gap: 2rem 3rem; align-items: start; margin-top: 2.2rem; }
  .levers { max-width: 720px; }
  .levers + .levers { margin-top: 2.2rem; }
  ol { list-style: none; margin: 0.9rem 0 0; padding: 0; display: grid; gap: 0.55rem; }
  .now { margin: 0.5rem 0 0; }
  li { display: grid; grid-template-columns: 12rem 1fr 4.5rem; align-items: center; gap: 1rem; color: var(--muted); }
  li.top { color: var(--text); }
  .bar { height: 8px; background: var(--steel-2); border-radius: 4px; overflow: hidden; }
  .bar span { display: block; height: 100%; background: #5b6372; border-radius: 4px; }
  li.top .bar span { background: var(--brass); }
  .gain { text-align: right; font-size: var(--step-1); }
  @media (max-width: 980px) {
    .hero { grid-template-columns: 1fr; grid-template-areas: "weapon" "figure" "side"; }
    .side { margin-top: 1.4rem; }
  }
  @media (max-width: 1180px) { .cols { grid-template-columns: minmax(0, 1fr); } }
</style>
