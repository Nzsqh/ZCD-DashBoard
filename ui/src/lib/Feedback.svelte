<script lang="ts">
  // Form to send an opinion, a bug or an idea. Opened from the menu (desktop), the top bar (phone) and Settings.
  import { t, lang } from "./i18n.svelte";
  import { sendFeedback, type FeedbackKind } from "./community";
  import { WEB } from "./api";

  let { onclose }: { onclose: () => void } = $props();

  let kind: FeedbackKind = $state("idea");
  let rating: number | null = $state(null);
  let message = $state("");
  let contact = $state("");
  let busy = $state(false);
  let sent = $state(false);
  let err = $state("");
  const MAX = 1500;
  const ok = $derived(message.trim().length >= 3 && message.length <= MAX);

  async function send() {
    err = ""; busy = true;
    try {
      await sendFeedback({ kind, message: message.trim(), rating, contact: contact.trim() || null,
        platform: WEB ? "web" : "windows", lang: lang.code });
      sent = true;
    } catch (e: any) {
      const m = String(e?.message ?? e);
      err = m === t("c_err_rate") ? t("fb_err_rate") : m;
    }
    busy = false;
  }
  function key(e: KeyboardEvent) { if (e.key === "Escape") onclose(); }
</script>

<svelte:window onkeydown={key} />

<div class="veil" onclick={(e) => { if (e.target === e.currentTarget) onclose(); }} role="presentation">
  <div class="card" role="dialog" aria-modal="true" aria-labelledby="fb-title">
    <div class="top">
      <h1 id="fb-title">{t("fb_title")}</h1>
      <button class="ghost" onclick={onclose} aria-label={t("c_close")}>✕</button>
    </div>

    {#if sent}
      <p class="thanks">{t("fb_thanks")}</p>
      <div class="end"><span></span><button class="primary" onclick={onclose}>{t("c_close")}</button></div>
    {:else}
      <p class="muted">{t("fb_sub")}</p>

      <div class="seg" role="radiogroup" aria-label={t("fb_kind")}>
        {#each [["bug", "fb_bug"], ["idea", "fb_idea"], ["other", "fb_other"]] as [k, label]}
          <button role="radio" aria-checked={kind === k} class:on={kind === k} onclick={() => (kind = k as FeedbackKind)}>{t(label as any)}</button>
        {/each}
      </div>

      <div class="field">
        <span class="lbl">{t("fb_rating")}</span>
        <div class="stars" role="radiogroup" aria-label={t("fb_rating")}>
          {#each [1, 2, 3, 4, 5] as n}
            <button role="radio" aria-checked={rating === n} aria-label={`${n}/5`} class:lit={rating !== null && n <= rating}
              onclick={() => (rating = rating === n ? null : n)}>
              <svg viewBox="0 0 20 20" aria-hidden="true"><path d="M10 2.2l2.4 5 5.4.6-4 3.7 1.1 5.4L10 14.2l-4.9 2.7 1.1-5.4-4-3.7 5.4-.6z" /></svg>
            </button>
          {/each}
        </div>
      </div>

      <label class="field">
        <span class="lbl">{t(kind === "bug" ? "fb_msg_bug" : "fb_msg")}</span>
        <textarea bind:value={message} rows="5" maxlength={MAX} placeholder={t(kind === "bug" ? "fb_ph_bug" : kind === "idea" ? "fb_ph_idea" : "fb_ph_other")}></textarea>
        <span class="count faint">{message.length} / {MAX}</span>
      </label>

      <label class="field">
        <span class="lbl">{t("fb_contact")}</span>
        <input bind:value={contact} maxlength="100" autocomplete="off" placeholder={t("fb_contact_ph")} />
      </label>
      <p class="faint small">{t("fb_private")}</p>

      <div class="end">
        {#if err}<span class="err">{err}</span>{:else}<span></span>{/if}
        <button class="primary" disabled={!ok || busy} onclick={send}>{busy ? "…" : t("fb_send")}</button>
      </div>
    {/if}
  </div>
</div>

<style>
  .veil { position: fixed; inset: 0; background: rgba(10, 12, 15, 0.78); display: grid; place-items: center; z-index: 55; padding: 1rem; }
  .card { width: min(560px, 100%); max-height: 100%; overflow-y: auto; background: var(--steel-1); border: 1px solid var(--rule);
    border-radius: 8px; padding: 1.6rem 1.8rem; }
  .top { display: flex; justify-content: space-between; align-items: center; }
  .top .ghost { font-size: 1.1rem; padding: 0.2rem 0.5rem; }
  p.muted { margin: 0.5rem 0 1.2rem; }
  .seg { display: flex; border: 1px solid var(--rule); border-radius: 6px; overflow: hidden; }
  .seg button { flex: 1; border: 0; border-radius: 0; background: transparent; color: var(--muted); padding: 0.5rem 0.6rem; }
  .seg button + button { border-left: 1px solid var(--rule); }
  .seg button.on { background: var(--steel-2); color: var(--text); box-shadow: inset 0 -2px var(--brass); }
  .field { display: grid; gap: 0.4rem; margin-top: 1.1rem; position: relative; }
  .lbl { font-size: var(--step--1); color: var(--muted); }
  textarea { font: 400 var(--step-0)/1.45 var(--f-body); color: var(--text); background: var(--steel-2); border: 1px solid var(--rule);
    border-radius: 5px; padding: 0.55rem 0.65rem; resize: vertical; min-height: 7rem; }
  textarea:focus { border-color: var(--brass); outline: none; }
  .count { justify-self: end; font-size: var(--step--1); }
  .stars { display: flex; gap: 0.15rem; }
  .stars button { background: transparent; border: none; padding: 0.15rem; color: var(--faint); }
  .stars button.lit { color: var(--brass); }
  .stars svg { width: 26px; height: 26px; fill: currentColor; display: block; }
  .small { font-size: var(--step--1); margin: 0.5rem 0 0; }
  .end { display: flex; justify-content: space-between; align-items: center; gap: 1rem; margin-top: 1.4rem; }
  .err { color: var(--bad); font-size: var(--step--1); }
  .thanks { margin: 1.2rem 0 0; font-size: var(--step-1); }
  @media (max-width: 600px) { .card { padding: 1.2rem 1.1rem; } }
</style>
