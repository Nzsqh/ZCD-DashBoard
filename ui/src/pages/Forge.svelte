<script lang="ts">
  import { onMount } from "svelte";
  import { call } from "../lib/api";
  import { t, lang, WORLD } from "../lib/i18n.svelte";
  import { big, pct, parseGame } from "../lib/format.svelte";
  import { RARITIES, rarityColor, rarityName } from "../lib/rarity";
  import Info from "../lib/Info.svelte";

  let counts: Record<string, number> = $state(Object.fromEntries([1, 2, 3, 4, 5, 6, 7, 8].map((n) => [`Monde ${n}`, 0])));
  let shown = $state("");
  let target = $state("Ethereal");
  let want = $state(50);
  let owned = $state(786);
  let r: any = $state(null);
  let showReadings = $state(false);
  let nLuck = $state(""), nItems = $state(""), nWorld = $state(""), nDist = $state(""), nErr = $state("");

  async function run() {
    const luck = shown.trim() ? parseGame(shown) : null;
    r = await call("forge", { items: counts, luck, target, want, owned, fill_world: "Monde 8" });
  }
  onMount(() => { counts["Monde 8"] = 786; run(); });

  const dist = $derived(((r?.distribution ?? []) as [string, { pct: number; kind: string }][]).slice().reverse());
  const items = $derived(Object.values(counts).reduce((a, b) => a + (+b || 0), 0));
  const best = $derived(r?.best);
  const allIn = $derived(r?.curve?.length ? r.curve[r.curve.length - 1] : null);
  const splitBetter = $derived(best && allIn && best.items < allIn[0] * 0.9);
  const missing = $derived(r?.need?.pct != null ? Math.max(0, r.need.pct - r.luck) : null);
  const per8 = $derived(r?.per_item?.["Monde 8"] ?? 0);

  // courbe chance (%) selon le nombre d'items par forge
  const path = $derived.by(() => {
    const c: [number, number][] = r?.curve ?? [];
    if (c.length < 2) return "";
    const maxX = c[c.length - 1][0], maxY = Math.max(...c.map((p) => p[1]));
    return c.map((p, i) => `${i ? "L" : "M"}${((p[0] / maxX) * 300).toFixed(1)},${(60 - (p[1] / maxY) * 56).toFixed(1)}`).join(" ");
  });

  function parseDist(text: string) {
    const out: Record<string, number | null> = {};
    const en: Record<string, string> = { supreme: "Suprême", eternal: "Éternel", divine: "Divin" };
    for (const part of text.split(/[,;\n]+/)) {
      const m = part.trim().match(/^(.+?)\s*[:=]?\s*(<\s*0[.,]01|[\d.,]+)\s*%?$/);
      if (!m) { if (part.trim()) throw new Error(part); continue; }
      const nm = m[1].trim().toLowerCase();
      const canon = RARITIES.find((x) => x.toLowerCase() === nm) ?? en[nm];
      if (!canon) throw new Error(m[1]);
      out[canon] = m[2].startsWith("<") ? null : parseFloat(m[2].replace(",", "."));
    }
    return out;
  }
  async function addReading() {
    try {
      const luck = parseGame(nLuck.replace("×", ""));
      if (!luck) throw new Error(t("luck_shown"));
      await call("add_observation", { observation: { id: null, label: nWorld || "—", luck, items: parseInt(nItems) || null,
        world: nWorld || null, pct: parseDist(nDist), luck_mult: 1, source: "" } });
      nLuck = nItems = nDist = nErr = "";
      await run();
    } catch (e: any) { nErr = String(e.message ?? e); }
  }
  async function delReading(id: number) { await call("delete_observation", { id }); await run(); }
</script>

<div class="layout">
  <section class="items">
    <h1>{t("forge_title")}</h1>
    <h2 class="sub">{t("your_items")}</h2>
    <div class="worlds">
      {#each Object.keys(counts) as w, i}
        <label class:has={counts[w] > 0}>
          <span>{WORLD(i + 1)}</span>
          <input class="num" type="number" min="0" bind:value={counts[w]} oninput={run} />
        </label>
      {/each}
    </div>
    <label class="shown">
      <span>{t("luck_shown")}</span>
      <input class="num" bind:value={shown} oninput={run} placeholder="8433.3M" />
    </label>
  </section>

  <section class="crucible">
    <div class="luck">
      <span class="muted">{t("total_luck")}<Info text={t("total_luck_info")} /></span>
      <span class="num big">×{big(r?.luck)}</span>
      <span class="faint">{items.toLocaleString(lang.code === "fr" ? "fr-FR" : "en-US")} {t("items").toLowerCase()}{r?.luck_mult > 1 ? `, ${t("with_luck")}` : ""}</span>
    </div>

    <h2>{t("odds")}<Info text={t("odds_info")} /></h2>
    <div class="gauge" role="img" aria-label={t("odds")}>
      {#each dist as [rar, e]}
        <span style="flex: {e.pct}; background: {rarityColor(rar)}" title="{rarityName(rar, lang.code)} {pct(e.pct, 2)}"></span>
      {/each}
    </div>
    <ul class="legend">
      {#each dist.slice().reverse() as [rar, e]}
        <li>
          <span class="dot" style="background: {rarityColor(rar)}"></span>
          <span class="rn">{rarityName(rar, lang.code)}</span>
          <span class="num">{pct(e.pct, 2)}</span>
          {#if e.kind === "extrapolated"}<span class="ext">{t("extrapolated")}</span>{/if}
        </li>
      {/each}
    </ul>

    <div class="goal">
      <div class="row">
        <span>{t("target")}</span>
        <select bind:value={target} onchange={run}>
          {#each RARITIES.slice(9) as x}<option value={x}>{rarityName(x, lang.code)}</option>{/each}
        </select>
        <span class="muted">{t("or_better")}</span>
      </div>
      <p class="answer">
        <span class="num big2">{pct(r?.target_now?.pct, 2)}</span> <span class="muted">{t("per_forge")}</span>
        {#if r?.forges_90}<span class="faint"> — {r.forges_90} {t("forges_for_90")}</span>{/if}
      </p>
      <div class="row">
        <span class="muted">{t("luck_needed")}</span>
        <input class="num" type="number" min="1" max="99" bind:value={want} oninput={run} style="width: 4.5rem" />
        <span class="muted">%</span>
        <span class="num">×{big(r?.need?.pct)}</span>
        {#if missing && per8}<span class="faint">≈ {Math.ceil(missing / per8).toLocaleString(lang.code === "fr" ? "fr-FR" : "en-US")} {t("items_more")}</span>{/if}
        {#if r?.need?.kind === "extrapolated"}<span class="ext">{t("extrapolated")}</span>{/if}
      </div>
    </div>

    <div class="batch">
      <h2>{t("batch")}<Info text={t("batch_info")} /></h2>
      <div class="row">
        <input class="num" type="number" min="5" bind:value={owned} oninput={run} style="width: 6rem" />
        <span class="muted">{t("owned")} ({WORLD(8)})</span>
      </div>
      {#if best}
        <p><strong>{splitBetter ? t("batch_split") : t("batch_all_in")}</strong>
          <span class="muted"> — {best.items} {t("items").toLowerCase()} → {pct(best.pct, 1)}</span></p>
        <svg viewBox="0 0 300 64" class="curve" aria-hidden="true"><path d={path} /></svg>
      {/if}
    </div>
  </section>
</div>

<section class="readings">
  <button class="ghost" onclick={() => (showReadings = !showReadings)} aria-expanded={showReadings}>
    {t("readings")} ({r?.observations?.length ?? 0}) {showReadings ? "−" : "+"}
  </button>
  {#if showReadings}
    <table>
      <tbody>
        {#each r?.observations ?? [] as o}
          <tr>
            <td>{o.label}</td><td class="num">×{big(o.luck)}</td><td class="num faint">{o.items ?? "—"}</td>
            <td class="faint">{Object.entries(o.pct).filter(([, v]) => v == null || (v as number) > 0).map(([k, v]) => `${rarityName(k, lang.code)} ${v == null ? "<0.01" : v}`).join(", ")}</td>
            <td><button class="ghost" onclick={() => delReading(o.id)} aria-label={t("delete")}>×</button></td>
          </tr>
        {/each}
      </tbody>
    </table>
    <div class="add">
      <input class="num" bind:value={nLuck} placeholder={t("luck_shown")} />
      <input class="num" bind:value={nItems} placeholder={t("items")} style="width: 6rem" />
      <select bind:value={nWorld}><option value="">—</option>{#each [1,2,3,4,5,6,7,8] as n}<option value={`Monde ${n}`}>{WORLD(n)}</option>{/each}</select>
      <input bind:value={nDist} placeholder={t("reading_hint")} class="wide" />
      <button onclick={addReading}>{t("add_reading")}</button>
      {#if nErr}<span class="err">{nErr}</span>{/if}
    </div>
  {/if}
</section>

<style>
  .layout { display: grid; grid-template-columns: 260px 1fr; gap: 3rem; align-items: start; }
  .sub { margin: 1.2rem 0 0.7rem; color: var(--muted); font-size: var(--step-0); }
  .worlds { display: grid; gap: 0.3rem; }
  label { display: grid; grid-template-columns: 1fr 7rem; align-items: center; gap: 0.6rem; color: var(--faint); }
  label.has { color: var(--text); }
  label input { text-align: right; width: 100%; }
  .shown { margin-top: 1rem; padding-top: 1rem; border-top: 1px solid var(--rule); color: var(--muted); }
  .luck { display: grid; gap: 0.1rem; margin-bottom: 1.8rem; }
  .big { font-size: clamp(2.6rem, 5vw, 4rem); font-weight: 700; line-height: 1; }
  .gauge { display: flex; height: 26px; border-radius: 5px; overflow: hidden; margin: 0.8rem 0 0.9rem; background: var(--steel-2); gap: 2px; }
  .gauge span { min-width: 3px; }
  .legend { list-style: none; padding: 0; margin: 0; display: grid; gap: 0.3rem; max-width: 340px; }
  .legend li { display: flex; align-items: center; gap: 0.55rem; }
  .dot { width: 10px; height: 10px; border-radius: 2px; flex: none; }
  .rn { flex: 1; }
  .ext { font-size: var(--step--1); color: #d9a05b; }
  .goal, .batch { margin-top: 2rem; padding-top: 1.4rem; border-top: 1px solid var(--rule); }
  .row { display: flex; align-items: center; gap: 0.6rem; flex-wrap: wrap; margin: 0.6rem 0; }
  .answer { margin: 0.8rem 0; }
  .big2 { font-size: var(--step-3); font-weight: 700; }
  .curve { width: 300px; height: 64px; margin-top: 0.4rem; }
  .curve path { fill: none; stroke: var(--brass); stroke-width: 1.6; }
  .readings { margin-top: 2.5rem; }
  table { width: 100%; border-collapse: collapse; margin: 0.6rem 0; font-size: var(--step--1); }
  td { padding: 0.35rem 0.6rem 0.35rem 0; border-bottom: 1px solid var(--rule); vertical-align: top; }
  .add { display: flex; gap: 0.5rem; flex-wrap: wrap; align-items: center; }
  .wide { flex: 1; min-width: 260px; font-family: var(--f-body); }
  .err { color: var(--bad); }
  @media (max-width: 980px) { .layout { grid-template-columns: 1fr; } }
</style>
