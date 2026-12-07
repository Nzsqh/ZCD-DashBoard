<script lang="ts">
  // Petite icône « ? » : le détail n'apparaît qu'au survol ou au focus clavier.
  let { text }: { text: string } = $props();
</script>

<button type="button" class="info" aria-label={text}>
  <svg viewBox="0 0 16 16" aria-hidden="true"><circle cx="8" cy="8" r="7" /><path d="M8 7.2v4M8 4.6v.1" /></svg>
  <span class="tip" aria-hidden="true">{text}</span>
</button>

<style>
  .info { all: unset; position: relative; box-sizing: border-box; display: inline-flex; vertical-align: -2px; margin-left: 0.35rem; color: var(--faint); cursor: help; }
  .info:hover, .info:focus-visible { color: var(--brass); }
  svg { width: 14px; height: 14px; fill: none; stroke: currentColor; stroke-width: 1.4; stroke-linecap: round; }
  .tip { position: absolute; left: 50%; bottom: calc(100% + 8px); transform: translateX(-50%); width: max-content; max-width: 260px;
    background: #2a303a; color: var(--text); border: 1px solid #3a4250; border-radius: 6px; padding: 0.5rem 0.65rem;
    font: 400 var(--step--1)/1.4 var(--f-body); letter-spacing: 0; text-transform: none; opacity: 0; pointer-events: none;
    transition: opacity 0.12s; z-index: 20; box-shadow: 0 6px 18px rgba(0, 0, 0, 0.35); }
  .info:hover .tip, .info:focus-visible .tip, .info:focus .tip { opacity: 1; }
</style>
