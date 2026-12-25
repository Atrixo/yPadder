<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { onMount } from 'svelte'
  import { trap } from './a11y'
  import { confirm, pending } from './confirm.svelte'
  import { deviceLabel } from './devices'
  import { tr } from './i18n'
  import { CONTROL_NAMES, controlName, EXTRA_IDS } from './labels'
  import { live } from './live.svelte'
  import type { ControllerCapture, ControllerChoice } from './tauri'

  interface Input {
    source: string
    direction: number
    rest: number
  }

  interface Draft {
    preferences: { name: string; icon: string; inputs: Record<string, Input> }
    defaults: Record<string, string[]>
    copies: ControllerChoice[]
  }

  let { instance, onclose, oncapture }: {
    instance: number
    onclose: () => void
    oncapture: (active: boolean) => void
  } = $props()

  const device = $derived(live.devices.find((d) => d.instance === instance))
  const setup = $derived(device?.setup)
  const raw = $derived(setup?.capture)
  const axes = ['stick.left.x', 'stick.left.y', 'stick.right.x', 'stick.right.y', 'trigger.left', 'trigger.right']
  const buttons = Object.keys(CONTROL_NAMES).filter((name) => name.startsWith('button.') && !EXTRA_IDS.includes(name))
  const targets = [...buttons, ...axes, ...EXTRA_IDS]
  let draft = $state<Draft>()
  let target = $state('button.south')
  let baseline = $state<ControllerCapture>()
  let copy = $state('')
  let busy = $state(false)
  let error = $state('')
  let disposed = false

  const name = (id: string) => id.startsWith('stick.')
    ? controlName(id.slice(0, -2), device?.family) + ' ' + id.slice(-1).toUpperCase()
    : controlName(id, device?.family)
  const label = (v: ControllerChoice) => [v.icon, v.name || tr`Controller ${v.number}`].filter(Boolean).join(' ')
  const digital = (raw: ControllerCapture) => raw.buttons.some(Boolean) || raw.hats.some(Boolean)
  const prompt = $derived(target.endsWith('.x') ? tr`Bewege den Stick nach rechts.`
    : target.endsWith('.y') ? tr`Bewege den Stick nach oben.`
    : target.startsWith('trigger.') ? tr`Drücke den Trigger ganz durch.`
    : tr`Drücke die gewünschte Taste oder bewege eine Achse.`)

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

  onMount(() => {
    if (!setup?.choices.length) void run(async () => {
      draft = await invoke<Draft>('controller_begin', { instance })
      if (disposed) await invoke('controller_cancel', { instance })
    })
    return () => {
      disposed = true
      oncapture(false)
      if (draft) void invoke('controller_cancel', { instance })
    }
  })

  function stop() {
    baseline = undefined
    oncapture(false)
  }

  function start() {
    if (!raw) return
    error = ''
    baseline = $state.snapshot(raw)
    oncapture(true)
  }

  function movement(before: ControllerCapture, after: ControllerCapture): Input[] {
    const found: Input[] = []
    after.buttons.forEach((v, i) => {
      if (v && !before.buttons[i]) found.push({ source: 'b' + i, direction: 1, rest: 0 })
    })
    after.hats.forEach((v, i) => {
      for (const mask of [1, 2, 4, 8]) {
        if ((v & mask) && !(before.hats[i] & mask)) found.push({ source: 'h' + i + '.' + mask, direction: 1, rest: 0 })
      }
    })
    after.axes.forEach((v, i) => {
      const delta = v - before.axes[i]
      if (Math.abs(delta) > 0.55) found.push({ source: 'a' + i, direction: Math.sign(delta), rest: before.axes[i] })
    })
    return found
  }

  async function assign(input: Input) {
    if (!draft) return
    const inputs = draft.preferences.inputs
    const custom = Object.keys(inputs).filter((id) => id !== target && inputs[id].source === input.source)
    const native = (draft.defaults[input.source] ?? []).filter((id) => id !== target && !inputs[id])
    const previous = [...custom, ...native].map(name).join(' · ')
    if (previous && !await confirm(tr`Eingang verschieben?`, tr`${input.source} ist bereits mit „${previous}“ verbunden. Eine gespiegelte Taste lässt sich nicht getrennt belegen. Beim Verschieben entfällt die bisherige Zuordnung.`, tr`Verschieben`)) return
    for (const id of custom) delete inputs[id]
    inputs[target] = input
  }

  $effect(() => {
    if (!baseline || !raw || busy) return
    const found = movement(baseline, raw)
    if (!found.length) return
    stop()
    if (found.length !== 1) {
      error = tr`Mehrere Eingänge erkannt. Bitte einzeln betätigen.`
    } else if (target.startsWith('stick.') && (!found[0].source.startsWith('a') || Math.abs(found[0].rest) > 0.35)) {
      error = tr`Zentriere den Stick vor der Aufnahme und bewege nur eine Achse.`
    } else {
      void run(() => assign(found[0]))
    }
  })

  function save(from: string | null) {
    void run(async () => {
      if (!draft) return
      if (from && !await confirm(tr`Gerätezuordnung übertragen?`, tr`Die Eingänge dieses Controllers werden ersetzt. Name, Symbol und Spielprofile bleiben erhalten.`, tr`Übertragen`)) return
      const preferences = $state.snapshot(draft.preferences)
      preferences.name = preferences.name.trim()
      preferences.icon = preferences.icon.trim()
      await invoke('controller_save', { instance, preferences, copyFrom: from })
      draft = undefined
      onclose()
    })
  }
</script>

<svelte:window onkeydown={(e) => {
  if (e.key === 'Escape' && !e.defaultPrevented && !pending.current && !busy) baseline ? stop() : onclose()
}} />
<div class="backdrop" role="presentation">
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="setup-title" {@attach trap} inert={!!pending.current}>
    <header>
      <h2 id="setup-title">{tr`Controller einrichten`}</h2>
      <button class="btn small" disabled={busy} onclick={onclose}>{tr`Abbrechen`}</button>
    </header>
    {#if !device || !setup}
      <p role="alert">{tr`Controller getrennt. Bitte nach dem Verbinden erneut einrichten.`}</p>
    {:else}
      <strong>{deviceLabel(device, live.devices)}</strong>
      {#if device.identity === 'slot'}
        <p>{tr`Die Kennung gilt nur für den Steckplatz.`}</p>
      {:else if device.identity === 'path'}
        <p>{tr`Die Kennung gilt für den Anschluss und kann sich beim Umstecken ändern.`}</p>
      {/if}
      {#if setup.choices.length}
        <p>{tr`Die Gerätekennung ist mehrdeutig. Drücke eine Taste zur Erkennung und wähle den passenden Controller. Bis dahin bleibt seine Ausgabe aus.`}</p>
        <strong role="status">{setup.pressed ? tr`Taste erkannt` : tr`Warte auf Tastendruck …`}</strong>
        <div class="actions">
          {#each setup.choices as choice}
            <button class="btn" disabled={busy} onclick={() => run(async () => {
              await invoke('controller_confirm', { instance, key: choice.key })
              onclose()
            })}>{label(choice)}</button>
          {/each}
        </div>
      {:else if draft}
        <p>{tr`Die Ausgabe pausiert. Änderungen gelten für dieses Gerät in allen Profilen.`}</p>
        <div class="identity">
          <label>{tr`Gerätename`}<input maxlength="48" bind:value={draft.preferences.name} placeholder={device.name} /></label>
          <label>{tr`Symbol`}<input maxlength="8" bind:value={draft.preferences.icon} placeholder="★" /></label>
        </div>
        <div class="capture">
          <label>{tr`Ziel am Controller`}
            <select bind:value={target} disabled={busy || !!baseline}>
              {#each targets as id}
                <option value={id}>{name(id)}</option>
              {/each}
            </select>
          </label>
          <button class="btn" disabled={busy || !raw || (!baseline && digital(raw))} onclick={() => baseline ? stop() : start()}>
            {baseline ? tr`Aufnahme stoppen` : tr`Eingang erfassen`}
          </button>
          <p role="status">{baseline ? prompt : tr`Tasten loslassen und Sticks zentrieren`}</p>
        </div>
        {#if raw}
          <p>{tr`${raw.buttons.length} Tasten · ${raw.axes.length} Achsen · ${raw.hats.length} Steuerkreuze`}</p>
        {/if}
        <div class="list">
          {#each Object.entries(draft.preferences.inputs) as [id, input]}
            <div class="row">
              <code>{input.source}{input.direction < 0 ? ' −' : ''}</code>
              <span>{name(id)}</span>
              <button class="btn small" aria-label={tr`${name(id)} entfernen`} disabled={busy || !!baseline} onclick={() => { if (draft) delete draft.preferences.inputs[id] }}>{tr`Entfernen`}</button>
            </div>
          {:else}
            <p>{setup.needsSetup ? tr`Noch keine Eingänge verbunden.` : tr`Die Standardzuordnung ist aktiv.`}</p>
          {/each}
        </div>
        {#if draft.copies.length}
          <div class="capture">
            <label>{tr`Von baugleichem Controller`}
              <select bind:value={copy} disabled={busy || !!baseline}>
                <option value="">{tr`Auswählen`}</option>
                {#each draft.copies as choice}
                  <option value={choice.key}>{label(choice)}</option>
                {/each}
              </select>
            </label>
            <button class="btn" disabled={busy || !!baseline || !copy} onclick={() => save(copy)}>{tr`Übertragen`}</button>
          </div>
        {/if}
        <footer>
          <button class="btn" disabled={busy || !!baseline} onclick={() => { if (draft) draft.preferences = { name: '', icon: '', inputs: {} } }}>{tr`Zurücksetzen`}</button>
          <button class="btn primary" disabled={busy || !!baseline || !raw} onclick={() => save(null)}>{tr`Speichern`}</button>
        </footer>
      {/if}
    {/if}
    {#if error}<p role="alert">{error}</p>{/if}
  </div>
</div>

<style>
  .backdrop { display: grid; place-items: center; position: fixed; inset: 0; z-index: 70; background: rgb(8 9 12 / 55%); backdrop-filter: blur(2px); }
  .dialog {
    width: min(558px, 94vw);
    max-height: 94vh;
    display: flex;
    flex-direction: column;
    gap: var(--sp-3);
    padding: var(--sp-4);
    overflow: auto;
    border-radius: var(--r-lg);
    background: var(--surface-1);
    border: 1px solid var(--border);
    box-shadow: var(--shadow-1);
    font-size: var(--fs-13);
    overflow-wrap: anywhere;
  }
  header, footer, .actions, .row { display: flex; align-items: center; gap: var(--sp-2); justify-content: space-between; }
  .actions { justify-content: start; flex-wrap: wrap; }
  h2, p { margin: 0; }
  h2 { font-size: var(--fs-16); }
  label { display: grid; gap: var(--sp-1); }
  label, p { color: var(--text-2); }
  [role="alert"] { color: var(--danger); }
  [role="status"] { color: var(--accent-text); }
  .identity, .capture { display: grid; grid-template-columns: minmax(0, 1fr) 154px; align-items: end; gap: var(--sp-2); }
  .capture p { grid-column: 1 / -1; }
  input, select {
    min-width: 0;
    height: 32px;
    background: var(--surface-1);
    color: var(--text-1);
    border: 1px solid var(--border-strong);
    border-radius: var(--r-sm);
    font: inherit;
    padding: 0 8px;
  }
  .row + .row { margin-top: 6px; }
  .row span { flex: 1; }
  .row code { width: 52px; }
  .list { overflow: auto; min-height: 28px; max-height: 132px; }
  .list, .capture { background: var(--surface-2); border-radius: var(--r-sm); padding: 10px; }
</style>
