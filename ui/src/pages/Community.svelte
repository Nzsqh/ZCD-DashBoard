<script lang="ts">
  import { onMount } from "svelte";
  import { call } from "../lib/api";
  import { app } from "../lib/store.svelte";
  import { t, lang } from "../lib/i18n.svelte";
  import { big, ratio } from "../lib/format.svelte";
  import { RARITIES, rarityColor, rarityName } from "../lib/rarity";
  import { adminCard, adminDelete, adminHide, adminKey, adminList, adminSetCard, configured, getCard, listBuilds, mine, removeBuild,
    reportBuild, toSnapshot, WEAPONS, type CommunityBuild } from "../lib/community";
  import { compress } from "../lib/card";
  import CompareView from "./CompareView.svelte";
  import Info from "../lib/Info.svelte";

  type Row = CommunityBuild & { boss: number };
  let rows: Row[] = $state([]);
  let status = $state<"loading" | "ok" | "error" | "off">(configured ? "loading" : "off");
  let weapon = $state(""), maxRarity = $state(""), role = $state(""), sort = $state<"dps" | "recent">("dps");
  let open: number | null = $state(null);
  let cmp: any = $state(null);
  let card: string | null = $state(null);
  let zoom = $state(false);
  let reported: number[] = $state([]);
  const admin = $derived(adminKey() != null);
  let confirmId: number | null = $state(null);
  let cardInput: HTMLInputElement | undefined = $state();
  let actErr = $state("");
  let comparing: Row | null = $state(null);

  async function load() {
    if (!configured) return;
    status = "loading";
    try {
      const list = admin ? await adminList() : await listBuilds();
      const dps: any[] = await call("compute_many", { snapshots: list.map(toSnapshot) });
      rows = list.map((b, i) => ({ ...b, boss: dps[i]?.boss_dps ?? 0 }));
      status = "ok";
    } catch { status = "error"; }
  }
  onMount(load);

  const myBoss = $derived(app.state?.dps?.boss_dps ?? 0);
  const mineIds = $derived(mine());
  const shown = $derived.by(() => {
    const cap = maxRarity ? RARITIES.indexOf(maxRarity as any) : 99;
    return rows
      .filter((r) => (!weapon || r.weapon === weapon) && (!role || r.role === role) && RARITIES.indexOf(r.rarity as any) <= cap)
      .sort((a, b) => (sort === "dps" ? b.boss - a.boss : b.created_at.localeCompare(a.created_at)));
  });

  async function toggle(r: Row) {
    if (open === r.id) { open = null; return; }
    open = r.id; cmp = null; card = null;
    const ref = app.state?.reference;
    if (ref) cmp = await call("compare_raw", { a: ref, b: toSnapshot(r) });
    if (r.has_card) card = await (admin ? adminCard(r.id) : getCard(r.id)).catch(() => null);
  }
  async function report(id: number) { await reportBuild(id); reported = [...reported, id]; }
  async function del(id: number) { if (await removeBuild(id)) rows = rows.filter((r) => r.id !== id); }

  async function act(f: () => Promise<unknown>) {
    actErr = "";
    try { await f(); await load(); } catch (e: any) { actErr = String(e.message ?? e); }
  }
  function adminRemove(id: number) {
    if (confirmId !== id) { confirmId = id; return; }
    confirmId = null; open = null;
    act(() => adminDelete(id));
  }
  async function replaceCard(id: number, file: File | undefined) {
    if (!file) return;
    await act(async () => { const c = await compress(file); await adminSetCard(id, c); card = c; });
  }

  const date = (s: string) => new Date(s).toLocaleDateString(lang.code === "fr" ? "fr-FR" : "en-GB", { day: "numeric", month: "short" });
  // Same order as the in-game card.
  const ORDER = ["damage", "fire_rate", "magazine", "reload", "accuracy", "crit_chance", "crit_damage", "double_shot", "bounce",
    "piercing", "giant_slayer", "drop_chance", "gold_drop"];
  const FACTOR: Record<string, string> = { damage: "f_damage", fire_rate: "f_fire_rate", crit: "f_crit", double_shot: "f_double_shot",
    uptime: "f_uptime", giant_slayer: "f_giant_slayer", cores: "f_cores" };
</script>

<div class="head">
  <h1>{t("c_title")}</h1>
  {#if admin}<span class="badge">{t("admin_on")}</span>{/if}
  {#if status === "ok"}<span class="faint">{rows.length} {t("c_count")}</span>{/if}
</div>

{#if status === "off"}
  <p class="muted">{t("c_offline")}<Info text={t("c_offline_info")} /></p>
{:else if status === "error"}
  <p class="muted">{t("c_error")} <button class="ghost" onclick={load}>{t("c_retry")}</button></p>
{:else}
  <div class="filters">
    <select bind:value={weapon} aria-label={t("c_all_weapons")}>
      <option value="">{t("c_all_weapons")}</option>
      {#each WEAPONS as w}<option>{w}</option>{/each}
    </select>
    <label class="inline">{t("c_max_rarity")}
      <select bind:value={maxRarity}>
        <option value="">{t("c_any")}</option>
        {#each RARITIES.slice(4) as r}<option value={r}>{rarityName(r, lang.code)}</option>{/each}
      </select>
    </label>
    <div class="seg">
      {#each [["", "c_any"], ["boss", "c_role_boss"], ["farm", "c_role_farm"], ["hybrid", "c_role_hybrid"]] as [v, k]}
        <button class:on={role === v} onclick={() => (role = v)}>{t(k as any)}</button>
      {/each}
    </div>
    <div class="seg right">
      <button class:on={sort === "dps"} onclick={() => (sort = "dps")}>{t("c_sort_dps")}</button>
      <button class:on={sort === "recent"} onclick={() => (sort = "recent")}>{t("c_sort_recent")}</button>
    </div>
  </div>

  {#if status === "loading"}
    <p class="faint">…</p>
  {:else if shown.length === 0}
    <p class="muted">{t("c_empty")}</p>
  {:else}
    <div class="table">
      <div class="th"><span></span><span></span><span class="r">{t("boss_dps")}</span><span class="r">{t("c_vs_mine")}<Info text={t("c_vs_mine_info")} /></span><span></span></div>
      {#each shown as r (r.id)}
        <div class="row" class:open={open === r.id} class:hidden-row={r.hidden} style="--rc: {rarityColor(r.rarity)}">
          <button class="main" onclick={() => toggle(r)} aria-expanded={open === r.id}>
            <span class="who">
              <strong>{r.skin ? `${r.skin} ` : ""}{r.weapon}</strong>
              <span class="rar"><i></i>{rarityName(r.rarity, lang.code)}</span>
            </span>
            <span class="meta faint">{r.player}{mineIds.includes(r.id) ? ` (${t("c_mine")})` : ""}, {date(r.created_at)}, {t(`c_role_${r.role}` as any)}</span>
            <span class="r num dps">{big(r.boss)}</span>
            <span class="r num" class:up={myBoss > 0 && r.boss > myBoss}>{myBoss > 0 ? ratio(r.boss / myBoss) : "—"}</span>
          </button>
          <span class="acts">
            <button class="ghost cmpb" onclick={() => (comparing = r)}>{t("c_compare")}</button>
            {#if admin}
              <button class="ghost" class:danger={confirmId === r.id} onclick={() => adminRemove(r.id)}>
                {confirmId === r.id ? t("admin_confirm") : t("c_delete")}</button>
            {:else if mineIds.includes(r.id)}
              <button class="ghost" onclick={() => del(r.id)}>{t("c_delete")}</button>
            {:else if reported.includes(r.id)}
              <span class="faint small">{t("c_reported")}</span>
            {:else}
              <button class="ghost" onclick={() => report(r.id)}>{t("c_report")}</button>
            {/if}
          </span>
        </div>
        {#if open === r.id}
          <div class="detail" class:with-card={card}>
            {#if r.note}<p class="note">{r.note}</p>{/if}
            {#if card}
              <button class="card" onclick={() => (zoom = true)} aria-label={t("card_show")}><img src={card} alt={t("card_show")} /></button>
            {/if}
            {#if admin}
              <div class="admin">
                <span class="faint small">{t("admin_reports")}: {r.reports ?? 0}{r.hidden ? `, ${t("admin_hidden")}` : ""}</span>
                <button class="ghost" onclick={() => act(() => adminHide(r.id, !r.hidden))}>{r.hidden ? t("admin_show") : t("admin_hide")}</button>
                <button class="ghost" onclick={() => cardInput?.click()}>{t("admin_card")}</button>
                <input bind:this={cardInput} type="file" accept="image/*" hidden
                  onchange={(e) => replaceCard(r.id, (e.target as HTMLInputElement).files?.[0])} />
                {#if actErr}<span class="err small">{actErr}</span>{/if}
              </div>
            {/if}
            <dl>
              {#each ORDER.filter((k) => k in r.stats).map((k) => [k, r.stats[k]] as const) as [k, v]}
                <div><dt>{k.split("_").map((x) => x[0].toUpperCase() + x.slice(1)).join(" ")}</dt><dd class="num">{v >= 1e6 ? big(v) : v.toLocaleString(lang.code === "fr" ? "fr-FR" : "en-US")}</dd></div>
              {/each}
            </dl>
            {#if cmp}
              <ul class="factors">
                {#each cmp.factors as f}
                  <li><span>{t(FACTOR[f.key] as any)}</span>
                    <span class="num" class:up={f.ratio > 1.0001} class:down={f.ratio < 0.9999}>{ratio(f.ratio)}</span></li>
                {/each}
              </ul>
            {/if}
          </div>
        {/if}
      {/each}
    </div>
  {/if}
{/if}

{#if comparing}
  <CompareView other={comparing} onclose={() => (comparing = null)} />
{/if}

{#if zoom && card}
  <button class="zoom" onclick={() => (zoom = false)} aria-label={t("c_close")}><img src={card} alt={t("card_show")} /></button>
{/if}

<style>
  .head { display: flex; align-items: baseline; gap: 1rem; }
  .filters { display: flex; flex-wrap: wrap; gap: 0.7rem 1rem; align-items: center; margin: 1.4rem 0 1.2rem; }
  .inline { display: flex; align-items: center; gap: 0.5rem; color: var(--muted); }
  .seg { display: inline-flex; border: 1px solid var(--rule); border-radius: 6px; overflow: hidden; }
  .seg.right { margin-left: auto; }
  .seg button { border: 0; border-radius: 0; background: transparent; color: var(--muted); padding: 0.4rem 0.8rem; }
  .seg button + button { border-left: 1px solid var(--rule); }
  .seg button.on { background: var(--steel-2); color: var(--text); box-shadow: inset 0 -2px var(--brass); }
  .table { max-width: 1000px; }
  .th, .main { display: grid; grid-template-columns: minmax(180px, 1.2fr) minmax(160px, 1.4fr) 7rem 6rem; gap: 1rem; align-items: center; }
  .th { color: var(--faint); font-size: var(--step--1); padding: 0 12rem 0.4rem 0.9rem; }
  .row { position: relative; display: flex; align-items: center; border-top: 1px solid var(--rule); }
  .row::before { content: ""; position: absolute; left: 0; top: 0; bottom: 0; width: 3px; background: var(--rc); }
  .main { flex: 1; all: unset; flex: 1; display: grid; grid-template-columns: minmax(180px, 1.2fr) minmax(160px, 1.4fr) 7rem 6rem; gap: 1rem;
    align-items: center; padding: 0.65rem 0 0.65rem 0.9rem; cursor: pointer; }
  .main:hover strong, .main:focus-visible strong { color: var(--brass); }
  .main:focus-visible { outline: 2px solid var(--brass); outline-offset: -2px; }
  .who { display: flex; align-items: baseline; gap: 0.6rem; }
  .rar { font-size: var(--step--1); color: var(--muted); display: inline-flex; align-items: center; gap: 0.35rem; }
  .rar i { width: 8px; height: 8px; border-radius: 2px; background: var(--rc); }
  .meta { font-size: var(--step--1); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .r { text-align: right; }
  .dps { font-weight: 600; font-size: var(--step-1); }
  .acts { width: 12rem; display: flex; justify-content: flex-end; gap: 0.2rem; }
  .cmpb { color: var(--brass); }
  .danger { color: var(--bad); }
  .hidden-row { opacity: 0.5; }
  .badge { font-size: var(--step--1); color: var(--brass); border: 1px solid var(--brass); border-radius: 4px; padding: 0.05rem 0.45rem; }
  .admin { grid-column: 1 / -1; display: flex; flex-wrap: wrap; align-items: center; gap: 0.6rem; padding-top: 0.6rem; border-top: 1px dashed var(--rule); }
  .err { color: var(--bad); }
  .small { font-size: var(--step--1); }
  .up { color: var(--good); }
  .down { color: var(--bad); }
  .detail { padding: 0.4rem 0 1.2rem 0.9rem; box-shadow: inset 3px 0 var(--rule); display: grid; grid-template-columns: 1fr 260px; gap: 1rem 2rem;
    max-width: 1000px; align-items: start; }
  .detail.with-card { grid-template-columns: auto 1fr 240px; }
  .note { grid-column: 1 / -1; margin: 0; color: var(--muted); }
  .card { all: unset; cursor: zoom-in; width: fit-content; }
  .card img { max-height: 170px; max-width: 100%; border-radius: 4px; border: 1px solid var(--rule); display: block; }
  .zoom { all: unset; position: fixed; inset: 0; z-index: 60; background: rgba(10, 12, 15, 0.85); display: grid; place-items: center; cursor: zoom-out; }
  .zoom img { max-width: 92vw; max-height: 90vh; border-radius: 6px; }
  dl { display: grid; grid-template-columns: repeat(auto-fill, minmax(130px, 1fr)); gap: 0.5rem 1rem; margin: 0; }
  dl div { display: grid; }
  dt { color: var(--faint); font-size: var(--step--1); }
  dd { margin: 0; }
  .factors { list-style: none; margin: 0; padding: 0; display: grid; gap: 0.3rem; align-content: start; }
  .factors li { display: flex; justify-content: space-between; color: var(--muted); }
  @media (max-width: 860px) {
    .th { display: none; }
    .main { grid-template-columns: 1fr auto; row-gap: 0.15rem; }
    .who { grid-area: 1 / 1; }
    .dps { grid-area: 1 / 2; }
    .meta { grid-area: 2 / 1; }
    .main > .r:last-child { grid-area: 2 / 2; }
    .detail { grid-template-columns: 1fr; }
    .detail.with-card { grid-template-columns: 1fr; }
  }
  @media (max-width: 600px) {
    .row { flex-wrap: wrap; }
    .main { flex-basis: 100%; padding: 0.65rem 0.2rem 0.2rem 0.9rem; }
    .who { flex-wrap: wrap; gap: 0.1rem 0.5rem; }
    .meta { white-space: normal; }
    .acts { width: auto; flex-basis: 100%; justify-content: flex-start; padding: 0 0 0.45rem 0.35rem; }
    .acts button { padding: 0.35rem 0.55rem; }
  }
</style>
