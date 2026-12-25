<script lang="ts">
  import { untrack } from 'svelte'
  import { trap } from './a11y'
  import { tr } from './i18n'
  import {
    defaultLayout, exportLayout, importLayout, readImage, saveLayout, targetName,
    targets, type Layout, type Point,
  } from './layout'
  import LayoutSurface from './LayoutSurface.svelte'
  import { live } from './live.svelte'
  import { inTauri } from './tauri'

  let { source, current, onclose, onsaved }: {
    source: { layout: Layout | null; device: string; name: string }
    current: string
    onclose: () => void
    onsaved: () => void
  } = $props()

  let layout = $state.raw<Layout>(untrack(() => source.layout ?? defaultLayout()))
  let selected = $state(untrack(() => Object.keys(layout.points)[0] ?? 'Button1'))
  const point = $derived(layout.points[selected])
  let busy = $state(false)
  let reset = $state(false)
  let error = $state('')
  let status = $state('')
  let imageFile: HTMLInputElement
  let controllerFile: HTMLInputElement
  let picker = $state<HTMLSelectElement>()
  const canSave = $derived(!busy && current === source.device && (reset || Object.keys(layout.points).length > 0))

  function update(p: Point) {
    const points = { ...layout.points, [selected]: p }
    if (selected.startsWith('Stick')) {
      const other = (selected.startsWith('Stick1') ? 'Stick2' : 'Stick1') + selected.slice(6)
      if (points[other]) points[other] = { ...points[other], name: p.name }
    }
    layout = { ...layout, points }
  }

  function move(target: string, x: number, y: number) {
    selected = target
    if (!Number.isFinite(x) || !Number.isFinite(y)) return
    update({
      x: Math.max(0, Math.min(482, Math.round(x))),
      y: Math.max(0, Math.min(226, Math.round(y))),
      name: layout.points[target]?.name ?? '',
    })
  }

  function remove() {
    const points = { ...layout.points }
    delete points[selected]
    layout = { ...layout, points }
    picker?.focus()
  }

  async function run(action: () => Promise<void>) {
    if (busy) return
    busy = true
    error = status = ''
    try {
      await action()
    } catch (e) {
      error = String(e)
    } finally {
      busy = false
    }
  }

  function file(input: HTMLInputElement, image: boolean) {
    const file = input.files?.[0]
    input.value = ''
    if (!file) return
    void run(async () => {
      if (image) {
        layout = { ...layout, pixels: await readImage(file) }
      } else {
        const result = await importLayout(file)
        layout = result.layout
        selected = Object.keys(layout.points)[0] ?? 'Button1'
        status = result.warnings ? tr`${result.warnings} fehlerhafte Einträge angepasst oder übersprungen.` : tr`Layout importiert. Zum Übernehmen speichern.`
      }
    })
  }

  function save() {
    if (canSave) void run(async () => {
      await saveLayout(source.device, reset ? null : layout)
      onsaved()
    })
  }

  function download() {
    void run(async () => {
      if (await exportLayout(layout)) status = tr`Layout exportiert.`
    })
  }
</script>

<svelte:window onkeydown={(e) => {
  if (e.key === 'Escape' && !busy) onclose()
}} />

<div class="backdrop" role="presentation">
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="layout-title" {@attach trap}>
    <h2 id="layout-title">{tr`Controller-Layout`} · {source.name}</h2>
    <input hidden type="file" accept="image/png,image/jpeg,image/bmp,image/webp" aria-label={tr`Controllerbild`} bind:this={imageFile} onchange={() => file(imageFile, true)} />
    <input hidden type="file" accept=".xpaddercontroller" aria-label={tr`Controllerdatei`} bind:this={controllerFile} onchange={() => file(controllerFile, false)} />
    {#if reset}
      <p>{tr`Speichern entfernt dieses Layout und stellt die Standardansicht wieder her.`}</p>
    {:else}
      <fieldset disabled={busy}>
        <div class="row">
          <button class="btn" onclick={() => imageFile.click()}>{tr`Bild wählen …`}</button>
          {#if layout.pixels}
            <button class="btn" onclick={() => (layout = { ...layout, pixels: null })}>{tr`Bild entfernen`}</button>
          {/if}
          {#if inTauri}
            <button class="btn" onclick={() => controllerFile.click()}>{tr`Xpadder importieren …`}</button>
            <button class="btn" onclick={download}>{tr`Xpadder exportieren …`}</button>
          {/if}
        </div>
        <div class="editor">
          <div class={['surface', { busy }]}>
            <LayoutSurface {layout} {live} {selected} onselect={(target) => (selected = target)} onmove={move} />
          </div>
          <div class="fields">
            <label>{tr`Bedienelement`}
              <select bind:this={picker} bind:value={selected} data-autofocus>
                {#each targets as target}
                  <option value={target}>{layout.points[target] ? '✓ ' : ''}{targetName(target, live.family ?? null)}</option>
                {/each}
              </select>
            </label>
            {#if point}
              <div class="row">
                <label>X<input type="number" min="0" max="482" value={point.x} onchange={(e) => move(selected, e.currentTarget.valueAsNumber, point.y)} /></label>
                <label>Y<input type="number" min="0" max="226" value={point.y} onchange={(e) => move(selected, point.x, e.currentTarget.valueAsNumber)} /></label>
              </div>
              <label>{tr`Beschriftung`}
                <input value={point.name} maxlength="48" placeholder={targetName(selected, live.family ?? null, true)} oninput={(e) => update({ ...point, name: e.currentTarget.value })} />
              </label>
              <button class="btn" onclick={remove}>{tr`Vom Bild entfernen`}</button>
            {:else}
              <button class="btn" onclick={() => move(selected, 241, 113)}>{tr`Auf dem Bild platzieren`}</button>
            {/if}
            <p>{tr`Tasten ziehen oder mit den Pfeiltasten verschieben. Umschalt bewegt um 10 Pixel.`}</p>
          </div>
        </div>
      </fieldset>
      <p>{tr`512 × 256 Pixel · Tasten 1–10 folgen XInput. Tasten 11–32 kannst du in der Gerätezuordnung verbinden.`}</p>
    {/if}
    {#if current !== source.device}
      <p role="alert">{tr`Aktiver Controller geändert. Zum Speichern das ursprüngliche Gerät wählen.`}</p>
    {:else if error}
      <p role="alert">{error}</p>
    {:else if status}
      <p role="status">{status}</p>
    {/if}
    <footer>
      <button class="btn" disabled={busy} onclick={() => (reset = !reset)}>{reset ? tr`Zurück zum Entwurf` : tr`Zurücksetzen`}</button>
      <button class="btn" disabled={busy} onclick={onclose}>{tr`Abbrechen`}</button>
      <button class="btn primary" disabled={!canSave} onclick={save}>{tr`Speichern`}</button>
    </footer>
  </div>
</div>

<style>
  .backdrop { position: fixed; inset: 0; z-index: 65; display: grid; place-items: center; background: rgb(8 9 12 / 55%); backdrop-filter: blur(2px); }
  .dialog {
    width: min(940px, 96vw); max-height: 95vh; overflow: auto; padding: var(--sp-4);
    border: 1px solid var(--border); border-radius: var(--r-lg); background: var(--surface-1);
    box-shadow: var(--shadow-1); font-size: var(--fs-13);
  }
  .dialog, fieldset, .fields, label { display: grid; gap: var(--sp-3); min-width: 0; }
  fieldset { border: 0; padding: 0; margin: 0; }
  h2, p { margin: 0; overflow-wrap: anywhere; }
  h2 { font-size: var(--fs-16); }
  p { color: var(--text-2); line-height: 1.45; }
  .row, footer { display: flex; flex-wrap: wrap; align-items: center; gap: var(--sp-2); }
  footer button:first-child { margin-right: auto; }
  .editor { display: grid; grid-template-columns: minmax(0, 1fr) 212px; gap: var(--sp-4); align-items: center; }
  .fields { align-content: start; }
  .surface {
    background-color: var(--surface-1); background-image: radial-gradient(var(--border-strong) 1px, transparent 1px);
    background-size: 3.125% 6.25%; border-radius: var(--r-md); border: 1px solid var(--border); overflow: hidden;
  }
  .busy { pointer-events: none; }
  .row label { flex: 1; }
  label { gap: 4px; }
  input, select { width: 100%; min-width: 0; height: 30px; border: 1px solid var(--border-strong); border-radius: var(--r-sm); padding: 0 7px; background: var(--surface-1); color: var(--text-1); font: inherit; }
  [role='alert'] { color: var(--danger); }
  @media (max-width: 700px) { .editor { grid-template-columns: minmax(0, 1fr); } }
</style>
