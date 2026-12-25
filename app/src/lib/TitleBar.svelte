<script lang="ts">
  import { tr } from './i18n'
  import { windowControls } from './tauri'
  import Logo from './Logo.svelte'

  let { crumb = '', admin = false }: { crumb?: string; admin?: boolean } = $props()
</script>

<header class="titlebar" data-tauri-drag-region>
  <span class="logo" aria-hidden="true">
    <Logo size={24} />
  </span>
  <span class="title" data-tauri-drag-region>yPadder{#if crumb}<span class="crumb">{' / '}{crumb}</span>{/if}</span>
  {#if admin}<span class="admin" title={tr`yPadder läuft mit Administratorrechten und kann auch Programme steuern, die als Administrator laufen`}>{tr`Administrator`}</span>{/if}
  <div class="controls">
    <button aria-label={tr`Minimieren`} onclick={windowControls.minimize}>
      <svg viewBox="0 0 10 10" width="10" height="10"><path d="M1 5h8" stroke="currentColor" /></svg>
    </button>
    <button aria-label={tr`Maximieren`} onclick={windowControls.toggleMaximize}>
      <svg viewBox="0 0 10 10" width="10" height="10"><rect x="1.5" y="1.5" width="7" height="7" fill="none" stroke="currentColor" /></svg>
    </button>
    <button class="close" aria-label={tr`Schließen`} onclick={windowControls.close}>
      <svg viewBox="0 0 10 10" width="10" height="10"><path d="M1.5 1.5l7 7M8.5 1.5l-7 7" stroke="currentColor" /></svg>
    </button>
  </div>
</header>

<style>
  .titlebar {
    height: 40px;
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    padding-left: var(--sp-3);
    background: var(--surface-2);
    border-bottom: 1px solid var(--border);
  }
  .logo {
    width: 24px;
    height: 24px;
    display: grid;
    place-items: center;
  }
  .title {
    font-size: var(--fs-13);
    font-weight: var(--fw-medium);
    flex: 1;
  }
  .admin {
    font-size: var(--fs-11);
    font-weight: var(--fw-semibold);
    padding: 2px 8px;
    border-radius: var(--r-full);
    background: var(--success-soft);
    color: var(--success);
  }
  .crumb {
    color: var(--text-3);
    font-weight: var(--fw-regular);
  }
  .controls {
    display: flex;
    height: 100%;
  }
  .controls button {
    width: 46px;
    height: 100%;
    border: 0;
    background: transparent;
    color: var(--text-2);
    display: grid;
    place-items: center;
    cursor: pointer;
    transition: background var(--dur-fast) var(--ease-out);
  }
  .controls button:hover {
    background: var(--surface-3);
    color: var(--text-1);
  }
  .controls .close:hover {
    background: var(--danger);
    color: #fff;
  }
</style>
