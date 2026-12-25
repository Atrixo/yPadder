<script lang="ts">
  import { tr } from './i18n'
  import { trap } from './a11y'
  import { answer, pending } from './confirm.svelte'
  import { autoDismiss, dismiss, toasts } from './toasts.svelte'

  function onKey(e: KeyboardEvent) {
    if (!pending.current) return
    if (e.key === 'Escape') {
      e.preventDefault()
      answer(false)
    }
  }
</script>

<svelte:window onkeydown={onKey} />

{#if pending.current}
  <div class="backdrop" role="presentation" onclick={(e) => e.target === e.currentTarget && answer(false)}>
    <div class="dialog" role="alertdialog" aria-modal="true" aria-labelledby="confirm-title" {@attach trap}>
      <h3 id="confirm-title">{pending.current.title}</h3>
      <p>{pending.current.text}</p>
      <div class="actions">
        <button class="btn" data-autofocus onclick={() => answer(false)}>{pending.current.cancel}</button>
        <button class={['btn', { danger: pending.current.danger, primary: !pending.current.danger }]} onclick={() => answer(true)}>{pending.current.action}</button>
      </div>
    </div>
  </div>
{/if}

<div class="toasts" aria-live="polite">
  {#each toasts as t (t.id)}
    <div class={['toast', { error: t.kind === 'error' }]} role={t.kind === 'error' ? 'alert' : 'status'} {@attach (node) => autoDismiss(node, t)}>
      <span class="icon" aria-hidden="true">{t.kind === 'error' ? '!' : '✓'}</span>
      <span class="text">{t.text}</span>
      {#if t.action}
        <button
          class="act"
          onclick={() => {
            t.action?.run()
            dismiss(t.id)
          }}>{t.action.label}</button
        >
      {/if}
      <button class="x" aria-label={tr`Meldung schließen`} onclick={() => dismiss(t.id)}>×</button>
    </div>
  {/each}
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 80;
    display: grid;
    place-items: center;
    background: rgba(8, 9, 12, 0.55);
    backdrop-filter: blur(2px);
  }
  .dialog {
    width: min(400px, calc(100% - 32px));
    padding: var(--sp-5);
    border-radius: var(--r-lg);
    background: var(--surface-1);
    border: 1px solid var(--border);
    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.35);
    display: grid;
    gap: var(--sp-3);
  }
  h3 {
    margin: 0;
    font-size: var(--fs-16);
    font-weight: var(--fw-semibold);
  }
  p {
    margin: 0;
    color: var(--text-2);
    font-size: var(--fs-13);
    line-height: var(--lh-normal);
  }
  .actions {
    display: flex;
    justify-content: flex-end;
    gap: var(--sp-2);
    margin-top: var(--sp-2);
  }
  .danger {
    background: var(--danger);
    border-color: var(--danger);
    color: #fff;
  }
  .toasts {
    position: fixed;
    right: var(--sp-4);
    bottom: var(--sp-4);
    z-index: 90;
    display: grid;
    gap: var(--sp-2);
    justify-items: end;
    max-height: 60vh;
    overflow-y: auto;
    padding: var(--sp-1);
    pointer-events: none;
  }
  .toast {
    pointer-events: auto;
    display: flex;
    align-items: center;
    gap: 10px;
    max-width: 420px;
    overflow-wrap: anywhere;
    padding: 10px 12px;
    border-radius: var(--r-md);
    background: var(--surface-1);
    border: 1px solid var(--border-strong);
    box-shadow: 0 8px 24px rgba(0, 0, 0, 0.25);
    font-size: var(--fs-13);
    animation: in var(--dur-base) var(--ease-out);
  }
  @keyframes in {
    from {
      opacity: 0;
      transform: translateY(6px);
    }
  }
  .icon {
    width: 20px;
    height: 20px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: 50%;
    font-size: 12px;
    font-weight: var(--fw-semibold);
    background: var(--success-soft);
    color: var(--success);
  }
  .error {
    border-color: var(--danger);
  }
  .error .icon {
    background: var(--danger-soft);
    color: var(--danger);
  }
  .act {
    border: 1px solid var(--border-strong);
    border-radius: var(--r-sm);
    background: transparent;
    color: var(--accent-text);
    font: inherit;
    font-size: var(--fs-12);
    font-weight: var(--fw-semibold);
    padding: 3px 8px;
    cursor: pointer;
    max-width: 210px;
  }
  .act:hover {
    border-color: var(--accent);
  }
  .x {
    border: 0;
    background: transparent;
    color: var(--text-3);
    cursor: pointer;
    font-size: 16px;
  }
</style>
