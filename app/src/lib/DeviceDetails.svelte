<script lang="ts">
  import DualSense from './DualSense.svelte'
  import { invoke } from '@tauri-apps/api/core'
  import { connectionLabel, deviceLabel, powerLabel } from './devices'
  import { tr } from './i18n'
  import { live } from './live.svelte'
  import { inTauri, type DeviceView } from './tauri'
  import { fail } from './toasts.svelte'

  let { profile = null }: { profile?: { id: string } | null } = $props()
  let pending = $state<number | null>(null)
  const hex = (n: number | null | undefined) => n == null ? '–' : n.toString(16).padStart(4, '0').toUpperCase()

  async function identify(d: DeviceView) {
    if (pending !== null || !d.rumble || d.instance == null) return
    pending = d.instance
    try {
      await invoke('rumble_test', { key: d.key, instance: d.instance })
      await new Promise((resolve) => setTimeout(resolve, 300))
    } catch (e) {
      fail(e)
    } finally {
      pending = null
    }
  }
</script>

{#each live.devices as d (d.key)}
  {const name = $derived(deviceLabel(d, live.devices))}
  <div class="hardware" role="group" aria-label={name}>
    <div class="device-head">
      <strong>{name}</strong>
      {#if d.active}<small>{tr`steuert gerade`}</small>{/if}
      {#if d.rumble && inTauri && d.instance != null}
        <button class="btn small" disabled={pending !== null} aria-label={tr`${name} vibrieren lassen`} onclick={() => identify(d)}>
          {pending === d.instance ? tr`Vibriert …` : tr`Kurz vibrieren`}
        </button>
      {/if}
    </div>
    <dl>
      <div><dt>{tr`Verbindung`}</dt><dd>{connectionLabel(d)}</dd></div>
      <div><dt>{tr`Akkustand`}</dt><dd>{powerLabel(d)}</dd></div>
      {#if d.vendorId || d.productId}
        <div><dt>VID / PID</dt><dd><code>{hex(d.vendorId)} / {hex(d.productId)}</code></dd></div>
      {/if}
      {#if d.identity}
        <div><dt>{tr`Erkennung über`}</dt><dd>{d.identity === 'serial' ? tr`Seriennummer` : d.identity === 'path' ? tr`Gerätepfad` : tr`Steckplatz`}</dd></div>
      {/if}
    </dl>
    {#if d.dualsense && d.instance != null && inTauri}
      {const target = $derived(d.player?.id ?? profile?.id ?? null)}
      {#key d.instance + '/' + target}
        <DualSense device={d} profile={target} />
      {/key}
    {/if}
    {#if d.battery?.windowsReported}
      <small>{tr`Akkustand laut letzter Windows-Meldung. Der Wert kann verzögert sein.`}</small>
    {/if}
    {#if d.identity === 'slot'}
      <small>{tr`Ohne eindeutige Gerätekennung gelten Auswahl und Kalibrierung für den Steckplatz. Prüfe sie nach dem Wiederverbinden.`}</small>
    {/if}
  </div>
{/each}

<style>
  .hardware {
    display: grid;
    gap: var(--sp-2);
    border: 1px solid var(--border);
    border-radius: var(--r-sm);
    padding: var(--sp-2) var(--sp-3);
    overflow-wrap: anywhere;
  }
  .device-head {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--sp-2);
  }
  .device-head button { margin-left: auto; }
  small, dt {
    color: var(--text-2);
    font-size: var(--fs-12);
  }
  dl {
    display: grid;
    gap: var(--sp-2);
    grid-template-columns: repeat(auto-fit, minmax(114px, 1fr));
  }
  dl, dd { margin: 0; }
  code { font: var(--fs-12) var(--font-mono); }
</style>
