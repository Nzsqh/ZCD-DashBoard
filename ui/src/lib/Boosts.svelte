<script lang="ts">
  import { lang } from "./i18n.svelte";
  let { value = $bindable([]), onchange }: { value: string[]; onchange?: (v: string[]) => void } = $props();

  const BOOSTS: [string, string, string, string, string][] = [
    ["x2_luck", "2x Chance", "2x Luck", "Forge et drops", "Forge and drops"],
    ["x2_drops", "2x Drops", "2x Drops", "Mobs", "Mobs"],
    ["x2_coins", "2x Or", "2x Coins", "Or gagné", "Gold earned"],
    ["x2_level", "2x Niveau", "2x Level", "Expérience", "Experience"],
    ["x2_raid", "2x Raid", "2x Raid", "Raids", "Raids"],
  ];
  function toggle(k: string) {
    value = value.includes(k) ? value.filter((x) => x !== k) : [...value, k];
    onchange?.(value);
  }
</script>

<div class="boosts">
  {#each BOOSTS as [k, fr, en, dfr, den]}
    <button class="b" class:on={value.includes(k)} aria-pressed={value.includes(k)} onclick={() => toggle(k)}>
      <img src="{import.meta.env.BASE_URL}{k}.png" alt="" width="44" height="44" />
      <span class="n">{lang.code === "en" ? en : fr}</span>
      <span class="d">{lang.code === "en" ? den : dfr}</span>
    </button>
  {/each}
</div>

<style>
  .boosts { display: grid; grid-template-columns: repeat(auto-fill, minmax(118px, 1fr)); gap: 0.6rem; }
  .b { display: grid; justify-items: center; gap: 0.2rem; padding: 0.8rem 0.5rem; background: var(--steel-1); border: 1px solid var(--rule);
    border-radius: 6px; color: var(--muted); }
  .b img { filter: grayscale(1) brightness(0.6); transition: filter 0.2s; }
  .b.on { border-color: var(--brass); color: var(--text); background: var(--steel-2); }
  .b.on img { filter: none; }
  .n { font-weight: 600; }
  .d { font-size: var(--step--1); color: var(--faint); text-align: center; }
</style>
