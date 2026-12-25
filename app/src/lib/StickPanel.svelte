<script lang="ts">
  import { lang, tr } from './i18n'
  import { untrack } from 'svelte'
  import CurveEditor from './CurveEditor.svelte'
  import { pointsFromPower } from './stick'
  import type { MouseConfig, StickConfig } from './tauri'

  let {
    config,
    magnitude,
    part,
    onchange,
  }: {
    config: StickConfig
    magnitude: number
    part: 'assign' | 'tune'
    onchange: (stick: StickConfig) => Promise<void>
  } = $props()

  const PRESETS: [string, number][] = [
    ['Linear', 1],
    [tr`Weich`, 2],
    [tr`Sehr weich`, 3],
  ]
  const PRECISION: [string, string][] = [
    ['button.left_shoulder', tr`Schulter LB`],
    ['button.right_shoulder', tr`Schulter RB`],
    ['button.left_stick', tr`Linker Stick (Klick)`],
    ['button.right_stick', tr`Rechter Stick (Klick)`],
    ['button.south', tr`Taste A`],
    ['button.east', tr`Taste B`],
    ['button.west', tr`Taste X`],
    ['button.north', tr`Taste Y`],
  ]
  const MOUSE: MouseConfig = { speed: 1200, accel_ms: 150, precision_button: null, precision_scale: 0.35, spring: false, spring_range: 0.5, spring_window: false }

  let draft = $state<StickConfig>(untrack(() => structuredClone($state.snapshot(config))))
  let busy = false

  $effect(() => {
    const next = structuredClone($state.snapshot(config))
    if (!busy) draft = next
  })

  async function commit() {
    busy = true
    try {
      await onchange($state.snapshot(draft))
    } finally {
      busy = false
    }
  }

  function setMode(mouse: boolean) {
    draft.mouse = mouse ? (draft.mouse ?? { ...MOUSE }) : null
    void commit()
  }

  function setSpring(spring: boolean) {
    if (!draft.mouse) return
    draft.mouse.spring = spring
    draft.mouse.spring_range ??= 0.5
    void commit()
  }

  function setArea(window: boolean) {
    if (!draft.mouse) return
    draft.mouse.spring_window = window
    void commit()
  }

  function setPower(e: number) {
    draft.curve = e
    draft.curve_points = null
    void commit()
  }

  function custom() {
    if (draft.curve_points) return
    draft.curve_points = pointsFromPower(draft.curve)
    void commit()
  }

  function num(v: number) {
    return v.toLocaleString(lang, { minimumFractionDigits: 1, maximumFractionDigits: 1 })
  }

  function pct(v: number) {
    return `${Math.round(v * 100)} %`
  }

  const preset = $derived(draft.curve_points ? null : PRESETS.find(([, e]) => Math.abs(e - draft.curve) < 1e-3)?.[0])
</script>

<section class="panel">
  {#if part === 'assign'}
    <div class="seg" role="radiogroup" aria-label={tr`Stick-Modus`}>
      <button role="radio" aria-checked={!draft.mouse} class={{ on: !draft.mouse }} onclick={() => setMode(false)}>{tr`Richtungen`}</button>
      <button role="radio" aria-checked={!!draft.mouse} class={{ on: !!draft.mouse }} onclick={() => setMode(true)}>{tr`Maus`}</button>
    </div>
    {#if draft.mouse}
      <div class="group">
        <span class="t">{tr`Maus`}</span>
        <div class="seg small" role="radiogroup" aria-label={tr`Art der Mausbewegung`}>
          <button role="radio" aria-checked={!draft.mouse.spring} class={{ on: !draft.mouse.spring }} title={tr`Der Stick schiebt den Zeiger, wie eine Maus`} onclick={() => setSpring(false)}>{tr`Bewegen`}</button>
          <button role="radio" aria-checked={!!draft.mouse.spring} class={{ on: !!draft.mouse.spring }} title={tr`Der Zeiger folgt der Stick-Stellung und springt beim Loslassen in die Mitte`} onclick={() => setSpring(true)}>{tr`Spring`}</button>
        </div>
        {#if draft.mouse.spring}
        <label class="slider" title={tr`Wie weit der Zeiger bei vollem Ausschlag von der Mitte entfernt ist`}>
          <span>{tr`Reichweite`}</span>
          <input type="range" min="0.05" max="1" step="0.05" bind:value={draft.mouse.spring_range} onchange={commit} />
          <output>{pct(draft.mouse.spring_range ?? 0.5)}</output>
        </label>
        <div class="row">
          <span>{tr`Mitte von`}</span>
          <div class="seg small" role="radiogroup" aria-label={tr`Bezugsfläche`}>
            <button role="radio" aria-checked={!draft.mouse.spring_window} class={{ on: !draft.mouse.spring_window }} onclick={() => setArea(false)}>{tr`Bildschirm`}</button>
            <button role="radio" aria-checked={!!draft.mouse.spring_window} class={{ on: !!draft.mouse.spring_window }} onclick={() => setArea(true)}>{tr`Fenster`}</button>
          </div>
        </div>
        <p class="note">{tr`Der Zeiger steht in der Mitte des Bildschirms bzw. des aktiven Fensters und folgt dem Stick. Lässt du los, springt er zurück. Die Reichweite bezieht sich auf die kürzere Seite.`}</p>
        {:else}
        <label class="slider">
          <span>{tr`Tempo`}</span>
          <input type="range" min="200" max="5000" step="50" bind:value={draft.mouse.speed} onchange={commit} />
          <output>{draft.mouse.speed} px/s</output>
        </label>
        <label class="slider" title={tr`Zeit, bis die volle Geschwindigkeit erreicht ist`}>
          <span>{tr`Anlauf`}</span>
          <input type="range" min="0" max="1000" step="10" bind:value={draft.mouse.accel_ms} onchange={commit} />
          <output>{draft.mouse.accel_ms} ms</output>
        </label>
        <label class="row">
          <span>{tr`Präzisionstaste`}</span>
          <select bind:value={draft.mouse.precision_button} onchange={commit}>
            <option value={null}>{tr`Keine`}</option>
            {#each PRECISION as [id, name] (id)}<option value={id}>{name}</option>{/each}
          </select>
        </label>
        {#if draft.mouse.precision_button}
          <label class="slider">
            <span>{tr`Präzision`}</span>
            <input type="range" min="0.1" max="0.9" step="0.05" bind:value={draft.mouse.precision_scale} onchange={commit} />
            <output>{pct(draft.mouse.precision_scale)}</output>
          </label>
        {/if}
        {/if}
      </div>
    {:else}
      <p class="note">{tr`Jede Richtung wird unten wie eine Taste belegt. Die Empfindlichkeit stellst du unter „Feinabstimmung“ ein.`}</p>
    {/if}
  {:else}
    <div class="curvebox">
      <div class="ch">
        <span class="t">{tr`Antwortkurve`}</span>
        <span class="muted">{draft.curve_points ? tr`Punkte ziehen oder mit Pfeiltasten verschieben` : `Exponent ${num(draft.curve)}`}</span>
      </div>
      <CurveEditor
        config={draft}
        {magnitude}
        onedit={(pts) => (draft.curve_points = pts)}
        oncommit={commit}
      />
      <div class="chips">
        {#each PRESETS as [name, e] (name)}
          <button class={['chip', { on: preset === name }]} aria-pressed={preset === name} onclick={() => setPower(e)}>{name}</button>
        {/each}
        <button class={['chip', { on: !!draft.curve_points }]} aria-pressed={!!draft.curve_points} onclick={custom}>{tr`Eigene`}</button>
      </div>
      {#if !draft.curve_points}
        <label class="slider">
          <span>{tr`Exponent`}</span>
          <input type="range" min="0.5" max="4" step="0.1" bind:value={draft.curve} onchange={commit} />
          <output>{num(draft.curve)}</output>
        </label>
      {/if}
    </div>
    <div class="group">
      <span class="t">{tr`Deadzone`}</span>
      <label class="slider">
        <span>{tr`Innen`}</span>
        <input type="range" min="0" max="0.6" step="0.01" bind:value={draft.inner_deadzone} onchange={commit} />
        <output>{pct(draft.inner_deadzone)}</output>
      </label>
      <label class="slider">
        <span>{tr`Außen`}</span>
        <input type="range" min="0.6" max="1" step="0.01" bind:value={draft.outer_deadzone} onchange={commit} />
        <output>{pct(draft.outer_deadzone)}</output>
      </label>
      <label class="slider" title={tr`Kleinster Ausgabewert direkt hinter der Deadzone, gleicht die Deadzone im Spiel aus`}>
        <span>{tr`Anti-Deadzone`}</span>
        <input type="range" min="0" max="0.4" step="0.01" bind:value={draft.anti_deadzone} onchange={commit} />
        <output>{pct(draft.anti_deadzone)}</output>
      </label>
      <span class="sub">{tr`Form`}</span>
      <div class="seg small" role="radiogroup" aria-label={tr`Form der Deadzone`}>
        <button role="radio" aria-checked={draft.shape === 'radial'} class={{ on: draft.shape === 'radial' }} onclick={() => { draft.shape = 'radial'; void commit() }}>{tr`Kreis`}</button>
        <button role="radio" aria-checked={draft.shape === 'axial'} class={{ on: draft.shape === 'axial' }} onclick={() => { draft.shape = 'axial'; void commit() }}>{tr`Achsen`}</button>
      </div>
    </div>
    {#if !draft.mouse}
      <div class="group">
        <span class="t">{tr`Richtungen`}</span>
        <label class="slider" title={tr`Wie weit sich benachbarte Richtungen überlappen; 0° ergibt ein reines Steuerkreuz`}>
          <span>{tr`Diagonalen`}</span>
          <input type="range" min="0" max="90" step="5" bind:value={draft.diagonal_overlap} onchange={commit} />
          <output>{draft.diagonal_overlap}°</output>
        </label>
        <p class="note">{tr`0° = nur vier Richtungen wie ein Steuerkreuz, 90° = Nachbarrichtungen überlappen stark.`}</p>
      </div>
    {/if}
  {/if}
</section>

<style>
  .panel {
    display: grid;
    gap: var(--sp-3);
  }
  .seg {
    display: grid;
    grid-auto-flow: column;
    grid-auto-columns: 1fr;
    padding: 3px;
    gap: 3px;
    border-radius: var(--r-md);
    background: var(--surface-3);
  }
  .seg button {
    height: 28px;
    border: 0;
    border-radius: calc(var(--r-md) - 3px);
    background: transparent;
    color: var(--text-2);
    font: inherit;
    font-size: var(--fs-13);
    font-weight: var(--fw-medium);
    cursor: pointer;
    transition: background var(--dur-fast) var(--ease-out);
  }
  .seg button.on {
    background: var(--surface-1);
    color: var(--text-1);
    box-shadow: var(--shadow-1);
  }
  .seg.small button {
    height: 24px;
    font-size: var(--fs-12);
  }
  .sub {
    font-size: var(--fs-11);
    color: var(--text-3);
  }
  .note {
    margin: 0;
    font-size: var(--fs-12);
    color: var(--text-3);
    line-height: var(--lh-normal);
  }
  .curvebox,
  .group {
    display: grid;
    gap: 8px;
    border: 1px solid var(--border);
    border-radius: var(--r-md);
    padding: 10px 12px;
  }
  .ch {
    display: flex;
    justify-content: space-between;
    align-items: baseline;
  }
  .t {
    font-size: var(--fs-12);
    color: var(--text-2);
    font-weight: var(--fw-medium);
  }
  .muted {
    font-size: var(--fs-11);
    color: var(--text-3);
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .chip {
    height: 24px;
    padding: 0 10px;
    border-radius: var(--r-full);
    border: 1px solid var(--border-strong);
    background: transparent;
    color: var(--text-2);
    font: inherit;
    font-size: var(--fs-12);
    cursor: pointer;
  }
  .chip.on {
    border-color: var(--accent);
    background: var(--accent-soft);
    color: var(--accent-text);
  }
  .slider {
    display: grid;
    grid-template-columns: 96px minmax(0, 1fr) 56px;
    align-items: center;
    gap: 8px;
    font-size: var(--fs-12);
    color: var(--text-2);
  }
  .slider input {
    accent-color: var(--accent);
    min-width: 0;
  }
  .slider output {
    text-align: right;
    font-variant-numeric: tabular-nums;
    color: var(--text-1);
  }
  .row {
    display: grid;
    grid-template-columns: 96px minmax(0, 1fr);
    align-items: center;
    gap: 8px;
    font-size: var(--fs-12);
    color: var(--text-2);
  }
  select {
    height: 26px;
    border-radius: var(--r-sm);
    border: 1px solid var(--border-strong);
    background: var(--surface-1);
    color: var(--text-1);
    font: inherit;
    font-size: var(--fs-12);
    padding: 0 6px;
    min-width: 0;
  }
</style>
