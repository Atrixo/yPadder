<script lang="ts">
  import license from './vigem-client-license.txt?raw'
  import { invoke } from '@tauri-apps/api/core'
  import { onMount } from 'svelte'
  import { tr } from './i18n'
  import { connectionLabel, deviceLabel } from './devices'
  import { controlName } from './labels'
  import { live } from './live.svelte'
  import { inTauri } from './tauri'
  import { connectPads, eligible, loadGroups, newGroup, padBus, padButtons, refreshPads, storeGroups, waitingForPads, type VirtualGroup } from './virtual.svelte'

  let { enabled, onmapping }: { enabled: boolean; onmapping: (next: boolean) => Promise<void> } = $props()
  let draft = $state(loadGroups())
  let saved = $state(true)
  let changing = $state(false)
  let opening = $state(false)
  let toolError = $state('')
  const status = $derived(padBus.status)
  const waiting = $derived(waitingForPads())
  const frozen = $derived(!!status?.active || waiting)
  const groups = $derived(status?.active && status.config ? status.config.groups : draft)
  const devices = $derived(live.backend === 'SDL3' ? live.devices : [])
  const ready = $derived(devices.filter(eligible))
  const missing = $derived(groups.some((g) => g.keys.some((key) => !ready.some((d) => d.key === key))))
  const empty = $derived(groups.some((g) => !g.keys.length))
  const blocked = $derived(frozen || padBus.offline || !status?.driver || missing || empty || live.calibrating || live.configuring || live.osk || enabled || live.enabled)
  const options = [
    ['swapSticks', tr`Sticks tauschen`],
    ['swapTriggers', tr`Trigger tauschen`],
    ['invertLeftY', tr`Linke Y-Achse umkehren`],
    ['invertRightY', tr`Rechte Y-Achse umkehren`],
  ] as const

  onMount(() => { if (!padBus.operation) void refreshPads() })

  function persist() {
    saved = storeGroups(draft)
    padBus.error = ''
  }

  function assign(index: number, key: string, checked: boolean) {
    if (frozen) return
    const keys = draft[index].keys.filter((k) => k !== key)
    if (checked && ready.some((device) => device.key === key) && !draft.some((g) => g.keys.includes(key))) keys.push(key)
    draft[index].keys = keys
    persist()
  }

  function remap(group: VirtualGroup, input: string, output: string) {
    if (frozen) return
    if (input === output) delete group.buttons[input]
    else group.buttons[input] = output
    persist()
  }

  async function disableMapping() {
    changing = true
    try {
      await onmapping(false)
    } finally {
      changing = false
    }
  }

  async function openHidHide() {
    opening = true
    toolError = ''
    try {
      await invoke('open_hidhide')
    } catch (e) {
      toolError = String(e)
    } finally {
      opening = false
    }
  }
</script>

<section class="virtual" aria-label={tr`Gamepad-Ausgabe`}>
  <header>
    <div class="top">
      <h3>{tr`Virtuelle Controller`}</h3>
      <span class="tag">{tr`Experimentell`}</span>
    </div>
    <p>{tr`Ein oder zwei Spieler können je ein virtuelles Pad nutzen. Mehrere Geräte am selben Platz steuern es gemeinsam. Die Erkennung im Spiel ist noch nicht geprüft.`}</p>
  </header>

  {#if !inTauri}
    <p class="notice">{tr`Die virtuelle Ausgabe ist nur in der Windows-App verfügbar.`}</p>
  {:else}
    <div class="status">
      <div>
        <strong>{padBus.offline ? tr`Status unbekannt` : waiting ? tr`Verbindung wird geändert …` : status?.active ? tr`Verbunden` : status ? tr`Nicht verbunden` : tr`Warte auf Messwerte …`}</strong>
        <p>{status?.driver ? tr`ViGEmBus erkannt` : status && !padBus.offline ? tr`ViGEmBus fehlt` : '–'} · {live.backend || '–'}</p>
      </div>
      <div class="actions">
        {#if !frozen}
          <button class="btn" disabled={changing} onclick={refreshPads}>{tr`Erneut prüfen`}</button>
          {#if enabled || live.enabled}
            <button class="btn" disabled={changing} onclick={disableMapping}>{tr`Mapping ausschalten`}</button>
          {/if}
          <button class="btn primary" disabled={blocked || changing} onclick={() => { if (!blocked) void connectPads(draft) }}>{tr`Pads verbinden`}</button>
        {/if}
      </div>
    </div>
    {#if padBus.error || status?.error}
      <p class="error" role="alert">{padBus.error || status?.error}</p>
    {/if}
    {#if padBus.offline}
      <p class="error" role="alert">{tr`Der Verbindungsstatus ist nicht verfügbar. Prüfe ihn erneut.`}</p>
    {:else if waiting}
      <p class="notice">{tr`Warte auf die Spielerplätze. Bis dahin bleibt die Weiterleitung gesperrt.`}</p>
    {:else if status?.active}
      <p class="notice">{tr`Oben im Fenster kannst du die Weiterleitung ein- oder ausschalten. Zum Ändern der Plätze zuerst trennen. Trennen und Not-Aus schalten das Mapping aus.`}</p>
    {:else if status && !status.driver}
      <p class="notice">{tr`ViGEmBus wird nicht mehr gepflegt. yPadder nutzt nur eine vorhandene Installation. Tastatur und Maus funktionieren auch ohne diesen Treiber.`}</p>
    {:else if live.backend !== 'SDL3'}
      <p class="notice">{tr`Die Weiterleitung benötigt das SDL3-Eingabebackend.`}</p>
    {:else if live.calibrating || live.configuring || live.osk}
      <p class="notice">{tr`Beende zuerst die Kalibrierung, die Einrichtung oder die Bildschirmtastatur.`}</p>
    {:else if enabled || live.enabled}
      <p class="notice">{tr`Schalte vor dem Verbinden das Mapping aus. Schalte es danach für die virtuelle Ausgabe wieder ein.`}</p>
    {/if}
    {#if missing}
      <p class="notice">{tr`Eine gespeicherte Zuordnung ist nicht verfügbar. Verbinde das Gerät wieder oder löse die Zuordnung.`}</p>
    {/if}

    <div class="top">
      <h4>{tr`Spielerplätze`}</h4>
      {#if !frozen}
        <button class="btn" onclick={() => {
          if (draft.length === 1) draft.push(newGroup())
          else draft.pop()
          persist()
        }}>{draft.length === 1 ? tr`Zweiten Platz hinzufügen` : tr`Zweiten Platz entfernen`}</button>
      {/if}
    </div>
    <div class="groups">
      {#each groups as group, i}
        {const title = $derived(tr`Spieler ${i + 1}`)}
        {const assigned = $derived(ready.filter((d) => group.keys.includes(d.key)))}
        {const family = $derived(assigned.length === 1 ? assigned[0].family : 'xbox')}
        <fieldset disabled={frozen} aria-label={title}>
          <div class="top">
            <h4><span class="number">{i + 1}</span> {title}</h4>
            {#if status?.active && status.slots[i]}
              <strong class="slot">XInput {status.slots[i]}</strong>
            {:else}
              <small>{group.keys.length ? tr`${assigned.length} verbunden` : tr`Gerät auswählen`}</small>
            {/if}
          </div>
          <div class="devices">
            {#each devices as device (device.key)}
              {const selected = $derived(group.keys.includes(device.key))}
              {const owner = $derived(groups.findIndex((g) => g.keys.includes(device.key)))}
              {const used = $derived(owner !== -1 && owner !== i)}
              <label class={['device', { selected, muted: used || !eligible(device) }]}>
                <input type="checkbox" checked={selected} disabled={used || !eligible(device)} onchange={(e) => assign(i, device.key, e.currentTarget.checked)} />
                <span>
                  <strong>{deviceLabel(device, devices)}</strong>
                  <small>
                    {#if !eligible(device)}{tr`Erst in der Seitenleiste einrichten`}
                    {:else if used}{tr`Bereits bei Spieler ${owner + 1}`}
                    {:else}{connectionLabel(device)}{device.identity === 'slot' ? ` · ${tr`Zuordnung gilt für den Steckplatz.`}` : ''}{/if}
                  </small>
                </span>
              </label>
            {:else}
              <p>{tr`Kein Controller verbunden`}</p>
            {/each}
            {#each group.keys.filter((k) => !ready.some((d) => d.key === k)) as key, n (key)}
              <div class="top unavailable">
                <span>{tr`Gerät ${n + 1} nicht verfügbar`}</span>
                {#if !frozen}<button class="btn" onclick={() => assign(i, key, false)}>{tr`Zuordnung aufheben`}</button>{/if}
              </div>
            {/each}
          </div>
          <div class="options">
            {#each options as [key, label]}
              <label><input type="checkbox" checked={group[key]} onchange={(e) => { group[key] = e.currentTarget.checked; persist() }} />{label}</label>
            {/each}
          </div>
          <label><input type="checkbox" checked={group.rumble} onchange={(e) => { group.rumble = e.currentTarget.checked; persist() }} />{tr`Vibration vom Spiel weiterleiten`}</label>
          {#if group.rumble && assigned.some((d) => d.rumble === false)}
            <small>{tr`Mindestens ein Gerät meldet keine Vibrationsunterstützung.`}</small>
          {/if}
          <details>
            <summary>{tr`Tasten umbelegen`} · {Object.keys(group.buttons).length}</summary>
            <div class="bindings">
              {#each padButtons as id}
                <label>
                  <span>{controlName(id, family)}</span>
                  <select value={group.buttons[id] ?? id} aria-label={tr`Ziel für ${controlName(id, family)}`} onchange={(e) => remap(group, id, e.currentTarget.value)}>
                    {#each padButtons as output}
                      <option value={output}>{controlName(output, 'xbox')}</option>
                    {/each}
                  </select>
                </label>
              {/each}
            </div>
            <button class="btn" disabled={!Object.keys(group.buttons).length} onclick={() => { group.buttons = {}; persist() }}>{tr`Tasten zurücksetzen`}</button>
          </details>
        </fieldset>
      {/each}
    </div>
    <p>{tr`Jeder Platz braucht mindestens ein eigenes Gerät. Bei eingeschalteter Weiterleitung gehen Eingaben ausschließlich an virtuelle Pads. Tastatur- und Mausprofile pausieren.`}</p>
    {#if !saved}
      <p class="error" role="alert">{tr`Die Zuordnungen konnten nicht lokal gespeichert werden.`}</p>
    {:else}
      <p>{tr`Die Auswahl bleibt auf diesem Computer. Verbinde die Pads nach jedem Neustart selbst.`}</p>
    {/if}

    <aside>
      <h4>{tr`Doppelte Eingaben vermeiden`}</h4>
      <p>{tr`Das Spiel kann echte und virtuelle Pads gleichzeitig erkennen. Wähle im Spiel nur das virtuelle Pad aus und prüfe weitere Mapper wie Steam Input.`}</p>
      {#if status?.hidhide}
        <p>{tr`HidHide ist optional. yPadder ändert keine Gerätesichtbarkeit.`}</p>
        <ol>
          <li>{tr`Füge zuerst die laufende yPadder-EXE in HidHide zur Liste der erlaubten Anwendungen hinzu.`}</li>
          <li>{tr`Verberge nur die ausgewählten physischen Controller. Lass virtuelle Pads, Maus und Tastatur sichtbar. Prüfe die Eingaben in yPadder.`}</li>
          <li>{tr`Zum Rückgängigmachen öffne HidHide und entferne die Geräteauswahl oder deaktiviere das Verbergen. Das Trennen in yPadder hebt diese Einstellung nicht auf.`}</li>
        </ol>
        <button class="btn" disabled={opening || padBus.offline} onclick={openHidHide}>{tr`HidHide öffnen`}</button>
        {#if toolError}<p class="error" role="alert">{toolError}</p>{/if}
      {/if}
    </aside>
    <details><summary>vigem-client 0.1.4 · MIT</summary><p style="white-space: pre-line">{license}</p></details>
  {/if}
</section>

<style>
  .virtual, fieldset, .devices, .device span, .bindings, aside {
    display: grid;
    gap: var(--sp-3);
    min-width: 0;
  }
  .virtual {
    font-size: var(--fs-13);
    overflow-wrap: anywhere;
  }
  .top, .status, .actions, label, h4 {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
  }
  .top, .status, .actions {
    flex-wrap: wrap;
  }
  .status, .top {
    justify-content: space-between;
  }
  h3, h4, p, fieldset, ol {
    margin: 0;
  }
  h3 {
    font-size: var(--fs-16);
  }
  h4 {
    font-size: var(--fs-14);
  }
  p, small, ol {
    color: var(--text-2);
    line-height: 1.5;
  }
  small {
    font-size: var(--fs-12);
  }
  strong {
    font-weight: var(--fw-medium);
  }
  header .top {
    justify-content: flex-start;
  }
  header p {
    margin-top: var(--sp-1);
  }
  .tag, .number, .slot {
    padding: 3px 8px;
    background: var(--accent-soft);
    color: var(--accent-text);
    font-size: var(--fs-12);
    border-radius: var(--r-sm);
    font-weight: var(--fw-semibold);
  }
  .status, fieldset, aside {
    padding: var(--sp-3);
    border-radius: var(--r-md);
    border: 1px solid var(--border);
    background: var(--surface-1);
  }
  .notice, .error {
    padding: var(--sp-2) var(--sp-3);
    background: var(--surface-2);
    border-radius: var(--r-sm);
  }
  .error {
    color: var(--danger);
  }
  .groups, .options {
    display: grid;
    gap: var(--sp-3);
    grid-template-columns: repeat(auto-fit, minmax(min(285px, 100%), 1fr));
    align-items: start;
  }
  .options {
    grid-template-columns: repeat(auto-fit, minmax(min(205px, 100%), 1fr));
    gap: var(--sp-2);
  }
  .devices, .bindings {
    gap: var(--sp-1);
  }
  .device span {
    gap: 0;
  }
  .device, .unavailable {
    padding: var(--sp-2);
    border-radius: var(--r-sm);
    background: var(--surface-2);
    border: 1px solid transparent;
  }
  .device.selected {
    background: var(--accent-soft);
    border-color: var(--accent);
  }
  .device.muted {
    color: var(--text-3);
  }
  label, summary {
    cursor: pointer;
  }
  input {
    margin: 0;
    accent-color: var(--accent);
  }
  details {
    border-top: 1px solid var(--border);
    padding-top: var(--sp-2);
  }
  summary {
    color: var(--accent-text);
    font-weight: var(--fw-medium);
  }
  .bindings {
    margin: var(--sp-2) 0;
    grid-template-columns: repeat(auto-fit, minmax(min(255px, 100%), 1fr));
    column-gap: var(--sp-4);
  }
  .bindings label {
    display: grid;
    grid-template-columns: minmax(0, 1fr) minmax(0, 1.2fr);
    font-size: var(--fs-12);
  }
  select {
    min-width: 0;
    height: 30px;
    padding: 0 6px;
    border-radius: var(--r-sm);
    border: 1px solid var(--border-strong);
    color: var(--text-1);
    background: var(--surface-1);
    font: inherit;
  }
  ol {
    padding-left: var(--sp-5);
  }
  aside .btn {
    justify-self: start;
  }
</style>
