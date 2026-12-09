<script lang="ts">
  // Feedback players sent, for the admin only (the database refuses anyone without the key).
  import { t } from "./i18n.svelte";
  import { adminFeedback, adminFeedbackDone, adminFeedbackDelete, type Feedback } from "./community";

  let items: Feedback[] = $state([]);
  let loading = $state(true);
  let err = $state("");
  let showDone = $state(false);
  let confirmId: number | null = $state(null);

  async function load() {
    loading = true; err = "";
    try { items = await adminFeedback(); } catch (e: any) { err = String(e?.message ?? e); }
    loading = false;
  }
  load();

  const shown = $derived(items.filter((f) => showDone || !f.done));
  const open = $derived(items.filter((f) => !f.done).length);

  async function toggle(f: Feedback) {
    try { await adminFeedbackDone(f.id, !f.done); f.done = !f.done; } catch (e: any) { err = String(e?.message ?? e); }
  }
  async function remove(f: Feedback) {
    if (confirmId !== f.id) { confirmId = f.id; return; }
    confirmId = null;
    try { await adminFeedbackDelete(f.id); items = items.filter((x) => x.id !== f.id); } catch (e: any) { err = String(e?.message ?? e); }
  }
  const date = (s: string) => new Date(s).toLocaleString(undefined, { day: "numeric", month: "short", hour: "2-digit", minute: "2-digit" });
</script>

<div class="head">
  <h3>{t("fb_inbox")} <span class="faint">({open})</span></h3>
  <label class="check"><input type="checkbox" bind:checked={showDone} /> {t("fb_show_done")}</label>
  <button class="ghost" onclick={load}>{t("fb_reload")}</button>
</div>
{#if err}<p class="err">{err}</p>{/if}
{#if loading}
  <p class="faint">…</p>
{:else if shown.length === 0}
  <p class="faint">{t("fb_none")}</p>
{:else}
  <ul>
    {#each shown as f (f.id)}
      <li class:done={f.done} class={f.kind}>
        <div class="meta">
          <span class="kind">{t(`fb_${f.kind}` as any)}</span>
          {#if f.rating}<span class="rating" aria-label={`${f.rating}/5`}>{"★".repeat(f.rating)}<span class="faint">{"★".repeat(5 - f.rating)}</span></span>{/if}
          <span class="faint">{date(f.created_at)}, {f.platform === "web" ? t("fb_web") : "Windows"}{f.lang ? `, ${f.lang.toUpperCase()}` : ""}</span>
        </div>
        <p class="msg">{f.message}</p>
        {#if f.contact}<p class="contact"><span class="faint">{t("fb_contact_short")}</span> {f.contact}</p>{/if}
        <div class="acts">
          <button class="ghost" onclick={() => toggle(f)}>{f.done ? t("fb_reopen") : t("fb_mark_done")}</button>
          <button class="ghost" class:danger={confirmId === f.id} onclick={() => remove(f)}>{confirmId === f.id ? t("admin_confirm") : t("c_delete")}</button>
        </div>
      </li>
    {/each}
  </ul>
{/if}

<style>
  .head { display: flex; align-items: center; gap: 1rem; flex-wrap: wrap; margin-top: 1.6rem; }
  h3 { font-size: var(--step-0); margin: 0; }
  .check { display: flex; align-items: center; gap: 0.4rem; font-size: var(--step--1); color: var(--muted); }
  ul { list-style: none; margin: 0.8rem 0 0; padding: 0; display: grid; gap: 0.6rem; }
  li { border: 1px solid var(--rule); border-left: 3px solid var(--muted); border-radius: 6px; padding: 0.7rem 0.9rem; background: var(--steel-1); }
  li.bug { border-left-color: var(--bad); }
  li.idea { border-left-color: var(--brass); }
  li.done { opacity: 0.55; }
  .meta { display: flex; flex-wrap: wrap; gap: 0.3rem 0.8rem; align-items: baseline; font-size: var(--step--1); }
  .kind { font-weight: 600; color: var(--text); }
  .rating { color: var(--brass); letter-spacing: 0.05em; }
  .msg { margin: 0.4rem 0 0; white-space: pre-wrap; overflow-wrap: anywhere; }
  .contact { margin: 0.3rem 0 0; font-size: var(--step--1); overflow-wrap: anywhere; }
  .acts { display: flex; gap: 0.3rem; margin-top: 0.4rem; margin-left: -0.6rem; }
  .acts button { font-size: var(--step--1); padding: 0.3rem 0.6rem; }
  .danger { color: var(--bad); }
  .err { color: var(--bad); }
</style>
