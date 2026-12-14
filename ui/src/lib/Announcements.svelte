<script lang="ts">
  import { ANNOUNCEMENTS } from "./announcements";
  import { t, lang } from "./i18n.svelte";

  const fr = $derived(lang.code === "fr");
  const day = (d: string) => new Date(d + "T12:00:00").toLocaleDateString(fr ? "fr-FR" : "en-GB", { day: "numeric", month: "long", year: "numeric" });
</script>

<aside class="ann" aria-label={t("announcements")}>
  <h2>{t("announcements")}</h2>
  {#each ANNOUNCEMENTS.slice(0, 3) as a, i}
    <article class:old={i > 0}>
      <p class="meta"><span class="num">{a.version}</span> · {day(a.date)}</p>
      <h3>{fr ? a.title.fr : a.title.en}</h3>
      <ul>{#each a.items as it}<li>{fr ? it.fr : it.en}</li>{/each}</ul>
    </article>
  {/each}
</aside>

<style>
  .ann { background: var(--steel-1); border: 1px solid var(--rule); border-top: 3px solid var(--brass); border-radius: 10px;
    padding: 1.2rem 1.3rem 1.3rem; display: grid; gap: 1.1rem; align-content: start; }
  h2 { font-size: var(--step-1); margin: 0; }
  article { display: grid; gap: 0.4rem; }
  article.old { border-top: 1px solid var(--rule); padding-top: 1rem; opacity: 0.8; }
  .meta { margin: 0; color: var(--muted); font-size: var(--step--1); }
  h3 { margin: 0; font-size: var(--step-0); }
  ul { margin: 0.2rem 0 0; padding-left: 1.1rem; display: grid; gap: 0.45rem; color: var(--muted); font-size: var(--step--1); line-height: 1.45; }
  li::marker { color: var(--brass); }
</style>
