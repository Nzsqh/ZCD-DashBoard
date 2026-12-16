<script lang="ts">
  // Community servers that share the app. The list lives in lib/partners.ts.
  import { t, lang } from "../lib/i18n.svelte";
  import { PARTNERS, openInvite } from "../lib/partners";
</script>

<h1>{t("partners")}</h1>

  <p class="muted psub">{t("partners_sub")}</p>
  {#if PARTNERS.length === 0}
    <p class="none">{t("partners_none")}</p>
  {/if}
  <ul class="partners">
    {#each PARTNERS as p (p.invite)}
      <li class="partner">
        <img src="{import.meta.env.BASE_URL}partners/{p.logo}" alt="" width="72" height="72" loading="lazy" />
        <div class="ptext">
          <h2>{p.name}</h2>
          <p>{lang.code === "fr" ? p.text.fr : p.text.en}</p>
        </div>
        <button class="primary join" onclick={() => openInvite(p.invite)}>
          <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M19.3 5.3A16.6 16.6 0 0 0 15.2 4l-.5 1a15.3 15.3 0 0 0-5.4 0l-.5-1a16.6 16.6 0 0 0-4.1 1.3C2.1 9.2 1.400 13 1.700 16.700a16.700 16.700 0 0 0 5 2.6l1.100-1.700a10.800 10.800 0 0 1-1.700-.8l.4-.3a11.900 11.900 0 0 0 11 0l.4.3c-.5.3-1.100.6-1.700.8l1.100 1.700a16.700 16.700 0 0 0 5-2.600c.4-4.200-.6-8-3-11.400ZM8.700 14.500c-1 0-1.800-.9-1.800-2s.8-2 1.800-2 1.800.9 1.800 2-.8 2-1.800 2Zm6.600 0c-1 0-1.800-.9-1.800-2s.8-2 1.800-2 1.800.9 1.800 2-.8 2-1.800 2Z" /></svg>
          {t("partner_join")}
        </button>
      </li>
    {/each}
  </ul>

<style>
  .psub { margin: 0.4rem 0 1.4rem; max-width: 62ch; }
  .none { margin: 0; padding: 1rem 1.1rem; max-width: 760px; box-sizing: border-box; background: var(--steel-1);
    border: 1px dashed var(--rule); border-radius: 8px; color: var(--muted); }
  .partners { list-style: none; margin: 0; padding: 0; display: grid; gap: 0.8rem; max-width: 760px; }
  .partner { display: grid; grid-template-columns: 72px 1fr auto; gap: 1.1rem; align-items: center; padding: 1rem 1.1rem;
    background: var(--steel-1); border: 1px solid var(--rule); border-radius: 8px; }
  .partner img { width: 72px; height: 72px; border-radius: 10px; display: block; }
  .partner h2 { font-size: var(--step-1); margin: 0 0 0.25rem; }
  .partner p { margin: 0; color: var(--muted); max-width: 52ch; }
  .join { display: inline-flex; align-items: center; gap: 0.5rem; white-space: nowrap; }
  .join svg { width: 18px; height: 18px; fill: currentColor; }
  @media (max-width: 600px) {
    .partner { grid-template-columns: 56px 1fr; gap: 0.8rem; }
    .partner img { width: 56px; height: 56px; }
    .join { grid-column: 1 / -1; justify-content: center; }
  }
</style>
