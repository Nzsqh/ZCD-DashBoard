<script lang="ts">
  import { statName, gameName } from "../lib/stats.svelte";
  import { onMount } from "svelte";
  import { call } from "../lib/api";
  import { app } from "../lib/store.svelte";
  import { t, lang } from "../lib/i18n.svelte";
  import { big, ratio } from "../lib/format.svelte";
  import { rarityColor, rarityName } from "../lib/rarity";
  import { adminCard, adminKey, getCard, toSnapshot, type CommunityBuild } from "../lib/community";

  let { other, onclose }: { other: CommunityBuild & { boss: number }; onclose: () => void } = $props();

  const STATS: [string, string][] = [
    ["damage", "Damage"], ["fire_rate", "Fire Rate"], ["magazine", "Magazine"], ["reload", "Reload"], ["accuracy", "Accuracy"],
    ["crit_chance", "Crit Chance"], ["crit_damage", "Crit Damage"], ["double_shot", "Double Shot"], ["bounce", "Bounce"],
    ["piercing", "Piercing"], ["giant_slayer", "Giant Slayer"], ["drop_chance", "Drop Chance"], ["gold_drop", "Gold Drop"],
  ];
  // Stats that can close a boss DPS gap on their own.
  const LEVERS = ["damage", "crit_damage", "giant_slayer", "double_shot", "fire_rate"];
  const FACTOR: Record<string, string> = { damage: "f_damage", fire_rate: "f_fire_rate", crit: "f_crit", double_shot: "f_double_shot",
    uptime: "f_uptime", giant_slayer: "f_giant_slayer", cores: "f_cores" };

  const me = app.state?.reference;
  let myCard: string | null = $state(null);
  let theirCard: string | null = $state(null);
  let cmp: any = $state(null);
  let needs: [string, number | null][] = $state([]);
  let zoom: string | null = $state(null);

  onMount(async () => {
    if (!me) return;
    const them = toSnapshot(other);
    cmp = await call("compare_raw", { a: me, b: them });
    myCard = await call("get_setting", { key: `card_${me.id}` });
    if (other.has_card) theirCard = await (adminKey() ? adminCard(other.id) : getCard(other.id)).catch(() => null);
    if (cmp.b.boss_dps > cmp.a.boss_dps) {
      needs = await Promise.all(LEVERS.filter((k) => me.values[k] != null).map(async (k) =>
        [k, await call("required", { snapshot: me, stat: k, target: cmp.b.boss_dps })] as [string, number | null]));
    }
  });

  function fmt(k: string, v: number | null | undefined): string {
    if (v == null) return "—";
    if (v >= 1e5) return big(v);
    const n = (x: number, d: number) => x.toLocaleString(lang.code === "fr" ? "fr-FR" : "en-US", { maximumFractionDigits: d });
    if (k === "reload") return n(v, 2) + " s";
    if (k === "crit_damage") return "×" + n(v, 2);
    if (k === "fire_rate" || k === "magazine" || k === "accuracy") return n(v, 0);
    return n(v, v >= 100 ? 0 : 1) + " %";
  }
  // Lower is better for reload only.
  const better = (k: string, a?: number, b?: number) => a == null || b == null || a === b ? 0 : (k === "reload" ? b < a : b > a) ? 1 : -1;
  const ahead = $derived(cmp ? cmp.b.boss_dps / cmp.a.boss_dps : 1);
  const onKey = (e: KeyboardEvent) => e.key === "Escape" && (zoom ? (zoom = null) : onclose());
</script>

<svelte:window onkeydown={onKey} />

<div class="veil" role="presentation" onclick={(e) => e.target === e.currentTarget && onclose()}>
  <div class="sheet" role="dialog" aria-modal="true" aria-labelledby="cmp-title">
    <div class="top">
      <h1 id="cmp-title">{t("cmp_title")}</h1>
      <button class="ghost" onclick={onclose}>{t("c_close")}</button>
    </div>

    {#if !me}
      <p class="muted">{t("cmp_need_mine")}</p>
    {:else}
      <div class="duo">
        {#each [{ who: t("cmp_you"), name: me.label || me.name, rarity: me.rarity, card: myCard, boss: cmp?.a.boss_dps },
                { who: other.player, name: `${other.skin ? other.skin + " " : ""}${other.weapon}`, rarity: other.rarity, card: theirCard, boss: cmp?.b.boss_dps }] as side}
          <section class="side" style="--rc: {rarityColor(side.rarity ?? 'Common')}">
            <span class="who faint">{side.who}</span>
            <strong class="nm">{side.name}</strong>
            <span class="rar">{side.rarity ? rarityName(side.rarity, lang.code) : ""}</span>
            {#if side.card}
              <button class="shot" onclick={() => (zoom = side.card)} aria-label={t("card_show")}><img src={side.card} alt={t("card_show")} /></button>
            {:else}
              <div class="noshot faint">{t("cmp_no_card")}</div>
            {/if}
            <span class="num boss">{big(side.boss)}</span>
            <span class="faint small">{t("boss_dps")}</span>
          </section>
        {/each}
      </div>

      {#if cmp}
        <p class="verdict">
          {#if ahead > 1.001}{other.player} {t("cmp_does")} <strong class="num">{ratio(ahead)}</strong> {t("cmp_your_dps")}
          {:else if ahead < 0.999}{t("cmp_you_do")} <strong class="num">{ratio(1 / ahead)}</strong> {t("cmp_their_dps")}
          {:else}{t("cmp_equal")}{/if}
        </p>

        <div class="cols">
          <table>
            <thead><tr><th></th><th class="r">{t("cmp_you")}</th><th class="r">{other.player}</th></tr></thead>
            <tbody>
              {#each STATS.filter(([k]) => me.values[k] != null || other.stats[k] != null) as [k, label]}
                {@const d = better(k, me.values[k], other.stats[k])}
                <tr class:miss={d > 0} class:lead={d < 0}>
                  <td title={gameName(k)}>{statName(k)}</td><td class="r num">{fmt(k, me.values[k])}</td><td class="r num">{fmt(k, other.stats[k])}</td>
                </tr>
              {/each}
            </tbody>
          </table>

          <div class="why">
            <h2>{t("cmp_gap")}</h2>
            <ul class="factors">
              {#each cmp.factors as f}
                <li><span>{t(FACTOR[f.key] as any)}</span>
                  <span class="num" class:down={f.ratio > 1.0001} class:up={f.ratio < 0.9999}>{ratio(f.ratio)}</span></li>
              {/each}
            </ul>
            {#if needs.length}
              <h2>{t("cmp_to_match")}</h2>
              <ul class="factors">
                {#each needs as [k, v]}
                  <li><span>{statName(k)}</span>
                    <span class="num">{v == null ? t("unreachable") : `${fmt(k, me.values[k])} → ${fmt(k, v)}`}</span></li>
                {/each}
              </ul>
              <p class="faint small">{t("cmp_to_match_hint")}</p>
            {/if}
          </div>
        </div>
      {/if}
    {/if}
  </div>
</div>

{#if zoom}
  <button class="zoom" onclick={() => (zoom = null)} aria-label={t("c_close")}><img src={zoom} alt={t("card_show")} /></button>
{/if}

<style>
  .veil { position: fixed; inset: 0; z-index: 40; background: rgba(10, 12, 15, 0.8); display: grid; place-items: start center; overflow: auto; padding: 2rem 1rem; }
  .sheet { width: min(1040px, 100%); background: var(--steel-0); border: 1px solid var(--rule); border-radius: 8px; padding: 1.6rem 1.8rem 2rem; }
  .top { display: flex; justify-content: space-between; align-items: center; }
  .duo { display: grid; grid-template-columns: 1fr 1fr; gap: 1.5rem; margin-top: 1.4rem; }
  .side { display: grid; gap: 0.25rem; align-content: start; padding-top: 0.8rem; border-top: 3px solid var(--rc); }
  .nm { font-size: var(--step-1); }
  .rar { font-size: var(--step--1); color: var(--muted); }
  .shot { all: unset; cursor: zoom-in; margin: 0.5rem 0; }
  .shot img { width: 100%; border-radius: 5px; border: 1px solid var(--rule); display: block; }
  .noshot { margin: 0.5rem 0; aspect-ratio: 2.1; display: grid; place-items: center; border: 1px dashed var(--rule); border-radius: 5px; font-size: var(--step--1); }
  .boss { font-size: var(--step-3); font-weight: 700; line-height: 1; }
  .small { font-size: var(--step--1); }
  .verdict { font-size: var(--step-1); margin: 1.6rem 0 1.2rem; }
  .cols { display: grid; grid-template-columns: 1fr 1fr; gap: 2rem; align-items: start; }
  table { width: 100%; border-collapse: collapse; }
  th { font-weight: 500; color: var(--faint); font-size: var(--step--1); text-align: left; padding-bottom: 0.3rem; }
  td { padding: 0.35rem 0; border-top: 1px solid var(--rule); color: var(--muted); }
  .r { text-align: right; }
  tr.miss td:last-child { color: var(--good); }
  tr.miss td:nth-child(2) { color: var(--bad); }
  tr.lead td:nth-child(2) { color: var(--good); }
  .why h2 { margin: 0 0 0.6rem; }
  .why h2 + .factors { margin-bottom: 1.4rem; }
  .factors { list-style: none; padding: 0; margin: 0; display: grid; gap: 0.35rem; }
  .factors li { display: flex; justify-content: space-between; gap: 1rem; color: var(--muted); }
  .up { color: var(--good); }
  .down { color: var(--bad); }
  .zoom { all: unset; position: fixed; inset: 0; z-index: 60; background: rgba(10, 12, 15, 0.9); display: grid; place-items: center; cursor: zoom-out; }
  .zoom img { max-width: 92vw; max-height: 90vh; border-radius: 6px; }
  @media (max-width: 800px) { .duo, .cols { grid-template-columns: 1fr; } }
</style>
