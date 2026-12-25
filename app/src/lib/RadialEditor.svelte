<script lang="ts">
  import { untrack } from 'svelte'
  import { trap } from './a11y'
  import { tr } from './i18n'
  import { buttonName, controlName, pressIds } from './labels'
  import { family } from './live.svelte'
  import { menuGroups } from './outputMenu'
  import { radialLabel, type RadialConfig } from './radial'
  import RadialWheel from './RadialWheel.svelte'
  import type { ProfileView } from './tauri'

  let { profile, onsave, onclose }: {
    profile: ProfileView
    onsave: (menus: RadialConfig[], source: ProfileView) => Promise<void>
    onclose: () => void
  } = $props()

  const buttons = $derived(pressIds(profile).filter((id) => id.startsWith('button.') && id !== 'button.east'))
  const fam = $derived(family())
  let menus = $state<RadialConfig[]>(untrack(() => structuredClone(profile.radial ?? [])))
  let index = $state(0)
  let selected = $state(0)
  let error = $state('')
  let saving = $state(false)
  const menu = $derived(menus[index])
  const sector = $derived(menu?.sectors[selected])
  const available = $derived(buttons.filter((b) => !menus.some((m) => m.activation === b)))
  const groups = $derived(menuGroups(profile, 0, 'up', false).map((g) => ({
    title: g.title,
    items: g.items.filter(([id]) => /^(mouse:|wheel:|key:|macro:|action:keyboard$)/.test(id)),
  })).filter((g) => g.items.length))
  const keys = [
    ...'ABCDEFGHIJKLMNOPQRSTUVWXYZ'.split('').map((l) => 'Key' + l),
    ...'0123456789'.split('').map((n) => 'Digit' + n),
    ...Array.from({ length: 12 }, (_, i) => 'F' + (i + 1)),
    'ControlLeft', 'ControlRight', 'ShiftLeft', 'ShiftRight', 'AltLeft', 'AltRight',
    'Space', 'Enter', 'Backspace', 'ArrowUp', 'ArrowDown', 'ArrowLeft', 'ArrowRight',
  ]
  const exclusive = (id: string) => id.startsWith('macro:') || id === 'action:keyboard'
  const empty = () => ({ label: '', outputs: [] })
  const label = (id: string) => radialLabel(id, profile)

  function choose(i: number) {
    index = i
    selected = 0
    error = ''
  }

  function create() {
    const activation = available.find((id) => !profile.bindings.some((b) => b.control === id || b.chord === id)) ?? available[0]
    if (!activation) return
    menus.push({ name: tr`Radialmenü ${menus.length + 1}`, activation, stick: 'right', sectors: Array.from({ length: 4 }, empty) })
    choose(menus.length - 1)
  }

  function append(id: string) {
    if (!id || sector.outputs.includes(id) || sector.outputs.length >= 8) return
    if (exclusive(id) || sector.outputs.some(exclusive)) sector.outputs = [id]
    else sector.outputs.push(id)
  }

  async function save() {
    if (saving) return
    saving = true
    try {
      await onsave($state.snapshot(menus), profile)
      onclose()
    } catch (e) {
      error = String(e)
    } finally {
      saving = false
    }
  }
</script>

<div class="backdrop" role="presentation" onkeydown={(e) => {
  if (e.key === 'Escape' && !saving) onclose()
}}>
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="radial-title" {@attach trap}>
    <h2 id="radial-title">{tr`Radialmenüs`} · {profile.name}</h2>
    <div class="row">
      {#if menus.length}
        <select aria-label={tr`Radialmenü auswählen`} value={index} onchange={(e) => choose(Number(e.currentTarget.value))}>
          {#each menus as entry, i}<option value={i}>{entry.name} · {buttonName(entry.activation, fam)}</option>{/each}
        </select>
      {/if}
      <button class="btn" disabled={!available.length} onclick={create}>{tr`+ Radialmenü`}</button>
      {#if menu}
        <button class="btn" onclick={() => { menus.splice(index, 1); choose(Math.max(0, index - 1)) }}>{tr`Menü löschen`}</button>
      {/if}
    </div>
    <p>{tr`Bei aktivem Mapping die Menütaste halten, den Stick zum Sektor bewegen und die Taste loslassen. Zum Abbrechen den Stick zentrieren oder ${buttonName('button.east', fam)} drücken.`}</p>
    {#if menu && sector}
      <div class="layout">
        <div class="preview">
          <RadialWheel menu={{
            name: menu.name,
            labels: menu.sectors.map((s) => s.outputs.length ? s.label.trim() || s.outputs.map(label).join(' + ') : '–'),
            selected,
          }} onselect={(i) => (selected = i)} />
        </div>
        <div class="fields">
          <label>{tr`Menüname`}<input maxlength="40" bind:value={menu.name} /></label>
          <div class="pair">
            <label>{tr`Menütaste`}
              <select bind:value={menu.activation}>
                {#each buttons as id}
                  <option value={id} disabled={menu.activation !== id && !available.includes(id)}>{controlName(id, fam)}</option>
                {/each}
              </select>
            </label>
            <label>{tr`Auswahl`}
              <select bind:value={menu.stick}>
                <option value="left">{tr`Linker Stick`}</option>
                <option value="right">{tr`Rechter Stick`}</option>
              </select>
            </label>
          </div>
          {#if profile.bindings.some((b) => b.control === menu.activation || b.chord === menu.activation)}
            <p class="warning">{tr`Die Menütaste hat Vorrang vor ihrer normalen Belegung auf allen Ebenen.`}</p>
          {/if}
          <div class="row">
            <b>{tr`Sektor ${selected + 1} von ${menu.sectors.length}`}</b>
            <button class="btn" aria-label={tr`Sektor entfernen`} disabled={menu.sectors.length <= 2} onclick={() => {
              menu.sectors.splice(selected, 1)
              selected = Math.min(selected, menu.sectors.length - 1)
            }}>−</button>
            <button class="btn" aria-label={tr`Sektor hinzufügen`} disabled={menu.sectors.length >= 12} onclick={() => {
              menu.sectors.splice(selected + 1, 0, empty())
              selected++
            }}>+</button>
          </div>
          <label>{tr`Sektorname`}<input maxlength="32" bind:value={sector.label} placeholder={tr`Automatisch`} /></label>
          <label>{tr`Aktion hinzufügen`}
            <select disabled={sector.outputs.length >= 8} onchange={(e) => {
              append(e.currentTarget.value)
              e.currentTarget.selectedIndex = 0
            }}>
              <option value="">{tr`Taste, Maus, Makro …`}</option>
              <optgroup label={tr`Tastatur`}>
                {#each keys as key}<option value={`key:${key}`}>{label(`key:${key}`)}</option>{/each}
              </optgroup>
              {#each groups as group}
                <optgroup label={group.title}>
                  {#each group.items as [id, text]}<option value={id}>{text}</option>{/each}
                </optgroup>
              {/each}
            </select>
          </label>
          <div class="row">
            {#each sector.outputs as id, i}
              <button class="btn" aria-label={tr`${label(id)} entfernen`} onclick={() => sector.outputs.splice(i, 1)}>{label(id)} ×</button>
            {:else}
              <p>{tr`Ein leerer Sektor bricht die Auswahl ab.`}</p>
            {/each}
          </div>
          <p>{tr`Makros laufen einmal. Makros und Bildschirmtastatur ersetzen andere Sektoraktionen.`}</p>
        </div>
      </div>
    {/if}
    {#if error}<p role="alert">{error}</p>{/if}
    <footer>
      <button class="btn" disabled={saving} onclick={onclose}>{tr`Abbrechen`}</button>
      <button class="btn primary" disabled={saving || menus.some((m) => !m.name.trim())} onclick={save}>{tr`Speichern`}</button>
    </footer>
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 65;
    display: grid;
    place-items: center;
    background: rgb(8 9 12 / 55%);
    backdrop-filter: blur(2px);
  }
  .dialog {
    display: grid;
    gap: var(--sp-3);
    width: min(810px, 96vw);
    max-height: 95vh;
    overflow: auto;
    padding: var(--sp-4);
    border: 1px solid var(--border);
    border-radius: var(--r-lg);
    background: var(--surface-1);
    box-shadow: var(--shadow-1);
    font-size: var(--fs-13);
  }
  h2, p {
    margin: 0;
    overflow-wrap: anywhere;
  }
  h2 {
    font-size: var(--fs-16);
  }
  p, label {
    font-size: var(--fs-12);
    color: var(--text-2);
  }
  .layout, .pair {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--sp-3);
  }
  .preview {
    align-self: center;
    padding: var(--sp-2);
  }
  .fields, label {
    display: grid;
    min-width: 0;
    gap: var(--sp-2);
  }
  label {
    gap: 3px;
  }
  input, select {
    min-width: 0;
    max-width: 100%;
    height: 30px;
    border: 1px solid var(--border-strong);
    border-radius: var(--r-sm);
    padding: 0 8px;
    background: var(--surface-1);
    color: var(--text-1);
    font: inherit;
    font-size: var(--fs-13);
  }
  .row, footer {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--sp-2);
  }
  .row b {
    margin-right: auto;
  }
  .warning, [role='alert'] {
    color: var(--danger);
  }
  footer {
    justify-content: flex-end;
  }
</style>
