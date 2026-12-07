<script lang="ts">
  import { onMount } from "svelte";
  import { call } from "../lib/api";
  import { app, refresh } from "../lib/store.svelte";
  import { t } from "../lib/i18n.svelte";
  import { big, pct, signed, parseGame, seconds, ratio } from "../lib/format.svelte";
  import Info from "../lib/Info.svelte";
  import { configured, publish, splitName, WEAPONS, type Role } from "../lib/community";
  import { parseRarity, RARITIES, rarityColor, rarityName } from "../lib/rarity";
  import { lang } from "../lib/i18n.svelte";

  const FIELDS = [
    ["damage", "Damage", ""], ["fire_rate", "Fire Rate", "/min"], ["magazine", "Magazine", ""], ["reload", "Reload", "s"],
    ["crit_chance", "Crit Chance", "%"], ["crit_damage", "Crit Damage", "×"], ["double_shot", "Double Shot", "%"],
    ["giant_slayer", "Giant Slayer", "%"], ["accuracy", "Accuracy", ""], ["bounce", "Bounce", "%"],
    ["piercing", "Piercing", "%"], ["drop_chance", "Drop Chance", "%"], ["gold_drop", "Gold Drop", "%"],
  ] as const;

  let name = $state("");
  let rarity = $state("");
  let raw: Record<string, string> = $state({});
  let result: any = $state(null);
  let refDps = $state(0);
  let snaps: any[] = $state([]);
  let cmpId: number | null = $state(null);
  let cmp: any = $state(null);
  let goalStat = $state("damage");
  let goalText = $state("10B");
  let goal: number | null | undefined = $state(undefined);
  let savedMsg = $state("");

  function snapshot() {
    const values: Record<string, number> = {};
    for (const [k] of FIELDS) { const v = parseGame(raw[k] ?? ""); if (v != null) values[k] = v; }
    return { name: name || "Weapon", label: name, rarity: parseRarity(rarity) ?? (rarity || null), owner: "me", taken_at: new Date().toISOString(),
             score: null, values, absent: FIELDS.map((f) => f[0]).filter((k) => !(k in values)), id: null };
  }

  async function recompute() { result = await call("compute", { snapshot: snapshot() }); goal = undefined; }

  onMount(async () => {
    const r = app.state?.reference;
    if (r) {
      name = r.name; rarity = r.rarity ?? "";
      for (const [k] of FIELDS) raw[k] = r.values[k] != null ? String(r.values[k]) : "";
      refDps = app.state.dps?.boss_dps ?? 0;
    }
    snaps = await call("snapshots");
    await recompute();
  });

  async function save() {
    await call("save_snapshot", { snapshot: snapshot() });
    savedMsg = t("saved");
    snaps = await call("snapshots");
    await refresh();
    refDps = app.state.dps?.boss_dps ?? 0;
    setTimeout(() => (savedMsg = ""), 2500);
  }

  let pubOpen = $state(false);
  let player = $state(app.state?.settings?.community_player ?? "");
  let role: Role = $state("boss");
  let note = $state("");
  let pubMsg = $state(""), pubErr = $state("");
  let pubWeapon = $state<string>("Pistol");
  let pubSkin = $state("");
  let pubRarity = $state(RARITIES.length - 1);
  function openPublish() {
    pubOpen = !pubOpen;
    if (!pubOpen) return;
    const s = splitName(name);
    pubWeapon = s.weapon ?? pubWeapon;
    pubSkin = s.skin ?? "";
    const r = parseRarity(rarity);
    if (r) pubRarity = RARITIES.indexOf(r);
  }
  const pubRar = $derived(RARITIES[pubRarity]);
  async function doPublish() {
    pubErr = "";
    try {
      await publish({ player: player.trim(), weapon: pubWeapon, skin: pubSkin.trim() || null, rarity: pubRar, role, stats: snapshot().values, note: note.trim() || null });
      pubMsg = t("c_published"); pubOpen = false; note = "";
      setTimeout(() => (pubMsg = ""), 3000);
    } catch (e: any) { pubErr = String(e.message ?? e); }
  }

  async function compare() {
    const ref = app.state?.reference;
    cmp = cmpId && ref?.id ? await call("compare", { a: ref.id, b: cmpId }) : null;
  }

  async function solve() {
    const target = parseGame(goalText);
    goal = target ? await call("required", { snapshot: snapshot(), stat: goalStat, target }) : undefined;
  }

  const b = $derived(result?.dps);
  const delta = $derived(refDps > 0 && b ? (b.boss_dps / refDps - 1) * 100 : null);
  const FACTOR: Record<string, string> = { damage: "f_damage", fire_rate: "f_fire_rate", crit: "f_crit", double_shot: "f_double_shot",
    uptime: "f_uptime", giant_slayer: "f_giant_slayer" };
</script>

<div class="layout">
  <section class="stats">
    <h1>{t("edit_stats")}</h1>
    <div class="ident">
      <input bind:value={name} placeholder="Pistol" aria-label={t("w_name")} />
      <input bind:value={rarity} placeholder="Ethereal" aria-label={t("w_rarity")} />
    </div>
    <div class="grid">
      {#each FIELDS as [k, label, unit]}
        <label>
          <span>{label}</span>
          <span class="field">
            <input class="num" bind:value={raw[k]} oninput={recompute} inputmode="decimal" placeholder="—" />
            <span class="unit">{unit}</span>
          </span>
        </label>
      {/each}
    </div>
    <div class="actions">
      <button class="primary" onclick={save}>{t("save_as")}</button>
      {#if configured}<button onclick={openPublish} aria-expanded={pubOpen}>{t("c_publish")}</button>{/if}
      {#if savedMsg}<span class="ok">{savedMsg}</span>{/if}
      {#if pubMsg}<span class="ok">{pubMsg}</span>{/if}
    </div>
    {#if pubOpen}
      <div class="pub">
        <h2>{t("c_publish_title")}</h2>
        <label><span>{t("c_player")}</span><input bind:value={player} maxlength="24" /></label>
        <label><span>{t("c_weapon")}</span>
          <span class="two">
            <select bind:value={pubWeapon}>{#each WEAPONS as w}<option>{w}</option>{/each}</select>
            <input bind:value={pubSkin} maxlength="32" placeholder={t("c_skin")} aria-label={t("c_skin")} />
          </span></label>
        <label><span>{t("w_rarity")}</span>
          <span class="rarity">
            <span class="chip" style="--rc: {rarityColor(pubRar)}">{rarityName(pubRar, lang.code)}</span>
            <input type="range" min="0" max={RARITIES.length - 1} step="1" bind:value={pubRarity}
              style="--rc: {rarityColor(pubRar)}" aria-valuetext={rarityName(pubRar, lang.code)} />
          </span></label>
        <label><span>{t("c_role")}</span>
          <select bind:value={role}>
            <option value="boss">{t("c_role_boss")}</option><option value="farm">{t("c_role_farm")}</option><option value="hybrid">{t("c_role_hybrid")}</option>
          </select></label>
        <label><span>{t("c_note")}</span><input bind:value={note} maxlength="140" /></label>
        <p class="faint small">{t("c_public")}</p>
        <div class="actions">
          <button class="primary" onclick={doPublish} disabled={player.trim().length < 2}>{t("c_publish")}</button>
          {#if pubErr}<span class="err">{pubErr}</span>{/if}
        </div>
      </div>
    {/if}
  </section>

  <section class="out">
    <div class="headline">
      <span class="num value">{big(b?.boss_dps)}</span>
      <span class="muted">{t("boss_dps")}</span>
      {#if delta != null && Math.abs(delta) > 0.005}
        <span class="delta num" class:up={delta > 0}>{signed(delta)}</span>
      {/if}
    </div>
    <dl>
      <div><dt>{t("normal_dps")}</dt><dd class="num">{big(b?.sustained_dps)}</dd></div>
      <div><dt>{t("crit_hit")}</dt><dd class="num">{big(b?.crit_hit_damage)}</dd></div>
      <div><dt>{t("projectiles_s")}</dt><dd class="num">{big(b?.projectiles_per_second, 1)}</dd></div>
      <div><dt>{t("firing")}</dt><dd class="num">{seconds(b?.firing_time)}</dd></div>
      <div><dt>{t("reload")}</dt><dd class="num">{pct((b?.reload_loss ?? 0) * 100)}</dd></div>
      <div><dt>{t("crit")}</dt><dd class="num">×{big(b?.crit_multiplier)}</dd></div>
    </dl>

    <div class="block">
      <h2>{t("goal")}<Info text={t("goal_info")} /></h2>
      <div class="row">
        <select bind:value={goalStat}>
          {#each ["damage", "crit_damage", "giant_slayer", "double_shot", "fire_rate", "magazine", "reload"] as k}
            <option value={k}>{FIELDS.find((f) => f[0] === k)?.[1]}</option>
          {/each}
        </select>
        <input class="num" bind:value={goalText} style="width: 7rem" aria-label={t("goal")} />
        <button onclick={solve}>=</button>
        {#if goal === null}<span class="muted">{t("unreachable")}</span>
        {:else if goal !== undefined}<span>{t("goal_needed")} <strong class="num">{big(goal)}</strong></span>{/if}
      </div>
    </div>

    <div class="block">
      <h2>{t("compare_with")}</h2>
      <select bind:value={cmpId} onchange={compare}>
        <option value={null}>—</option>
        {#each snaps as s}
          {#if s.snapshot.id !== app.state?.reference?.id}
            <option value={s.snapshot.id}>{s.snapshot.label || s.snapshot.name} ({big(s.dps.boss_dps)})</option>
          {/if}
        {/each}
      </select>
      {#if cmp}
        <p class="ratio"><span class="num">{ratio(cmp.b.boss_dps / cmp.a.boss_dps)}</span>
          <span class="muted">{t("gap")}</span><Info text={t("gap_info")} /></p>
        <ul class="factors">
          {#each cmp.factors as f}
            <li>
              <span>{t(FACTOR[f.key] as any)}</span>
              <span class="num" class:up={f.ratio > 1.0001} class:down={f.ratio < 0.9999}>{ratio(f.ratio)}</span>
            </li>
          {/each}
        </ul>
      {/if}
    </div>
  </section>
</div>

<style>
  .layout { display: grid; grid-template-columns: minmax(300px, 380px) 1fr; gap: 2.5rem; align-items: start; }
  .ident { display: grid; grid-template-columns: 1fr 1fr; gap: 0.5rem; margin: 1rem 0 1.2rem; }
  .grid { display: grid; gap: 0.35rem; }
  label { display: grid; grid-template-columns: 1fr 9.5rem; align-items: center; gap: 0.75rem; color: var(--muted); }
  .field { position: relative; }
  .field input { width: 100%; text-align: right; padding-right: 2.2rem; }
  .unit { position: absolute; right: 0.6rem; top: 50%; transform: translateY(-50%); color: var(--faint); font-size: var(--step--1); }
  .actions { margin-top: 1.2rem; display: flex; align-items: center; gap: 1rem; }
  .ok { color: var(--good); }
  .err { color: var(--bad); }
  .pub { margin-top: 1.2rem; padding: 1rem 1.2rem; border: 1px solid var(--brass); border-radius: 6px; display: grid; gap: 0.5rem; }
  .pub h2 { margin: 0 0 0.3rem; }
  .pub label { grid-template-columns: 6rem 1fr; }
  .pub input, .pub select { width: 100%; }
  .small { font-size: var(--step--1); margin: 0.2rem 0 0; }
  .two { display: grid; grid-template-columns: 7rem 1fr; gap: 0.5rem; }
  .rarity { display: grid; gap: 0.7rem; justify-items: start; padding-top: 0.2rem; }
  .rarity input[type="range"] { appearance: none; width: 100%; min-width: 0; height: 6px; border-radius: 3px; padding: 0; border: 0;
    background: linear-gradient(90deg, var(--r-common), var(--r-uncommon), var(--r-rare), var(--r-epic), var(--r-legendary), var(--r-mythic),
      var(--r-ancient), var(--r-celestial), var(--r-immortal), var(--r-supreme), var(--r-eternal), var(--r-divine), var(--r-cosmic),
      var(--r-transcendent), var(--r-ethereal)); }
  .rarity input[type="range"]::-webkit-slider-thumb { appearance: none; width: 16px; height: 16px; border-radius: 50%;
    background: var(--rc); border: 2px solid var(--text); cursor: pointer; }
  .rarity input[type="range"]::-moz-range-thumb { width: 14px; height: 14px; border-radius: 50%; background: var(--rc); border: 2px solid var(--steel-0); }
  .chip { position: relative; padding: 0.25rem 0.6rem 0.25rem 1.3rem; border: 1px solid var(--rule); border-radius: 5px; font-weight: 600; }
  .chip::before { content: ""; position: absolute; left: 0.5rem; top: 50%; width: 8px; height: 8px; margin-top: -4px; border-radius: 2px; background: var(--rc); }
  .headline { display: flex; align-items: baseline; gap: 0.9rem; flex-wrap: wrap; }
  .value { font-size: clamp(2.6rem, 5vw, 4.2rem); font-weight: 700; line-height: 1; }
  .delta { font-size: var(--step-1); color: var(--bad); }
  .delta.up { color: var(--good); }
  dl { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: 1rem 1.5rem; margin: 1.6rem 0 0; padding: 1.2rem 0;
    border-top: 1px solid var(--rule); border-bottom: 1px solid var(--rule); }
  dl div { display: grid; }
  dt { color: var(--muted); font-size: var(--step--1); }
  dd { margin: 0; font-size: var(--step-1); font-weight: 600; }
  .block { margin-top: 1.8rem; }
  .block h2 { margin-bottom: 0.7rem; }
  .row { display: flex; align-items: center; gap: 0.6rem; flex-wrap: wrap; }
  .ratio { display: flex; align-items: baseline; gap: 0.6rem; margin: 1rem 0 0.5rem; }
  .ratio .num { font-size: var(--step-2); font-weight: 600; }
  .factors { list-style: none; padding: 0; margin: 0; max-width: 420px; display: grid; gap: 0.35rem; }
  .factors li { display: flex; justify-content: space-between; color: var(--muted); }
  .up { color: var(--good); }
  .down { color: var(--bad); }
  @media (max-width: 980px) { .layout { grid-template-columns: 1fr; } dl { grid-template-columns: repeat(2, 1fr); } }
</style>
