<script lang="ts">
  import { onMount, onDestroy } from "svelte";
  import { call } from "../lib/api";
  import { refresh } from "../lib/store.svelte";
  import { t, WORLD } from "../lib/i18n.svelte";
  import { big, pct, parseGame } from "../lib/format.svelte";
  import Info from "../lib/Info.svelte";

  let data: any = $state({ runs: [], zones: [] });
  let started: number | null = $state(null);
  let now = $state(Date.now());
  let tick: any;
  let world = $state("Monde 8"), difficulty = $state("Hard"), gold = $state(""), bosses = $state(""), victory = $state("yes"), minutes = $state("");
  let pending = $state(false);
  let err = $state("");

  async function load() { data = await call("runs"); }
  onMount(() => { load(); tick = setInterval(() => (now = Date.now()), 500); });
  onDestroy(() => clearInterval(tick));

  const elapsed = $derived(started ? (now - started) / 1000 : 0);
  const clock = (s: number) => `${Math.floor(s / 60)}:${String(Math.floor(s % 60)).padStart(2, "0")}`;

  function toggle() {
    if (started) { minutes = (elapsed / 60).toFixed(1); started = null; pending = true; }
    else { started = Date.now(); pending = false; }
  }
  async function save() {
    const g = parseGame(gold), d = parseFloat(minutes.replace(",", ".")) * 60;
    if (g == null) { err = t("gold"); return; }
    if (!(d > 0)) { err = t("duration"); return; }
    await call("add_run", { run: { id: null, world, difficulty, duration_s: d, gold: g, bosses: parseInt(bosses) || 0,
      victory: victory === "?" ? null : victory === "yes", build: "", source: started ? "chrono" : "saisie" } });
    gold = bosses = minutes = err = ""; pending = false;
    await load(); await refresh();
  }
  const recent = $derived(data.runs.slice().reverse().slice(0, 8));
</script>

<div class="layout">
  <section class="timer">
    <h1>{t("farm_title")}</h1>
    <div class="clock num" class:live={started}>{clock(elapsed)}</div>
    <button class="primary big" onclick={toggle}>{started ? t("stop") : t("start")}</button>
    <p class="faint soon">{t("auto_gold_soon")}</p>
  </section>

  <section class="entry" class:active={pending}>
    <h2>{t("add_run")}</h2>
    <div class="form">
      <label><span>{t("world")}</span>
        <select bind:value={world}>{#each [1,2,3,4,5,6,7,8] as n}<option value={`Monde ${n}`}>{WORLD(n)}</option>{/each}</select></label>
      <label><span>{t("difficulty")}</span>
        <select bind:value={difficulty}>{#each ["Easy", "Normal", "Hard", "Nightmare"] as d}<option>{d}</option>{/each}</select></label>
      <label><span>{t("duration")}</span><span class="field"><input class="num" bind:value={minutes} inputmode="decimal" /><span class="unit">min</span></span></label>
      <label><span>{t("gold")}</span><input class="num" bind:value={gold} placeholder="1.2B" /></label>
      <label><span>{t("bosses")}</span><input class="num" bind:value={bosses} inputmode="numeric" /></label>
      <label><span>{t("victory")}</span>
        <select bind:value={victory}><option value="yes">{t("yes")}</option><option value="no">{t("no")}</option><option value="?">?</option></select></label>
    </div>
    <div class="actions"><button class="primary" onclick={save}>{t("add_run")}</button>{#if err}<span class="err">{err} ?</span>{/if}</div>
  </section>
</div>

<section class="zones">
  <h2>{t("zones")}<Info text={t("zones_info")} /></h2>
  {#if data.zones.length === 0}
    <p class="muted">{t("no_runs")}</p>
  {:else}
    <table>
      <thead><tr><th></th><th class="r">{t("gold_h")}</th><th class="r">{t("floor")}</th><th class="r">{t("success")}</th><th class="r">{t("runs")}</th></tr></thead>
      <tbody>
        {#each data.zones as z, i}
          <tr class:top={i === 0 && z.reliable}>
            <td>{WORLD(+z.world.replace(/\D/g, ""))} <span class="faint">{z.difficulty}</span></td>
            <td class="r num">{big(z.gold_per_hour)}</td>
            <td class="r num">{z.lower_bound != null ? big(z.lower_bound) : "—"}</td>
            <td class="r num">{z.success != null ? pct(z.success * 100, 0) : "—"}</td>
            <td class="r num" class:faint={!z.reliable}>{z.runs}{z.reliable ? "" : " / 5"}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}

  {#if recent.length}
    <h2 class="sp">{t("recent")}</h2>
    <ul class="recent">
      {#each recent as r}
        <li><span>{WORLD(+r.world.replace(/\D/g, ""))} <span class="faint">{r.difficulty}</span></span>
          <span class="num">{big(r.gold)}</span><span class="num faint">{Math.round(r.duration_s / 60)} min</span></li>
      {/each}
    </ul>
  {/if}
</section>

<style>
  .layout { display: grid; grid-template-columns: 300px 1fr; gap: 3rem; align-items: start; }
  .clock { font-size: clamp(3.4rem, 7vw, 5.4rem); font-weight: 700; line-height: 1; margin: 1.4rem 0 1.2rem; color: var(--faint); }
  .clock.live { color: var(--text); }
  .big { padding: 0.75rem 2.2rem; font-size: var(--step-1); }
  .soon { margin-top: 1.4rem; max-width: 30ch; font-size: var(--step--1); }
  .entry { padding: 1.4rem 1.6rem; border: 1px solid var(--rule); border-radius: 6px; transition: border-color 0.3s; }
  .entry.active { border-color: var(--brass); }
  .form { display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 0.6rem 1.6rem; margin-top: 1rem; }
  label { display: grid; gap: 0.25rem; color: var(--muted); font-size: var(--step--1); }
  label input, label select { width: 100%; }
  .field { position: relative; }
  .unit { position: absolute; right: 0.6rem; top: 50%; transform: translateY(-50%); color: var(--faint); }
  .actions { margin-top: 1.2rem; display: flex; gap: 1rem; align-items: center; }
  .err { color: var(--bad); }
  .zones { margin-top: 2.8rem; max-width: 760px; }
  table { width: 100%; border-collapse: collapse; margin-top: 0.8rem; }
  th { font-weight: 500; color: var(--faint); font-size: var(--step--1); text-align: left; padding-bottom: 0.4rem; }
  td { padding: 0.5rem 0; border-top: 1px solid var(--rule); }
  .r { text-align: right; }
  tr.top td:first-child { box-shadow: inset 3px 0 var(--brass); padding-left: 0.7rem; }
  .sp { margin-top: 2.2rem; }
  .recent { list-style: none; padding: 0; margin: 0.7rem 0 0; display: grid; gap: 0.3rem; }
  .recent li { display: grid; grid-template-columns: 1fr 7rem 5rem; gap: 1rem; }
  .recent li .num { text-align: right; }
  @media (max-width: 900px) { .layout { grid-template-columns: 1fr; } }
</style>
