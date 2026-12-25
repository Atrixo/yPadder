<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { onDestroy } from 'svelte'
  import { confirm } from './confirm.svelte'
  import { tr } from './i18n'
  import type { DeviceView } from './tauri'
  import { toast } from './toasts.svelte'

  type Color = [number, number, number]
  interface Snapshot {
    name: string
    layers: string[]
    preferences: { colors: (Color | null)[]; left: number; right: number }
    armed: boolean
  }

  let { device, profile }: { device: DeviceView; profile: string | null } = $props()
  const status = $derived(device.dualsense!)
  const link = $derived(status.link === 'usb' ? 'USB' : 'Bluetooth')
  const palette: Color[] = [[36, 112, 235], [42, 191, 102], [220, 95, 29], [194, 62, 165], [108, 80, 238], [28, 186, 212]]
  const hex = (color: Color) => '#' + color.map((v) => v.toString(16).padStart(2, '0')).join('')
  const rgb = (text: string): Color => [1, 3, 5].map((i) => parseInt(text.slice(i, i + 2), 16)) as Color

  let draft = $state<Snapshot>()
  let busy = $state(false)
  let error = $state('')
  let disposed = false
  const empty = $derived(!draft?.preferences.colors.some(Boolean) && !draft?.preferences.left && !draft?.preferences.right)

  onDestroy(() => { disposed = true })

  async function run(action: () => Promise<void>) {
    if (busy) return
    busy = true
    error = ''
    try {
      await action()
    } catch (e) {
      error = String(e)
    } finally {
      busy = false
    }
  }

  function edit() {
    if (draft) draft = undefined
    else void run(async () => {
      draft = await invoke<Snapshot>('dualsense_load', { instance: device.instance, key: device.key, profile })
    })
  }

  function save() {
    void run(async () => {
      if (!draft) return
      const armed = draft.armed && !empty
      if (armed && !await confirm(tr`DualSense-Effekte freigeben?`, tr`Mit aktivem Mapping können sich Lichtleiste und Triggerwiderstand sofort ändern. Die Freigabe endet beim Trennen.`, tr`Freigeben`, tr`Abbrechen`, false)) return
      if (disposed) return
      await invoke('dualsense_save', {
        instance: device.instance, key: device.key, profile,
        preferences: $state.snapshot(draft.preferences), armed,
      })
      draft = undefined
      toast(tr`DualSense-Einstellungen lokal gespeichert`)
    })
  }

  function stop() {
    void run(async () => {
      await invoke('dualsense_stop', { instance: device.instance })
      if (draft) draft.armed = false
    })
  }
</script>

<div class="effects">
  <div class="row">
    <strong>DualSense · {link} · {tr`Experimentell`}</strong>
    <button class="btn small" disabled={busy || !profile} aria-expanded={!!draft} onclick={edit}>{draft ? tr`Abbrechen` : tr`Licht und Trigger`}</button>
    {#if status.armed || status.active}
      <button class="btn small" disabled={busy} onclick={stop}>{tr`Alle Effekte stoppen`}</button>
    {/if}
  </div>
  <p>{tr`An echter Hardware ungeprüft.`}
    {#if !profile}{tr`Öffne zuerst ein Profil.`}{/if}
    {#if status.active}{tr`Effekt an SDL übergeben.`}{:else if status.armed}{tr`Freigegeben für diese Verbindung.`}{/if}
  </p>
  {#if status.failed}
    <p role="alert">{status.resetPending ? tr`Zurücksetzen fehlgeschlagen. yPadder versucht es erneut.` : tr`SDL hat die Ausgabe abgelehnt. Die Effekte bleiben bis zur erneuten Freigabe aus.`}</p>
  {/if}
  {#if draft}
    <fieldset disabled={busy}>
      <legend>{tr`Profil`} · {draft.name}</legend>
      <p>{tr`Diese Einstellungen gelten nur für diesen Controller und diese Verbindungsart. Sie bleiben beim Teilen des Profils lokal.`}</p>
      {#if status.link === 'bluetooth'}
        <p>{tr`Erweiterte Bluetooth-Berichte können andere DirectInput-Anwendungen bis zur nächsten Verbindung beeinträchtigen.`}</p>
      {/if}
      <b>{tr`Lichtleiste je Ebene`}</b>
      <div class="layers">
        {#each draft.layers as layer, index}
          {const color = $derived(draft.preferences.colors[index])}
          <div class="row">
            <label>
              <input type="checkbox" checked={!!color} onchange={(e) => {
                if (draft) draft.preferences.colors[index] = e.currentTarget.checked ? [...palette[index % palette.length]] : null
              }} />
              {index + 1} · {layer}
            </label>
            {#if color}
              <input type="color" aria-label={tr`Farbe für ${layer}`} value={hex(color)} oninput={(e) => {
                if (draft) draft.preferences.colors[index] = rgb(e.currentTarget.value)
              }} />
            {/if}
          </div>
        {/each}
      </div>
      <b>{tr`Triggerwiderstand`}</b>
      {#each ['left', 'right'] as side, i}
        {const key = $derived(side === 'left' ? 'left' : 'right')}
        <label class="force">
          {i === 0 ? 'L2' : 'R2'}
          <input type="range" min="0" max="8" step="1" aria-label={i === 0 ? 'L2' : 'R2'} bind:value={draft.preferences[key]} />
          <span>{draft.preferences[key] || tr`Aus`}</span>
        </label>
      {/each}
      <label>
        <input type="checkbox" disabled={empty || status.resetPending} checked={draft.armed && !empty} onchange={(e) => {
          if (draft) draft.armed = e.currentTarget.checked
        }} />
        {tr`Beim Speichern für diese Verbindung freigeben`}
      </label>
      <div class="row">
        <button class="btn small" onclick={() => {
          if (!draft) return
          draft.preferences = { colors: draft.layers.map(() => null), left: 0, right: 0 }
          draft.armed = false
        }}>{tr`Zurücksetzen`}</button>
        <button class="btn primary small" disabled={draft.armed && status.resetPending} onclick={save}>{tr`Speichern`}</button>
      </div>
    </fieldset>
  {/if}
  {#if error}<p role="alert">{error}</p>{/if}
</div>

<style>
  .effects, fieldset { display: grid; gap: var(--sp-2); min-width: 0; }
  .effects { background: var(--surface-2); padding: var(--sp-3); border-radius: var(--r-sm); }
  .row, label { display: flex; align-items: center; gap: var(--sp-2); flex-wrap: wrap; }
  .row > strong, .row > label { margin-right: auto; }
  fieldset { padding: var(--sp-2); margin: 0; border: 1px solid var(--border); border-radius: var(--r-sm); }
  legend { font-weight: var(--fw-semibold); padding: 2px var(--sp-1); }
  .layers { display: grid; gap: 6px var(--sp-3); grid-template-columns: repeat(auto-fit, minmax(min(178px, 100%), 1fr)); }
  .force { display: grid; grid-template-columns: 2em minmax(0, 1fr) 3em; }
  input[type="range"] { width: 100%; }
  input[type="color"] { width: 36px; height: 24px; padding: 1px; border: 1px solid var(--border); background: transparent; cursor: pointer; }
  p { color: var(--text-2); margin: 0; font-size: var(--fs-12); }
  [role="alert"] { color: var(--danger); }
</style>
