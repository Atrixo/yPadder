<script lang="ts">
  import { tr } from './i18n'
  import { live } from './live.svelte'
  import { disconnectPads, padBus, waitingForPads } from './virtual.svelte'

  let { enabled, onmapping }: { enabled: boolean; onmapping: (next: boolean) => Promise<void> } = $props()
  const status = $derived(padBus.status)
  const waiting = $derived(waitingForPads())
  const running = $derived(enabled && live.enabled)
  let changing = $state(false)

  async function change() {
    if (!status?.active || status.session == null || waiting) return
    changing = true
    try {
      await onmapping(!enabled)
    } finally {
      changing = false
    }
  }
</script>

{#if status?.active || status?.busy || padBus.operation}
  <section class="virtual-bar" aria-label={tr`Virtuelle Controller`}>
    <div role="status">
      <span class={['dot', { running: running && status?.active && !waiting }]}></span>
      <strong>{tr`Virtuelle Pads`}</strong>
      {#each status?.slots ?? [] as slot, index}<span class="slot">P{index + 1} → XInput {slot}</span>{/each}
      {#if padBus.offline}
        {tr`Status unbekannt`}
      {:else if padBus.operation === 'stop'}
        {tr`Wird getrennt …`}
      {:else if waiting}
        {tr`Verbindung wird geändert …`}
      {:else}
        {running ? tr`Nur Gamepad-Ausgabe` : tr`Weiterleitung pausiert`}
      {/if}
    </div>
    {#if status?.active && !waiting}
      <button class="btn" disabled={changing || !!padBus.operation || padBus.offline || status.busy || live.calibrating || live.osk || live.configuring} onclick={change}>
        {enabled ? tr`Weiterleitung pausieren` : tr`Weiterleitung einschalten`}
      </button>
    {/if}
    <button class="btn" disabled={!!padBus.operation || changing} onclick={disconnectPads}>{tr`Trennen`}</button>
  </section>
{/if}

<style>
  section, div {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    font-size: var(--fs-12);
  }
  section {
    padding: var(--sp-2) var(--sp-4);
    background: var(--accent-soft);
    border-bottom: 1px solid var(--border);
  }
  div {
    flex: 1;
    flex-wrap: wrap;
  }
  .slot {
    border: 1px solid var(--border-strong);
    background: var(--surface-1);
    padding: 2px 6px;
    border-radius: var(--r-sm);
    font-variant-numeric: tabular-nums;
  }
  .dot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--text-3);
  }
  .dot.running {
    background: var(--success);
  }
  button {
    height: 28px;
  }
</style>
