<script lang="ts">
  import { statName, gameName } from "../lib/stats.svelte";
  // Phones and tablets: no dragging or pasting, the zone opens the photo picker.
  const touch = typeof matchMedia !== "undefined" && matchMedia("(pointer: coarse)").matches;
  import { onMount, onDestroy } from "svelte";
  import { call } from "../lib/api";
  import { app, refresh, setSetting } from "../lib/store.svelte";
  import { t, lang } from "../lib/i18n.svelte";
  import { big, pct, signed, parseGame, seconds, ratio } from "../lib/format.svelte";
  import Info from "../lib/Info.svelte";
  import { configured, mine, publish, removeBuild, splitName, WEAPONS, type Role } from "../lib/community";
  import { parseRarity, RARITIES, rarityColor, rarityName } from "../lib/rarity";
  import { compress, readCard } from "../lib/card";
  import { cores, loadCores, coreName, coreValue, coreDef, TIER_COLOR, type CoreSlot } from "../lib/cores.svelte";

  // "mine": the player's own current build, shown on Home. "publish": any player's build (a clanmate...), published as is.
  let { mode = "mine" }: { mode?: "mine" | "publish" } = $props();
  // The page is mounted once per mode, so reading it once is enough.
  // svelte-ignore state_referenced_locally
  const mine_ = mode === "mine";

  const FIELDS = [
    ["damage", "Damage", ""], ["fire_rate", "Fire Rate", "/min"], ["magazine", "Magazine", ""], ["reload", "Reload", "s"],
    ["crit_chance", "Crit Chance", "%"], ["crit_damage", "Crit Damage", "×"], ["double_shot", "Double Shot", "%"],
    ["giant_slayer", "Giant Slayer", "%"], ["accuracy", "Accuracy", ""], ["bounce", "Bounce", "%"],
    ["piercing", "Piercing", "%"], ["drop_chance", "Drop Chance", "%"], ["gold_drop", "Gold Drop", "%"],
  ] as const;

  let weapon = $state<string>("Pistol");
  let skin = $state("");
  let rarityIdx = $state(RARITIES.indexOf("Ethereal"));
  const rarity = $derived(RARITIES[rarityIdx]);
  const name = $derived(`${skin.trim() ? skin.trim() + " " : ""}${weapon}`);
  let raw: Record<string, string> = $state({});
  let slots: CoreSlot[] = $state([]);
  const MAX_CORES = 7; // one per attachment
  let result: any = $state(null);
  let refDps = $state(0);
  let snaps: any[] = $state([]);
  let cmpId: number | null = $state(null);
  let cmp: any = $state(null);
  let goalStat = $state("damage");
  let goalText = $state("10B");
  let goal: number | null | undefined = $state(undefined);
  let msg = $state(""), err = $state("");

  // Screenshot of the weapon card
  let shot: Blob | null = $state(null);
  let shotUrl = $state("");
  let reading = $state(false);
  let readCount: number | null = $state(null);
  let dragging = $state(false);
  let fileInput: HTMLInputElement;
  let savedCard: string | null = $state(null); // screenshot kept with the saved build

  // Visibility and the fields needed to publish
  // My build stays on this computer; publishing happens on the Publish a build page.
  const isPublic = !mine_;
  let player = $state(mine_ ? app.state?.settings?.community_player ?? "" : "");
  let role: Role = $state("boss");
  let note = $state("");

  function snapshot() {
    const values: Record<string, number> = {};
    for (const [k] of FIELDS) { const v = parseGame(raw[k] ?? ""); if (v != null) values[k] = v; }
    return { name, cores: slots.map((c) => ({ ...c })), label: mine_ ? name : `${name} (${player.trim()})`, rarity, owner: mine_ ? "me" : player.trim() || "?", taken_at: new Date().toISOString(),
             score: null, values, absent: FIELDS.map((f) => f[0]).filter((k) => !(k in values)), id: null };
  }

  async function recompute() { result = await call("compute", { snapshot: snapshot() }); goal = undefined; }

  async function useImage(file: Blob | null | undefined) {
    if (!file || !file.type.startsWith("image/")) return;
    shot = file; err = ""; readCount = null;
    if (shotUrl) URL.revokeObjectURL(shotUrl);
    shotUrl = URL.createObjectURL(file);
    reading = true;
    try {
      const card = await readCard(file);
      if (card.weapon) weapon = card.weapon;
      if (card.skin) skin = card.skin;
      for (const [k] of FIELDS) raw[k] = card.values[k] != null ? String(card.values[k]) : "";
      readCount = Object.keys(card.values).length;
      await recompute();
    } catch (e: any) { err = t("card_unreadable"); }
    reading = false;
  }
  const onPaste = (e: ClipboardEvent) => {
    const item = Array.from(e.clipboardData?.items ?? []).find((i) => i.type.startsWith("image/"));
    if (item) useImage(item.getAsFile());
  };

  onMount(async () => {
    window.addEventListener("paste", onPaste);
    loadCores();
    const r = app.state?.reference;
    refDps = app.state?.dps?.boss_dps ?? 0;
    if (r && mine_) {
      const sp = splitName(r.name);
      weapon = sp.weapon ?? weapon; skin = sp.skin ?? "";
      const rr = parseRarity(r.rarity ?? "");
      if (rr) rarityIdx = RARITIES.indexOf(rr);
      for (const [k] of FIELDS) raw[k] = r.values[k] != null ? String(r.values[k]) : "";
      slots = (r.cores ?? []).map((c: CoreSlot) => ({ ...c }));
      refDps = app.state.dps?.boss_dps ?? 0;
      savedCard = await call("get_setting", { key: `card_${r.id}` });
      if (savedCard) shotUrl = savedCard;
    }
    snaps = await call("snapshots");
    await recompute();
  });
  onDestroy(() => { window.removeEventListener("paste", onPaste); if (shotUrl) URL.revokeObjectURL(shotUrl); });

  function reset() {
    shot = null; shotUrl = ""; savedCard = null; readCount = null; skin = ""; player = ""; note = ""; slots = [];
    for (const [k] of FIELDS) raw[k] = "";
  }

  async function save() {
    err = "";
    const snap = snapshot();
    const savedId: number = await call("save_snapshot", { snapshot: snap });
    const card = shot ? await compress(shot).catch(() => null) : savedCard;
    if (card) { await call("set_setting", { key: `card_${savedId}`, value: card }); savedCard = card; }
    // One published build per player and weapon: saving the same one again replaces it, another player's is added.
    const key = `${player.trim().toLowerCase()}|${weapon}|${skin.trim().toLowerCase()}`;
    const published: Record<string, number> = { ...(app.state?.settings?.community_published ?? {}) };
    if (configured && isPublic) {
      try {
        const old = published[key];
        if (old != null && mine().includes(old)) await removeBuild(old).catch(() => false);
        published[key] = await publish({ player: player.trim(), weapon, skin: skin.trim() || null, rarity, role,
          stats: snap.values, note: note.trim() || null, card, cores: snap.cores });
        await setSetting("community_published", published);
        msg = t("c_published");
        if (!mine_) { reset(); }
      } catch (e: any) { err = String(e.message ?? e); }
    } else msg = t("saved");
    snaps = await call("snapshots");
    await refresh();
    refDps = app.state.dps?.boss_dps ?? 0;
    setTimeout(() => (msg = ""), 3000);
  }

  const label = (s: any) => (lang.code === "fr" && s.label_fr) || s.snapshot.label || s.snapshot.name;
  async function removeSaved() {
    if (cmpId == null) return;
    await call("delete_snapshot", { id: cmpId });
    cmpId = null; cmp = null;
    snaps = await call("snapshots");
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
  const delta = $derived(refDps > 0 && b?.boss_dps > 0 ? (b.boss_dps / refDps - 1) * 100 : null);
  const FACTOR: Record<string, string> = { damage: "f_damage", fire_rate: "f_fire_rate", crit: "f_crit", double_shot: "f_double_shot",
    uptime: "f_uptime", giant_slayer: "f_giant_slayer", cores: "f_cores" };
</script>

<div class="layout">
  <section class="stats">
    <h1>{mine_ ? t("my_build") : t("published_build")}</h1>
    <p class="faint small intro">{mine_ ? t("my_build_hint") : t("published_build_hint")}</p>

    <div class="drop" class:over={dragging} class:has={shotUrl} role="button" tabindex="0"
      onclick={() => fileInput.click()} onkeydown={(e) => (e.key === "Enter" || e.key === " ") && fileInput.click()}
      ondragover={(e) => { e.preventDefault(); dragging = true; }} ondragleave={() => (dragging = false)}
      ondrop={(e) => { e.preventDefault(); dragging = false; useImage(e.dataTransfer?.files?.[0]); }}>
      {#if shotUrl}
        <img src={shotUrl} alt={t("card_alt")} />
        <span class="state">
          {#if reading}{t("card_reading")}
          {:else if readCount != null}{readCount} {t("card_read")}{/if}
        </span>
      {:else}
        <strong>{t(touch ? "card_drop_touch" : "card_drop")}</strong>
        <span class="faint">{t(touch ? "card_drop_touch_hint" : "card_drop_hint")}</span>
      {/if}
    </div>
    <input bind:this={fileInput} type="file" accept="image/*" hidden onchange={(e) => useImage((e.target as HTMLInputElement).files?.[0])} />

    <div class="ident">
      <select bind:value={weapon} onchange={recompute} aria-label={t("c_weapon")}>{#each WEAPONS as w}<option>{w}</option>{/each}</select>
      <input bind:value={skin} maxlength="32" placeholder={t("c_skin")} aria-label={t("c_skin")} />
    </div>
    <div class="rarity">
      <span class="chip" style="--rc: {rarityColor(rarity)}">{rarityName(rarity, lang.code)}</span>
      <input type="range" min="0" max={RARITIES.length - 1} step="1" bind:value={rarityIdx} aria-label={t("w_rarity")}
        style="--rc: {rarityColor(rarity)}" aria-valuetext={rarityName(rarity, lang.code)} />
    </div>

    <div class="grid">
      {#each FIELDS as [k, label, unit]}
        <label>
          <span title={gameName(k)}>{statName(k)}</span>
          <span class="field">
            <input class="num" bind:value={raw[k]} oninput={recompute} inputmode="decimal" placeholder={k === "crit_damage" ? "1.5" : "—"} />
            <span class="unit">{unit}</span>
          </span>
        </label>
      {/each}
    </div>

    <div class="cores">
      <h2>{t("cores")}<Info text={t("cores_info")} /></h2>
      {#each slots as c, i}
        <div class="slot">
          <select bind:value={c.key} onchange={() => { const d = coreDef(c.key); if (d && c.tier < d.min_tier) c.tier = d.min_tier; recompute(); }}
            aria-label={t("cores")}>
            {#each cores.list as d}<option value={d.key}>{lang.code === "fr" ? d.name_fr : d.name}</option>{/each}
          </select>
          <select bind:value={c.tier} onchange={recompute} class="tier" style="--tc: {TIER_COLOR[c.tier - 1]}" aria-label={t("core_tier")}>
            {#each [1, 2, 3, 4, 5, 6, 7, 8] as n}
              {#if n >= (coreDef(c.key)?.min_tier ?? 1)}<option value={n}>T{n}</option>{/if}
            {/each}
          </select>
          <span class="num cv">{coreValue(c.key, c.tier)}</span>
          <button class="ghost" onclick={() => { slots.splice(i, 1); recompute(); }} aria-label={t("delete")}>×</button>
        </div>
      {/each}
      {#if slots.length < MAX_CORES}
        <button class="ghost add" onclick={() => { slots.push({ key: "combo", tier: 8 }); recompute(); }}>+ {t("add_core")}</button>
      {/if}
    </div>

    {#if configured && isPublic}
        <div class="pub">
          <label><span>{t("c_player")}</span><input bind:value={player} maxlength="24" /></label>
          <label><span>{t("c_role")}</span>
            <select bind:value={role}>
              <option value="boss">{t("c_role_boss")}</option><option value="farm">{t("c_role_farm")}</option><option value="hybrid">{t("c_role_hybrid")}</option>
            </select></label>
          <label><span>{t("c_note")}</span><input bind:value={note} maxlength="140" /></label>
        </div>
    {/if}

    <div class="actions">
      <button class="primary" onclick={save} disabled={reading || (!mine_ && player.trim().length < 2)}>
        {mine_ ? t("save_as") : t("c_publish")}</button>
      {#if msg}<span class="ok">{msg}</span>{/if}
      {#if err}<span class="err">{err}</span>{/if}
    </div>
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
            <option value={k}>{statName(k)}</option>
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
      <div class="row">
        <select bind:value={cmpId} onchange={compare}>
          <option value={null}>—</option>
          {#each snaps as s}
            {#if s.snapshot.id !== app.state?.reference?.id}
              <option value={s.snapshot.id}>{label(s)} ({big(s.dps.boss_dps)})</option>
            {/if}
          {/each}
        </select>
        {#if cmpId != null}<button class="ghost" onclick={removeSaved}>{t("remove_build")}</button>{/if}
      </div>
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
  .ident { display: grid; grid-template-columns: 8rem 1fr; gap: 0.5rem; margin: 1rem 0 0.8rem; }
  .grid { display: grid; gap: 0.35rem; }
  label { display: grid; grid-template-columns: 1fr 9.5rem; align-items: center; gap: 0.75rem; color: var(--muted); }
  .field { position: relative; }
  .field input { width: 100%; text-align: right; padding-right: 2.2rem; }
  .unit { position: absolute; right: 0.6rem; top: 50%; transform: translateY(-50%); color: var(--faint); font-size: var(--step--1); }
  .actions { margin-top: 1.2rem; display: flex; align-items: center; gap: 1rem; }
  .ok { color: var(--good); }
  .err { color: var(--bad); }
  .drop { margin-top: 1rem; border: 1px dashed var(--rule); border-radius: 6px; padding: 1rem; display: grid; gap: 0.3rem;
    justify-items: center; text-align: center; cursor: pointer; transition: border-color 0.15s, background 0.15s; }
  .drop:hover, .drop:focus-visible, .drop.over { border-color: var(--brass); background: var(--steel-1); outline: none; }
  .drop.has { padding: 0.5rem; }
  .drop img { max-width: 100%; max-height: 150px; border-radius: 4px; }
  .drop .state { font-size: var(--step--1); color: var(--muted); }
  .intro { margin: 0.3rem 0 0; max-width: 46ch; }
  .pub { margin-top: 0.8rem; display: grid; gap: 0.4rem; }
  .pub input, .pub select { width: 100%; }
  .small { font-size: var(--step--1); }
  .cores { margin-top: 1.4rem; display: grid; gap: 0.4rem; }
  .cores h2 { margin: 0 0 0.3rem; }
  .slot { display: grid; grid-template-columns: 1fr 4.2rem 4.6rem 1.6rem; gap: 0.4rem; align-items: center; }
  .slot select { width: 100%; }
  .tier { border-left: 4px solid var(--tc); }
  .cv { text-align: right; color: var(--muted); }
  .add { justify-self: start; }
  .rarity { display: grid; grid-template-columns: auto 1fr; gap: 0.8rem; align-items: center; margin-bottom: 1.1rem; }
  .rarity input[type="range"] { appearance: none; width: 100%; min-width: 0; height: 6px; border-radius: 3px; padding: 0; border: 0;
    background: linear-gradient(90deg, var(--r-common), var(--r-uncommon), var(--r-rare), var(--r-epic), var(--r-legendary), var(--r-mythic),
      var(--r-ancient), var(--r-celestial), var(--r-immortal), var(--r-supreme), var(--r-eternal), var(--r-divine), var(--r-cosmic),
      var(--r-transcendent), var(--r-ethereal), var(--r-primordial), var(--r-sacred)); }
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
