<script lang="ts">
  import { onMount } from "svelte";
  import { call } from "../lib/api";
  import { t, lang } from "../lib/i18n.svelte";
  import { rarityColor, rarityName } from "../lib/rarity";

  let k: any = $state(null);
  let tab = $state<"weapons" | "stats" | "knowledge">("weapons");
  onMount(async () => (k = await call("knowledge")));

  const STATUS: Record<string, [string, string]> = {
    confirmee_officiellement: ["confirmed", "var(--good)"], observee_en_jeu: ["observed", "#7fb2d9"],
    estimee_statistiquement: ["estimated", "var(--brass)"], hypothese: ["hypothesis", "#d9a05b"], inconnue: ["unknown", "var(--faint)"],
  };
  const fr = $derived(lang.code === "fr");
  const BARS = ["Damage", "Fire Rate", "Magazine Size", "Reload Speed", "Accuracy"];
</script>

<h1>Codex</h1>
<div class="tabs" role="tablist">
  {#each [["weapons", "codex_weapons"], ["stats", "codex_stats"], ["knowledge", "codex_knowledge"]] as [id, key]}
    <button role="tab" aria-selected={tab === id} class:on={tab === id} onclick={() => (tab = id as any)}>{t(key as any)}</button>
  {/each}
</div>

{#if k && tab === "weapons"}
  <div class="weapons">
    <div class="head"><span></span>{#each BARS as b}<span>{b}</span>{/each}</div>
    {#each k.weapons as w}
      <div class="w">
        <span class="name" title={fr ? w.description_fr : w.description}>{w.name}<small>{fr ? w.class_fr : w.class}</small></span>
        {#each BARS as b}
          <span class="bar" aria-label="{b} {w.bars[b] ?? 0}/5">
            {#each [1, 2, 3, 4, 5] as i}<i class:f={i <= (w.bars[b] ?? 0)}></i>{/each}
          </span>
        {/each}
      </div>
    {/each}
  </div>
{:else if k && tab === "stats"}
  <ul class="stats">
    {#each k.attachment_stats as s}
      <li>
        <span class="sn">{s.key.split("_").map((x: string) => x[0].toUpperCase() + x.slice(1)).join(" ")}</span>
        <span class="rar" style="color: {rarityColor(s.min_rarity)}">{t("from_rarity")} {rarityName(s.min_rarity, lang.code)}</span>
        <span class="txt"><span>{fr ? s.text_fr : s.text}</span>{#if (fr ? s.notes_fr : s.notes)}<small class="muted">{fr ? s.notes_fr : s.notes}</small>{/if}</span>
      </li>
    {/each}
  </ul>
{:else if k}
  <ul class="know">
    {#each k.mechanics as m}
      {@const st = STATUS[m.status] ?? STATUS.inconnue}
      <li>
        <span class="st" style="color: {st[1]}"><i style="background: {st[1]}"></i>{t(st[0] as any)}</span>
        <div><strong>{fr ? m.title : m.title_en ?? m.title}</strong><p class="muted">{fr ? m.description : m.description_en ?? m.description}</p></div>
      </li>
    {/each}
  </ul>
{/if}

<style>
  .tabs { display: flex; gap: 1.6rem; margin: 1.2rem 0 1.8rem; border-bottom: 1px solid var(--rule); }
  .tabs button { background: none; border: 0; padding: 0 0 0.6rem; color: var(--muted); border-radius: 0; font-size: var(--step-0); }
  .tabs button.on { color: var(--text); box-shadow: inset 0 -2px var(--brass); }
  .weapons { display: grid; max-width: 820px; }
  .head, .w { display: grid; grid-template-columns: 9rem repeat(5, 1fr); gap: 1rem; align-items: center; padding: 0.45rem 0; }
  .head { color: var(--faint); font-size: var(--step--1); }
  .w { border-top: 1px solid var(--rule); }
  .name { font-weight: 600; display: grid; }
  .name small { font-weight: 400; color: var(--faint); font-size: var(--step--1); }
  .txt { display: grid; gap: 0.2rem; }
  .txt small { font-size: var(--step--1); max-width: 70ch; }
  .bar { display: flex; gap: 3px; }
  .bar i { flex: 1; height: 6px; border-radius: 1px; background: var(--rule); }
  .bar i.f { background: var(--text); }
  .stats { list-style: none; padding: 0; margin: 0; max-width: 860px; }
  .stats li { display: grid; grid-template-columns: 10rem 9rem 1fr; gap: 1rem; padding: 0.55rem 0; border-top: 1px solid var(--rule); }
  .sn { font-weight: 600; }
  .rar { font-size: var(--step--1); padding-top: 0.15rem; }
  .know { list-style: none; padding: 0; margin: 0; max-width: 860px; }
  .know li { display: grid; grid-template-columns: 7.5rem 1fr; gap: 1rem; padding: 0.8rem 0; border-top: 1px solid var(--rule); }
  .know p { margin: 0.25rem 0 0; font-size: var(--step--1); max-width: 72ch; }
  .st { font-size: var(--step--1); display: flex; align-items: center; gap: 0.4rem; padding-top: 0.15rem; }
  .st i { width: 7px; height: 7px; border-radius: 50%; }
  @media (max-width: 760px) { .stats li, .know li { grid-template-columns: 1fr; gap: 0.2rem; } .head, .w { grid-template-columns: 6rem repeat(5, 1fr); gap: 0.5rem; } }
</style>
