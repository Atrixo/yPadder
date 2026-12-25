<script lang="ts">
  import { lang, tr } from './i18n'
  import { untrack } from 'svelte'
  import { buttonName, controlName, extraIds, layerSummary } from './labels'
  import AimPanel from './AimPanel.svelte'
  import { family, live } from './live.svelte'
  import type { GyroConfig, ProfileView, TouchpadConfig } from './tauri'

  let {
    kind,
    layer,
    onselect,
    profile,
    ongyro,
    ontouchpad,
  }: {
    kind: 'gyro' | 'touchpad'
    layer: number
    onselect: (id: string) => void
    profile: ProfileView
    ongyro: (g: GyroConfig) => Promise<void>
    ontouchpad: (t: TouchpadConfig) => Promise<void>
  } = $props()

  const gestures = ['touch.tap.left', 'touch.tap.center', 'touch.tap.right', 'touch.swipe.left', 'touch.swipe.right', 'touch.swipe.up', 'touch.swipe.down']
  const gyro = $derived(profile.gyro)
  const touchpad = $derived(profile.touchpad)
  const fam = $derived(family())
  const IDS = ['button.right_shoulder', 'button.left_shoulder', 'button.right_stick', 'button.left_stick', 'button.touchpad', 'button.south', 'button.east', 'button.west', 'button.north']

  let g = $state<GyroConfig>(untrack(() => structuredClone($state.snapshot(gyro))))
  let t = $state<TouchpadConfig>(untrack(() => structuredClone($state.snapshot(touchpad))))

  $effect(() => {
    g = structuredClone($state.snapshot(gyro))
  })
  $effect(() => {
    t = structuredClone($state.snapshot(touchpad))
  })

  const [mode, button] = $derived.by(() => {
    const [m, b] = g.activation.split(':')
    return [m === 'hold' || m === 'unless' ? m : 'always', b ?? 'button.right_shoulder']
  })

  function setActivation(m: string, b: string) {
    g.activation = m === 'always' ? 'always' : `${m}:${b}`
    void ongyro($state.snapshot(g))
  }

  const buttons = $derived([...IDS, ...extraIds(profile)].filter((id) => id !== 'button.touchpad' || live.hasTouchpad || button === id).map((id) => [id, controlName(id, fam)] as const))
  const clash = $derived(mode === 'always' ? null : layerSummary(profile, button, 0))

  const commitG = () => ongyro($state.snapshot(g))
  const commitT = () => ontouchpad($state.snapshot(t))
  const num = (v: number, d = 1) => v.toLocaleString(lang, { minimumFractionDigits: d, maximumFractionDigits: d })
  const bar = (v: number) => Math.max(-1, Math.min(1, v / 180))
</script>

{#if kind === 'gyro'}
  <section class="panel">
    {#if !live.hasGyro}
      <p class="note">{tr`Der aktive Controller meldet keinen Gyro-Sensor. Gyro gibt es bei DualSense, DualShock 4, Switch Pro und Joy-Cons.`}</p>
    {/if}
    <label class="toggle">
      <input type="checkbox" bind:checked={g.enabled} onchange={commitG} />
      <span><b>{tr`Gyro steuert die Maus`}</b><small>{tr`Den Controller drehen und neigen bewegt den Mauszeiger – ideal zum feinen Zielen.`}</small></span>
    </label>
    <div class="liveg" aria-label={tr`Live-Gyro`}>
      {#each [[tr`Neigen`, live.gyro[0]], [tr`Drehen`, live.gyro[1]], [tr`Rollen`, live.gyro[2]]] as [name, v] (name)}
        <span class="ax">{name}</span>
        <span class="track"><span class="fill" style:left={`${50 + Math.min(0, bar(v as number)) * 50}%`} style:width={`${Math.abs(bar(v as number)) * 50}%`}></span></span>
        <span class="val">{num(v as number, 0)} °/s</span>
      {/each}
    </div>
    {#key profile.id}
      <AimPanel {profile} {ongyro} />
    {/key}
    <p class="note">{tr`Miss den Gyro-Ruhepunkt unter Einstellungen → Kalibrierung. Wähle „Außer solange gehalten“ für eine Pausentaste.`}</p>
    <div class={['opts', { off: !g.enabled }]}>
    {#if !g.aim?.calibrated}
    <label class="slider">
      <span>{tr`Empfindlichkeit`}</span>
      <output>{tr`${num(g.speed)} px pro Grad`}</output>
      <input type="range" min="1" max="40" step="0.5" bind:value={g.speed} onchange={commitG} />
      <small>{tr`Höher = schneller`}</small>
    </label>
    {/if}
    <label class="slider" title={tr`Drehungen unterhalb dieses Werts werden ignoriert – gegen Zittern und Drift`}>
      <span>{tr`Ruhezone`}</span>
      <output>{num(g.deadzone)} °/s</output>
      <input type="range" min="0" max="6" step="0.1" bind:value={g.deadzone} onchange={commitG} />
      <small>{tr`Kleine Bewegungen darunter werden ignoriert`}</small>
    </label>
    <div class="field">
      <span class="label">{tr`Aktiv`}</span>
      <div class="rowsel">
        <select value={mode} onchange={(e) => setActivation((e.currentTarget as HTMLSelectElement).value, button)} aria-label={tr`Wann der Gyro aktiv ist`}>
          <option value="always">{tr`Immer`}</option>
          <option value="hold">{tr`Nur solange gehalten`}</option>
          <option value="unless">{tr`Außer solange gehalten`}</option>
        </select>
        {#if mode !== 'always'}
          <select value={button} onchange={(e) => setActivation(mode, (e.currentTarget as HTMLSelectElement).value)} aria-label={tr`Taste für den Gyro`}>
            {#each buttons as [id, name] (id)}<option value={id}>{name}</option>{/each}
          </select>
        {/if}
      </div>
      {#if clash}
        <p class="warn">{tr`${buttonName(button, fam)} ist zusätzlich mit „${clash}“ belegt – beides wirkt gleichzeitig.`}</p>
      {/if}
    </div>
    <div class="field">
      <span class="label">{tr`Waagerecht durch`}</span>
      <div class="seg" role="radiogroup" aria-label={tr`Waagerechte Achse`}>
        <button role="radio" aria-checked={g.horizontal === 'yaw'} class={{ on: g.horizontal === 'yaw' }} onclick={() => ((g.horizontal = 'yaw'), commitG())}>{tr`Drehen`}</button>
        <button role="radio" aria-checked={g.horizontal === 'roll'} class={{ on: g.horizontal === 'roll' }} onclick={() => ((g.horizontal = 'roll'), commitG())}>{tr`Seitlich neigen`}</button>
      </div>
    </div>
    <div class="checks">
      <label><input type="checkbox" bind:checked={g.invert_x} onchange={commitG} /> {tr`Waagerecht umkehren`}</label>
      <label><input type="checkbox" bind:checked={g.invert_y} onchange={commitG} /> {tr`Senkrecht umkehren`}</label>
    </div>
    </div>
  </section>
{:else}
  <section class="panel">
    {#if !live.hasTouchpad}
      <p class="note">{tr`Der aktive Controller meldet kein Touchpad. Ein Touchpad haben DualSense und DualShock 4.`}</p>
    {/if}
    <label class="toggle">
      <input type="checkbox" checked={!!t.gestures} onchange={(e) => { t.gestures = e.currentTarget.checked; void commitT() }} />
      <span><b>{tr`Zonen und Wischgesten · experimentell`}</b><small>{tr`Tippen und Wischen ersetzen den Trackpad-Modus. Der mechanische Klick bleibt separat belegt.`}</small></span>
    </label>
    {#if !t.gestures}
    <label class="toggle">
      <input type="checkbox" bind:checked={t.enabled} onchange={commitT} />
      <span><b>{tr`Touchpad als Trackpad`}</b><small>{tr`Mit einem Finger den Zeiger bewegen wie am Laptop.`}</small></span>
    </label>
    {/if}
    <div class={['pad', { zones: t.gestures }]} aria-label={tr`Live-Touchpad`}>
      {#each live.touch as [down, x, y], i (i)}
        {#if down}<span class="finger" style:left={`calc(${x} * (100% - 22px))`} style:top={`calc(${y} * (100% - 22px))`}>{i + 1}</span>{/if}
      {/each}
    </div>
    {#if t.gestures}
      <p class="note">{tr`Tippe in eines der drei Felder oder wische mit einem Finger mindestens 22 % der Fläche in eine Richtung.`}</p>
      <div class="gestures">
        {#each gestures as id}
          {const assigned = $derived(layerSummary(profile, id, layer) ?? (profile.layers[layer]?.transparent ? layerSummary(profile, id, 0) : null))}
          <button class="btn" onclick={() => onselect(id)}>
            <span>{controlName(id, fam)}</span><strong>{assigned ?? '+'}</strong>
          </button>
        {/each}
      </div>
    {:else}
    <div class={['opts', { off: !t.enabled }]}>
    <label class="slider">
      <span>{tr`Empfindlichkeit`}</span>
      <output>{t.speed.toLocaleString(lang)} px</output>
      <input type="range" min="400" max="4000" step="100" bind:value={t.speed} onchange={commitT} />
      <small>{tr`Zeigerweg, wenn der Finger einmal über die ganze Fläche fährt`}</small>
    </label>
    <div class="checks">
      <label><input type="checkbox" bind:checked={t.tap_click} onchange={commitT} /> {tr`Antippen klickt`}</label>
      <label><input type="checkbox" bind:checked={t.scroll} onchange={commitT} /> {tr`Mit zwei Fingern scrollen`}</label>
    </div>
    </div>
    {/if}
    <p class="note">{tr`Den Klick auf das Touchpad selbst belegst du unten wie eine normale Taste.`}</p>
  </section>
{/if}

<style>
  .gestures {
    display: grid;
    gap: var(--sp-1);
  }
  .gestures .btn {
    justify-content: space-between;
    min-width: 0;
  }
  .gestures strong {
    color: var(--accent-text);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    max-width: 42%;
  }
  .pad.zones {
    background-image: linear-gradient(90deg, transparent 33%, var(--border-strong) 33% 33.5%, transparent 33.5% 66.5%, var(--border-strong) 66.5% 67%, transparent 67%);
  }
  .panel {
    display: grid;
    gap: var(--sp-3);
  }
  .note {
    margin: 0;
    padding: 8px 10px;
    border-radius: var(--r-md);
    background: var(--surface-2);
    font-size: var(--fs-12);
    color: var(--text-2);
    line-height: var(--lh-normal);
  }
  .toggle {
    display: flex;
    gap: var(--sp-3);
    align-items: flex-start;
    cursor: pointer;
  }
  .toggle input,
  .checks input {
    accent-color: var(--accent);
  }
  .toggle input {
    margin-top: 3px;
  }
  .toggle span {
    display: grid;
  }
  .toggle b {
    font-weight: var(--fw-medium);
    font-size: var(--fs-13);
  }
  .toggle small {
    color: var(--text-3);
    font-size: var(--fs-12);
  }
  .liveg {
    display: grid;
    grid-template-columns: 56px 1fr 58px;
    align-items: center;
    gap: 4px 8px;
    font-size: var(--fs-12);
    color: var(--text-2);
  }
  .track {
    position: relative;
    height: 8px;
    border-radius: var(--r-full);
    background: var(--surface-3);
    overflow: hidden;
  }
  .track::after {
    content: '';
    position: absolute;
    left: 50%;
    top: 0;
    bottom: 0;
    width: 1px;
    background: var(--border-strong);
  }
  .fill {
    position: absolute;
    top: 0;
    bottom: 0;
    background: var(--signal);
  }
  .val {
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .opts {
    display: grid;
    gap: var(--sp-3);
    transition: opacity var(--dur-fast) var(--ease-out);
  }
  .opts.off {
    opacity: 0.5;
  }
  .opts.off input {
    accent-color: var(--text-3);
  }
  .warn {
    margin: 0;
    font-size: var(--fs-12);
    color: var(--warning);
    line-height: var(--lh-normal);
  }
  .slider {
    display: grid;
    grid-template-columns: minmax(0, 1fr) auto;
    align-items: center;
    gap: 2px 8px;
    font-size: var(--fs-12);
    color: var(--text-2);
  }
  .slider input {
    grid-column: 1 / -1;
    accent-color: var(--accent);
    min-width: 0;
  }
  .slider small {
    grid-column: 1 / -1;
    color: var(--text-3);
  }
  .slider output {
    text-align: right;
    font-variant-numeric: tabular-nums;
    color: var(--text-1);
  }
  .field {
    display: grid;
    gap: 6px;
  }
  .label {
    font-size: var(--fs-12);
    color: var(--text-3);
  }
  .rowsel {
    display: flex;
    gap: 6px;
  }
  select {
    flex: 1;
    min-width: 0;
    height: 28px;
    border-radius: var(--r-sm);
    border: 1px solid var(--border-strong);
    background: var(--surface-1);
    color: var(--text-1);
    font: inherit;
    font-size: var(--fs-12);
    padding: 0 6px;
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
    height: 26px;
    border: 0;
    border-radius: calc(var(--r-md) - 3px);
    background: transparent;
    color: var(--text-2);
    font: inherit;
    font-size: var(--fs-12);
    cursor: pointer;
  }
  .seg button.on {
    background: var(--surface-1);
    color: var(--text-1);
    box-shadow: var(--shadow-1);
  }
  .checks {
    display: grid;
    gap: 6px;
    font-size: var(--fs-12);
    color: var(--text-2);
  }
  .checks label {
    display: flex;
    gap: 8px;
    align-items: center;
    cursor: pointer;
  }
  .pad {
    position: relative;
    aspect-ratio: 1920 / 940;
    border-radius: var(--r-md);
    border: 1px solid var(--border-strong);
    background: var(--surface-2);
  }
  .finger {
    position: absolute;
    width: 22px;
    height: 22px;
    display: grid;
    place-items: center;
    border-radius: 50%;
    background: var(--signal);
    color: #062a31;
    font-size: 11px;
    font-weight: var(--fw-semibold);
  }
</style>
