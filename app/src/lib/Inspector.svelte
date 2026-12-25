<script lang="ts">
  import { tr } from './i18n'
  import AddMenu from './AddMenu.svelte'
  import TriggerConfig from './TriggerConfig.svelte'
  import RumbleControls from './RumbleControls.svelte'
  import { rumbleLabel } from './labels'
  import { createKeyCapture } from './keyCapture.svelte'
  import { createTriggers, input, key, triggerHint, triggerName } from './triggers.svelte'
  import { layerLabel, menuGroups } from './outputMenu'
  import { extraIds, pressIds, backendLabel, badgeName, behaviour, buttonName, controlName, gyroRole, hasOwn, layerSummary, summary } from './labels'
  import { family, live } from './live.svelte'
  import { fail } from './toasts.svelte'
  import SnippetEditor from './SnippetEditor.svelte'
  import MacroEditor from './MacroEditor.svelte'
  import SensorPanel from './SensorPanel.svelte'
  import StickPanel from './StickPanel.svelte'
  import type { BindingInput, BindingView, GyroConfig, MacroInput, ProfileView, StickConfig, StickSide, TouchpadConfig } from './tauri'

  let {
    selected,
    profile,
    layer,
    onchange,
    onstick,
    onsavemacro,
    ondeletemacro,
    canPaste,
    oncopy,
    onpaste,
    onclear,
    onreplace,
    ongyro,
    ontouchpad,
    onselect,
  }: {
    selected: string
    profile: ProfileView | null
    layer: number
    onchange: (binding: BindingInput, source: ProfileView) => Promise<void>
    onstick: (side: StickSide, stick: StickConfig) => Promise<void>
    onsavemacro: (index: number | null, input: MacroInput) => Promise<ProfileView>
    ondeletemacro: (index: number) => Promise<boolean>
    canPaste: boolean
    oncopy: () => void
    onpaste: () => void
    onclear: () => void
    onreplace: (controls: string[], bindings: BindingInput[], source: ProfileView) => Promise<void>
    ongyro: (g: GyroConfig) => Promise<void>
    ontouchpad: (t: TouchpadConfig) => Promise<void>
    onselect: (id: string) => void
  } = $props()

  const { cardsOf, setHold, setOptions, addCard, dropTrigger, freeTriggers } = createTriggers(
    () => profile, () => layer, update, (...args) => onreplace(...args),
  )
  const recording = createKeyCapture(() => [profile?.revision, selected, layer], add)

  const fam = $derived(family())
  const role = $derived(profile ? gyroRole(profile, selected) : null)
  const badge = $derived(badgeName(selected, fam))

  const sensor = $derived(selected === 'gyro' || selected === 'touchpad' ? (selected as 'gyro' | 'touchpad') : null)

  const inherited = $derived.by(() => {
    if (!profile || layer === 0 || hasOwn(profile, selected, layer)) return null
    const s = summary(profile, selected, layer)
    return s?.inherited ? s.text : null
  })
  const blocked = $derived(!!profile && layer > 0 && !profile.layers[layer]?.transparent && !hasOwn(profile, selected, layer) && !!summary(profile, selected, 0))

  async function override() {
    if (!profile) return
    const controls = rows.map((r) => r.control)
    const items = profile.bindings
      .filter((b) => b.layer === 0 && controls.includes(b.control))
      .map((b) => input(b, { layer }))
    await onreplace(controls, items, profile)
  }

  let stickTab = $state<'assign' | 'tune'>('assign')

  let editing = $state<{ index: number | null; target: BindingView | null } | null>(null)

  function macroIndex(id: string): number | null {
    const [kind, n] = id.split(':')
    return kind === 'macro' ? Number(n) : null
  }

  async function saveMacro(data: MacroInput) {
    if (!editing) return
    const { index, target } = editing
    const p = await onsavemacro(index, data)
    if (index === null && target) {
      const id = `macro:${p.macros.length - 1}`
      await onchange(input(target, { outputs: [...target.outputs.map((o) => o.id), id] }), p)
    }
  }

  const DIRS: [string, string][] = [
    ['up', tr`Hoch`],
    ['right', tr`Rechts`],
    ['down', tr`Runter`],
    ['left', tr`Links`],
  ]
  const PRESETS: [string, string[]][] = [
    ['WASD', ['key:KeyW', 'key:KeyD', 'key:KeyS', 'key:KeyA']],
    [tr`Pfeiltasten`, ['key:ArrowUp', 'key:ArrowRight', 'key:ArrowDown', 'key:ArrowLeft']],
  ]
  const isStick = $derived(selected.startsWith('stick.'))
  const side = $derived<StickSide>(selected === 'stick.right' ? 'right' : 'left')
  const stick = $derived(isStick && profile ? profile.sticks[side === 'left' ? 0 : 1] : null)
  const magnitude = $derived.by(() => {
    const [x, y] = side === 'left' ? live.leftStick : live.rightStick
    return Math.hypot(x, y)
  })

  async function changeStick(next: StickConfig) {
    try {
      await onstick(side, next)
    } catch (e) {
      fail(e)
    }
  }
  const rows = $derived(
    isStick
      ? DIRS.map(([d, label]) => ({ control: `${selected}.${d}`, label, dir: d }))
      : selected === 'gyro'
        ? []
        : selected === 'touchpad'
          ? [{ control: 'button.touchpad', label: tr`Klick (Touchpad drücken)`, dir: 'up' }]
          : [{ control: selected, label: tr`Belegung`, dir: 'up' }],
  )

  const layers = $derived(profile?.layers ?? [])
  const layerName = $derived(layers[layer]?.name ?? tr`Basis`)

  function chordOptions(control: string): [string, string][] {
    const used = new Set(cardsOf(control).map((b) => b.chord).filter(Boolean))
    return pressIds(profile).filter((id) => id.startsWith('button.') && id !== control && !used.has(id) && (id !== 'button.touchpad' || live.hasTouchpad)).map((id) => [`chord:${id}`, controlName(id, fam)])
  }

  function partnerNote(b: BindingView): string | null {
    if (!profile || !b.chord) return null
    const own = layerSummary(profile, b.chord, layer)
    return own ? tr`${buttonName(b.chord, fam)} löst dabei weiterhin die eigene Belegung aus (${own}).` : null
  }

  async function update(binding: BindingInput) {
    try {
      if (profile) await onchange(binding, profile)
    } catch (e) {
      fail(e)
    }
  }

  function pickMenu(b: BindingView, id: string) {
    if (id === 'new') editing = { index: null, target: b }
    else add(b, id)
  }

  function add(b: BindingView, id: string) {
    const ids = b.outputs.map((o) => o.id)
    if (rumbleLabel(id) && ids.some((x) => rumbleLabel(x))) return
    if (!ids.includes(id)) void update(input(b, { outputs: [...ids, id] }))
  }

  function remove(b: BindingView, id: string) {
    void update(input(b, { outputs: b.outputs.map((o) => o.id).filter((x) => x !== id) }))
  }

  let turboDraft = $state<Record<string, number>>({})
  let dutyDraft = $state<Record<string, number>>({})

  async function preset(ids: string[]) {
    if (!profile) return
    const bindings = rows.flatMap(({ control }, i) =>
      cardsOf(control)
        .filter((b) => b.outputs.length || (b.trigger === 'press' && !b.chord))
        .map((b) => input(b, b.trigger === 'press' && !b.chord ? { outputs: [ids[i]] } : {})),
    )
    await onreplace(rows.map((r) => r.control), bindings, profile)
  }

  function checked(e: Event) {
    return (e.currentTarget as HTMLInputElement).checked
  }

  function numeric(e: Event) {
    return Math.round(Number((e.currentTarget as HTMLInputElement).value))
  }
</script>

<aside class="insp">
  <div class="top">
    <div class="head">
      <div class={['badge', { long: badge.length > 2 }]}>{badge}</div>
      <div class="hmain">
        <div class="title">{controlName(selected, fam)}</div>
        {#if sensor}
          <div class="sub">{tr`Gilt für alle Ebenen`}</div>
        {:else}
          <div class="sub"><span class="ldot" style:background={`var(--layer-${(layer % 6) + 1})`}></span>{layerName}</div>
        {/if}
      </div>
    </div>
    {#if profile && extraIds(profile).length}
      <select class="extra" aria-label={tr`Zusätzliche Tasten`} value={extraIds(profile).includes(selected) ? selected : ''} onchange={(e) => onselect(e.currentTarget.value)}>
        <option value="" disabled>{tr`Zusätzliche Tasten`}</option>
        {#each extraIds(profile) as id}
          <option value={id}>{controlName(id, fam)}</option>
        {/each}
      </select>
    {/if}
    {#if profile && !sensor}
      {@render tools()}
    {/if}
  </div>

  {#snippet tools()}
    <div class="tools">
      <button class="tool" title={tr`Belegung kopieren (Strg+C)`} onclick={oncopy}>{tr`Kopieren`}</button>
      <button class="tool" title={tr`Belegung einfügen (Strg+V)`} disabled={!canPaste} onclick={onpaste}>{tr`Einfügen`}</button>
      <button class="tool danger" title={tr`Belegung leeren (Entf)`} onclick={onclear}>{tr`Leeren`}</button>
    </div>
  {/snippet}

  {#if profile && sensor}
    <SensorPanel kind={sensor} {profile} {layer} {ongyro} {ontouchpad} {onselect} />
  {/if}

  {#if profile && selected.startsWith('touch.')}
    <button class="btn" onclick={() => onselect('touchpad')}>{tr`Zurück zum Touchpad`}</button>
    <p class="muted">{tr`Die Geste löst beim Abheben einen kurzen Tastendruck aus.`}</p>
  {/if}

  {#if profile && role}
    <p class="gyronote">
      {role === 'hold' ? tr`Steuert auch den Gyro: Solange gehalten, bewegt der Gyro die Maus.` : tr`Steuert auch den Gyro: Solange gehalten, pausiert der Gyro.`}
      <button class="linkbtn" onclick={() => onselect('gyro')}>{tr`Gyro öffnen`}</button>
    </p>
  {/if}

  {#if !profile}
    <p class="muted">{tr`Öffne oder erstelle links ein Profil, um Tasten zu belegen.`}</p>
  {:else}
    {#if stick}
      <div class="tabs" role="tablist" aria-label={tr`Stick`}>
        <button role="tab" aria-selected={stickTab === 'assign'} class={{ on: stickTab === 'assign' }} onclick={() => (stickTab = 'assign')}>{tr`Belegung`}</button>
        <button role="tab" aria-selected={stickTab === 'tune'} class={{ on: stickTab === 'tune' }} onclick={() => (stickTab = 'tune')}>{tr`Feinabstimmung`}</button>
      </div>
      {#if side === 'right' && stickTab === 'assign'}
        <button class="btn" onclick={() => onselect('gyro')}>{tr`Flick Stick und Drehkalibrierung`}</button>
        {#if profile.gyro.aim?.flick && live.hasGyro}
          <p class="muted">{tr`Flick Stick aktiv. Für die normale Belegung ${buttonName(profile.gyro.aim.menu, fam)} halten.`}</p>
        {/if}
      {/if}
      {#key side}
        <StickPanel config={stick} {magnitude} part={stickTab} onchange={changeStick} />
      {/key}
      {#if !stick.mouse && stickTab === 'assign'}
        <div class="presets">
          <span class="t">{tr`Belegen mit`}</span>
          {#each PRESETS as [name, ids] (name)}
            <button class="btn small" onclick={() => preset(ids)}>{name}</button>
          {/each}
        </div>
      {/if}
    {/if}
    {#if inherited && !(stick && (stick.mouse || stickTab === 'tune'))}
      <div class="inherit">
        <span>{tr`Übernimmt von der Basis:`} <b>{inherited}</b></span>
        <button class="btn small" onclick={override}>{tr`Für diese Ebene überschreiben`}</button>
      </div>
    {:else if blocked}
      <p class="muted">{tr`Diese Ebene übernimmt keine Basis-Tasten – hier ist die Taste ohne Funktion, bis du sie belegst.`}</p>
    {/if}
    {#if stick && (stick.mouse || stickTab === 'tune')}
      {#if stick.mouse && stickTab === 'assign'}<p class="muted">{tr`Der Stick steuert die Maus. Richtungsbelegungen bleiben gespeichert, sind aber pausiert.`}</p>{/if}
    {:else}
    {#each rows as r (r.control)}
      {const free = $derived(freeTriggers(r.control))}
      <section class="group">
        <div class={['gh', { wrap: sensor === 'touchpad' }]}>
          <span class="t">{r.label}</span>
          {#if sensor === 'touchpad'}{@render tools()}{/if}
          <AddMenu
            label={tr`+ Auslöser`}
            ariaLabel={tr`Auslöser oder Kombination hinzufügen`}
            groups={[
              { title: tr`Auslöser`, items: free },
              { title: tr`Kombination: zuerst halten`, items: chordOptions(r.control) },
            ]}
            onpick={(id) => addCard(r.control, id)}
          />
        </div>
        {#if profile}
          {const flow = $derived(behaviour(profile, r.control, layer))}
          {#if flow.length > 1}
            <details class="flow">
              <summary>{tr`So verhält sich die Taste`}</summary>
              <ul>
                {#each flow as line (line)}<li>{line}</li>{/each}
              </ul>
            </details>
          {/if}
        {/if}
        {#each cardsOf(r.control) as b (key(b))}
          <div class={['row', { capturing: recording.active === key(b) }]}>
            <div class="rh">
              {#if b.chord}
                <span class="pill combo" title={tr`${controlName(b.chord, fam)} halten, dann drücken`}>{buttonName(b.chord, fam)} + {isStick ? r.label : buttonName(r.control, fam)}</span>
              {:else}
                <span class="pill" title={triggerHint(b.trigger)}>{triggerName(b.trigger)}</span>
              {/if}
              {#if b.chord}
                <span class="why">{tr`zuerst ${buttonName(b.chord, fam)} halten`}</span>
              {:else if b.trigger === 'hold'}
                <label class="ms">
                  {tr`ab`}
                  <input
                    type="number"
                    min="100"
                    max="5000"
                    step="50"
                    value={b.holdMs ?? 400}
                    aria-label={tr`Haltezeit in Millisekunden`}
                    onchange={(e) => setHold(b, numeric(e))}
                  />ms
                </label>
              {:else if b.trigger !== 'press' && b.trigger !== 'release'}
                <span class="why">{triggerHint(b.trigger)}</span>
              {/if}
              {#if b.trigger !== 'press' || b.chord}
                <button class="drop" onclick={() => dropTrigger(b)}>{tr`Entfernen`}</button>
              {/if}
            </div>
            <TriggerConfig binding={b} onchange={(options) => setOptions(b, options)} />
            <div class="keys">
              {#each b.outputs as o (o.id)}
                {const text = $derived(rumbleLabel(o.id) ?? layerLabel(profile, o.id) ?? backendLabel(o.label))}
                {const mi = $derived(macroIndex(o.id))}
                <span class={['kbd chip', { layerchip: o.id.startsWith('layer:'), macrochip: mi !== null }]}>
                  {#if mi !== null}
                    <button class="open" title={tr`Makro bearbeiten`} onclick={() => (editing = { index: mi, target: null })}>▶ {text}</button>
                  {:else}
                    {text}
                  {/if}
                  <button class="x" aria-label={`${text} entfernen`} onclick={() => remove(b, o.id)}>×</button>
                </span>
              {:else}
                <button class="empty" onclick={() => recording.capture(b)}>{tr`Klicken, dann Taste drücken`}</button>
              {/each}
            </div>
            {#each b.outputs.filter((o) => rumbleLabel(o.id)) as vibration}
              <RumbleControls id={vibration.id} supported={live.devices.find((d) => d.active)?.rumble}
                onchange={(id) => update(input(b, { outputs: [...new Set(b.outputs.map((o) => o.id === vibration.id ? id : o.id))] }))} />
            {/each}
            {#if partnerNote(b)}<p class="pnote">{partnerNote(b)}</p>{/if}
            {#if recording.active === key(b)}
              <div class="hint">
                {tr`Drücke eine Taste – auch Esc wird übernommen.`}
                <button class="link" onclick={() => recording.stop()}>{tr`Abbrechen`}</button>
              </div>
            {:else}
              {#if !b.snippet}
              <div class="actions">
                <button class="btn small primary" title={b.outputs.length ? tr`Eine weitere Taste, die gleichzeitig gedrückt wird` : tr`Danach die gewünschte Taste auf der Tastatur drücken`} onclick={() => recording.capture(b)}>{tr`+ Taste`}</button>
                <AddMenu label={tr`Maus, Makro …`} groups={menuGroups(profile, layer, r.dir, isStick)} onpick={(id) => pickMenu(b, id)} />
              </div>
              {/if}
              {#if b.trigger === 'press' && b.control.startsWith('button.') && (!b.outputs.length || b.snippet)}
                <SnippetEditor binding={b} {profile} {onchange} />
              {/if}
            {/if}
            {#if b.outputs.length}
              <details class="description">
                <summary tabindex="0">{b.actionName || tr`Aktionsname und Notiz`}{b.note ? ' · ✎' : ''}</summary>
                <label>{tr`Aktionsname`}<input maxlength="90" value={b.actionName ?? ''} onchange={(e) => update(input(b, { actionName: e.currentTarget.value.trim() }))} /></label>
                <label>{tr`Notiz (privat)`}<input maxlength="200" value={b.note ?? ''} onchange={(e) => update(input(b, { note: e.currentTarget.value.trim() }))} /></label>
              </details>
              {#if !b.snippet}
              <div class="opts">
                <label class="opt" title={tr`Einmal drücken schaltet ein, nochmal drücken schaltet aus`}>
                  <input type="checkbox" checked={b.toggle} onchange={(e) => update(input(b, { toggle: checked(e) }))} />
                  {tr`Einrasten`}
                </label>
                <label class="opt" title={tr`Wiederholt die Ausgabe automatisch, solange aktiv`}>
                  <input
                    type="checkbox"
                    checked={b.turboHz !== null}
                    onchange={(e) => update(input(b, checked(e) ? { turboHz: 10, turboDuty: 50 } : { turboHz: null, turboDuty: null }))}
                  />
                  {tr`Turbo`}
                </label>
                {#if b.outputs.length > 1 || b.options?.cycle}
                  <label class="opt" title={tr`Bei jedem Auslösen die nächste Ausgabe wählen`}>
                    <input type="checkbox" checked={!!b.options?.cycle} onchange={(e) => setOptions(b, { cycle: checked(e) })} />
                    {tr`Reihum`}
                  </label>
                {/if}
                {#if b.turboHz !== null || b.outputs.some((o) => o.id.startsWith('wheel:'))}
                  {const defaultDelay = $derived(b.turboHz ? Math.ceil(1000 / b.turboHz) : 400)}
                  <label class="ms">
                    {tr`Erste Wiederholung`}
                    <input type="number" min={b.turboHz ? defaultDelay : 1} max="10000" placeholder={String(defaultDelay)}
                      value={b.options?.delay ?? ''} aria-label={tr`Wiederholungsverzögerung in Millisekunden`}
                      onchange={(e) => {
                        const field = e.currentTarget
                        if (!field.validity.valid) field.value = String(b.options?.delay ?? '')
                        else setOptions(b, { delay: field.value === '' ? undefined : numeric(e) })
                      }} /> ms
                  </label>
                {/if}
                {#if b.turboHz !== null}
                  <label class="rate" title={tr`Wie oft pro Sekunde ausgelöst wird`}>
                    <span class="rl">{tr`Tempo`}</span>
                    <input
                      type="range"
                      min="1"
                      max="30"
                      value={b.turboHz}
                      aria-label={tr`Turbo-Frequenz`}
                      oninput={(e) => (turboDraft[key(b)] = numeric(e))}
                      onchange={async (e) => {
                        await update(input(b, { turboHz: numeric(e) }))
                        delete turboDraft[key(b)]
                      }}
                    />
                    <span class="rv">{tr`${turboDraft[key(b)] ?? b.turboHz} Hz`}</span>
                  </label>
                  <label class="rate" title={tr`Wie lange die Taste in jedem Takt gedrückt bleibt`}>
                    <span class="rl">{tr`Ein-Anteil`}</span>
                    <input
                      type="range"
                      min="10"
                      max="90"
                      step="5"
                      value={b.turboDuty ?? 50}
                      aria-label={tr`Ein-Anteil des Turbos`}
                      oninput={(e) => (dutyDraft[key(b)] = numeric(e))}
                      onchange={async (e) => {
                        await update(input(b, { turboDuty: numeric(e) }))
                        delete dutyDraft[key(b)]
                      }}
                    />
                    <span class="rv">{dutyDraft[key(b)] ?? b.turboDuty ?? 50} %</span>
                  </label>
                {/if}
              </div>
              {/if}
            {/if}
          </div>
        {/each}
      </section>
    {/each}
    {/if}

    {#if editing}
      <MacroEditor
        initial={editing.index === null ? null : (profile.macros[editing.index] ?? null)}
        target={editing.target ? controlName(editing.target.control.replace(/\.(up|down|left|right)$/, ''), fam) : null}
        onsave={saveMacro}
        ondelete={editing.index === null ? null : () => ondeletemacro(editing!.index!)}
        onclose={() => (editing = null)}
      />
    {/if}
    {#if profile.notes.length}
      <details class="notes">
        <summary>{tr`${profile.notes.length} Hinweise beim Import`}</summary>
        {#each profile.notes as n (n)}<div>{n}</div>{/each}
      </details>
    {/if}
  {/if}
</aside>

<style>
  .extra { width: 100%; padding: 5px; background: var(--surface-1); border: 1px solid var(--border); border-radius: var(--r-sm); color: inherit; font: inherit; }
  .description { font-size: var(--fs-12); color: var(--text-2); overflow-wrap: anywhere; }
  .description summary { cursor: pointer; }
  .description label { display: grid; gap: 4px; margin-top: 6px; }
  .description input { min-width: 0; padding: 5px 8px; font-size: inherit; }

  .insp {
    border-left: 1px solid var(--border);
    padding: var(--sp-4);
    background: var(--surface-1);
    display: flex;
    flex-direction: column;
    gap: var(--sp-3);
    overflow: hidden auto;
  }
  .top {
    position: sticky;
    top: calc(-1 * var(--sp-4));
    z-index: 2;
    display: grid;
    gap: var(--sp-3);
    margin: calc(-1 * var(--sp-4)) calc(-1 * var(--sp-4)) 0;
    padding: var(--sp-4) var(--sp-4) var(--sp-3);
    background: var(--surface-1);
    border-bottom: 1px solid var(--border);
  }
  .head {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .badge {
    width: 32px;
    height: 32px;
    border-radius: var(--r-md);
    background: var(--accent-soft);
    color: var(--accent-text);
    display: grid;
    place-items: center;
    font-weight: var(--fw-semibold);
    font-size: var(--fs-13);
  }
  .badge.long {
    width: auto;
    min-width: 32px;
    padding: 0 6px;
    font-size: var(--fs-11);
  }
  .title {
    font-weight: var(--fw-semibold);
  }
  .gyronote {
    margin: 0;
    padding: 8px 10px;
    border-radius: var(--r-md);
    background: var(--accent-soft);
    font-size: var(--fs-12);
    color: var(--text-2);
    line-height: var(--lh-normal);
  }
  .linkbtn {
    border: 0;
    padding: 0;
    background: transparent;
    color: var(--accent-text);
    font: inherit;
    cursor: pointer;
    text-decoration: underline;
  }
  .gh.wrap {
    flex-wrap: wrap;
  }
  .gh.wrap .tools {
    margin-top: 0;
  }
  .sub {
    font-size: var(--fs-12);
    color: var(--text-3);
  }
  .presets {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .group {
    display: grid;
    gap: 6px;
  }
  .gh {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 8px;
  }
  .gh,
  .rh,
  .row,
  .keys,
  .opts {
    min-width: 0;
  }
  .rl {
    flex: none;
    white-space: nowrap;
    min-width: 62px;
    color: var(--text-2);
  }
  .rv {
    min-width: 40px;
    text-align: right;
    font-variant-numeric: tabular-nums;
  }
  .link {
    border: 0;
    background: transparent;
    color: var(--accent-text);
    font: inherit;
    font-size: var(--fs-12);
    text-decoration: underline;
    cursor: pointer;
    padding: 0 0 0 6px;
  }
  .rh {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 8px;
  }
  .pill {
    font-size: var(--fs-11);
    font-weight: var(--fw-semibold);
    color: var(--accent-text);
    background: var(--accent-soft);
    border-radius: 999px;
    padding: 2px 8px;
    cursor: default;
  }
  .pill.combo {
    color: var(--text-1);
    background: var(--surface-3);
    white-space: nowrap;
  }
  .pnote {
    margin: 0;
    font-size: var(--fs-11);
    color: var(--text-3);
    line-height: var(--lh-normal);
  }
  .ms {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    font-size: var(--fs-12);
    color: var(--text-3);
  }
  .ms input {
    width: 64px;
    height: 22px;
    border-radius: var(--r-sm);
    border: 1px solid var(--border-strong);
    background: var(--surface-1);
    color: var(--text-1);
    font: inherit;
    font-size: var(--fs-12);
    padding: 0 6px;
  }
  .drop {
    margin-left: auto;
    border: 0;
    padding: 0;
    background: transparent;
    color: var(--text-3);
    font: inherit;
    font-size: var(--fs-12);
    cursor: pointer;
  }
  .drop:hover {
    color: var(--danger);
    text-decoration: underline;
  }
  .opts {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 14px;
    padding-top: 8px;
    border-top: 1px solid var(--border);
    font-size: var(--fs-12);
    color: var(--text-2);
  }
  .opt {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    cursor: pointer;
  }
  .opt input,
  .rate input {
    accent-color: var(--accent);
  }
  .rate {
    display: inline-flex;
    align-items: center;
    gap: 8px;
    flex: 1 1 100%;
    min-width: 0;
  }
  .rate input {
    flex: 1;
    min-width: 0;
  }
  .rate span {
    font-variant-numeric: tabular-nums;
    color: var(--text-1);
    min-width: 40px;
    text-align: right;
  }
  .row {
    border: 1px solid var(--border);
    border-radius: var(--r-md);
    padding: 10px 12px;
    display: grid;
    gap: 8px;
    transition: border-color var(--dur-fast) var(--ease-out);
  }
  .row.capturing {
    border-color: var(--accent);
    background: var(--accent-soft);
  }
  .t {
    font-size: var(--fs-12);
    color: var(--text-2);
    font-weight: var(--fw-medium);
  }
  .keys {
    display: flex;
    gap: 6px;
    flex-wrap: wrap;
    font-size: var(--fs-13);
  }
  .macrochip {
    border-color: var(--layer-3);
  }
  .open {
    border: 0;
    padding: 0;
    background: transparent;
    color: inherit;
    font: inherit;
    cursor: pointer;
  }
  .open:hover {
    color: var(--accent-text);
    text-decoration: underline;
  }
  .layerchip {
    border-color: var(--accent);
    color: var(--accent-text);
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  .x {
    border: 0;
    background: transparent;
    color: var(--text-3);
    cursor: pointer;
    padding: 0 2px;
    font-size: 14px;
    line-height: 1;
  }
  .x:hover {
    color: var(--danger);
  }
  .actions {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .empty {
    border: 1px dashed var(--border-strong);
    border-radius: var(--r-sm);
    background: transparent;
    color: var(--text-3);
    font: inherit;
    font-size: var(--fs-12);
    padding: 5px 10px;
    cursor: pointer;
  }
  .empty:hover {
    border-color: var(--accent);
    color: var(--accent-text);
  }
  .hmain {
    min-width: 0;
  }
  .tools {
    display: flex;
    gap: 4px;
  }
  .tool {
    height: 24px;
    padding: 0 8px;
    border: 1px solid var(--border);
    border-radius: var(--r-sm);
    background: transparent;
    color: var(--text-2);
    font: inherit;
    font-size: var(--fs-12);
    cursor: pointer;
  }
  .tool:hover:not(:disabled) {
    border-color: var(--accent);
    color: var(--text-1);
  }
  .tool:disabled {
    opacity: 0.4;
    cursor: default;
  }
  .tool.danger:hover {
    border-color: var(--danger);
    color: var(--danger);
  }
  .why {
    font-size: var(--fs-11);
    color: var(--text-3);
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    min-width: 0;
  }
  .inherit {
    display: grid;
    gap: 8px;
    padding: 10px 12px;
    border-radius: var(--r-md);
    border: 1px dashed var(--border-strong);
    font-size: var(--fs-12);
    color: var(--text-2);
  }
  .inherit .btn {
    justify-self: start;
  }
  .flow {
    font-size: var(--fs-12);
    color: var(--text-2);
  }
  .flow summary {
    cursor: pointer;
    color: var(--text-3);
  }
  .flow summary:hover {
    color: var(--text-1);
  }
  .flow ul {
    margin: 6px 0 0;
    padding: 8px 12px 8px 26px;
    border-radius: var(--r-md);
    background: var(--surface-2);
    display: grid;
    gap: 2px;
  }
  .tabs {
    display: flex;
    gap: 2px;
    border-bottom: 1px solid var(--border);
  }
  .tabs button {
    border: 0;
    border-bottom: 2px solid transparent;
    margin-bottom: -1px;
    background: transparent;
    color: var(--text-2);
    font: inherit;
    font-size: var(--fs-13);
    font-weight: var(--fw-medium);
    padding: 8px 10px;
    cursor: pointer;
  }
  .tabs button.on {
    color: var(--text-1);
    border-bottom-color: var(--accent);
  }
  .ldot {
    display: inline-block;
    width: 7px;
    height: 7px;
    border-radius: 50%;
    margin-right: 6px;
    vertical-align: 1px;
  }
  :global(.btn.small) {
    height: 26px;
    padding: 0 10px;
    font-size: var(--fs-12);
  }
  .hint {
    font-size: var(--fs-12);
    color: var(--accent-text);
    font-weight: var(--fw-medium);
  }
  .muted {
    color: var(--text-3);
    font-size: var(--fs-13);
  }
  .notes {
    font-size: var(--fs-12);
    color: var(--text-2);
    display: grid;
    gap: 4px;
  }
  .notes summary {
    cursor: pointer;
    color: var(--warning);
  }
</style>
