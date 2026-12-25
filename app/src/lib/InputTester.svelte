<script lang="ts">
  import { onMount } from 'svelte'
  import { tr } from './i18n'
  import { buttonName, controlName } from './labels'
  import { historyMs, inputHistory, live, type InputFrame } from './live.svelte'
  import { HOLD_BACK, nav } from './padnav.svelte'
  import { snake } from './tauri'

  const start = performance.now()
  let end = $state(start)
  let frames = $state.raw<InputFrame[]>(inputHistory(start))
  let paused = $state(false)
  let index = $state(0)
  const frame = $derived(frames[paused ? index : frames.length - 1])
  const offset = $derived(frame ? `−${((end - frame.at) / 1000).toFixed(3)} s` : undefined)
  const sample = $derived(frame?.sample)
  const delivery = $derived(sample?.delivery)
  const position = (f: InputFrame) => historyMs - (end - f.at)
  const values = (v: number[]) => v.map((n) => n.toFixed(3)).join(' / ')

  function refresh() {
    end = performance.now()
    frames = inputHistory(end)
  }

  onMount(() => {
    const timer = setInterval(() => {
      if (!paused) refresh()
    }, 100)
    return () => clearInterval(timer)
  })

  function inspect(i: number) {
    index = Math.max(0, Math.min(i, frames.length - 1))
    paused = true
  }

  function seek(ms: number) {
    const next = frames.findIndex((f) => position(f) >= ms)
    if (next < 0) inspect(frames.length - 1)
    else if (next > 0 && ms - position(frames[next - 1]) < position(frames[next]) - ms) inspect(next - 1)
    else inspect(next)
  }

  function failed(p: InputFrame['sample']) {
    const d = p.delivery
    return d && (d.accepted < d.submitted || d.cursorMoves < d.cursorAttempts)
  }

  const traces = $derived.by(() => {
    let raw = ''
    let action = ''
    let sent = ''
    let error = ''
    for (const f of frames) {
      const p = f.sample
      const x = Math.round(position(f) / 30)
      const level = Math.min(1, Math.max(p.buttons.length ? 1 : 0, Math.hypot(...p.leftStick), Math.hypot(...p.rightStick), p.leftTrigger, p.rightTrigger))
      if (level) raw += `M${x} 30v-${Math.ceil(level * 26)}`
      if (p.resolvedNow) action += `M${x} 39v12`
      if (failed(p)) error += `M${x} 59v12`
      else if (p.delivery?.accepted || p.delivery?.cursorMoves) sent += `M${x} 59v12`
    }
    return { raw, action, sent, error }
  })
</script>

<div class="toolbar">
  <strong>{tr`Letzte 30 Sekunden`}</strong>
  {#if offset}<code>{offset}</code>{/if}
  <button class="btn" data-input-test={!paused && frame ? 'live' : 'paused'} disabled={!frame} onclick={() => {
    if (paused) {
      refresh()
      paused = false
    } else inspect(frames.length - 1)
  }}>{paused ? tr`Fortsetzen` : tr`Pausieren`}</button>
  <button class="btn" aria-label={tr`Vorherige Messung`} disabled={!frame || (paused ? index : frames.length - 1) <= 0} onclick={() => inspect((paused ? index : frames.length - 1) - 1)}>←</button>
  <button class="btn" aria-label={tr`Nächste Messung`} disabled={!paused || index >= frames.length - 1} onclick={() => inspect(index + 1)}>→</button>
</div>
{#if nav.on && !paused}
  <p>{tr`Alle Tasten werden getestet. ${buttonName('button.east', live.family)} ${HOLD_BACK} ms halten, um die Ansicht zu pausieren und zu navigieren.`}</p>
{/if}
<div class="timeline">
  <div class="legend"><span>{tr`Rohwerte`}</span><span>{tr`Aktion`}</span><span>Windows</span></div>
  <div>
    <svg viewBox="0 0 1000 76" preserveAspectRatio="none" aria-hidden="true">
      <path d="M0 34H1000M0 55H1000M166 0v76M333 0v76M500 0v76M667 0v76M833 0v76" stroke="var(--border)" />
      <path d={traces.raw} stroke="var(--accent)" />
      <path d={traces.action} stroke="var(--text-2)" />
      <path d={traces.sent} stroke="var(--success)" />
      <path d={traces.error} stroke="var(--danger)" stroke-width="5" />
      {#if frame}<path d={`M${position(frame) / 30} 0v76`} stroke="var(--text-1)" />{/if}
    </svg>
    <input type="range" min="0" max={historyMs} step="1" value={frame ? Math.round(position(frame)) : 0} aria-label={tr`Messzeitpunkt`} aria-valuetext={offset}
      disabled={!frame} oninput={(e) => seek(e.currentTarget.valueAsNumber)}
      onkeydown={(e) => {
        if (e.key !== 'ArrowLeft' && e.key !== 'ArrowRight') return
        e.preventDefault()
        inspect((paused ? index : frames.length - 1) + (e.key === 'ArrowLeft' ? -1 : 1))
      }} />
  </div>
</div>
{#if sample}
  <dl>
    <dt>{tr`Rohwerte`}</dt>
    <dd>
      <b>{sample.device ?? tr`Kein Controller verbunden`} · {sample.backend}</b>
      <div>{sample.buttons.map((b) => b === 'Guide' ? b : buttonName(`button.${snake(b)}`, sample.family)).join(' + ') || '–'}</div>
      <code>LS {values(sample.leftStick)} · RS {values(sample.rightStick)} · LT/RT {values([sample.leftTrigger, sample.rightTrigger])}</code>
      {#if sample.hasGyro}<code>Gyro {values(sample.gyro)}</code>{/if}
      {#if sample.hasTouchpad}
        {#each sample.touch as contact, i}<code>Touch {i + 1} · {values(contact)}</code>{/each}
      {/if}
    </dd>
    <dt>{tr`Profil`} / {tr`Ebene`}</dt>
    <dd>
      {sample.osk ? tr`Bildschirmtastatur` : sample.mappingName || '–'} · {sample.layer + 1} {sample.layerName ?? ''}
      {#if !sample.osk}<div>{sample.calibrating ? tr`Kalibrierung` : sample.enabled ? tr`Mapping aktiv` : tr`Vorschau bei ausgeschaltetem Mapping`}</div>{/if}
    </dd>
    <dt>{tr`Aktion`}</dt>
    <dd>
      {#if sample.resolvedNow}
        {#each sample.resolvedActions as action}
          <div>{controlName(action.control, sample.family)} → {action.outputs.join(' + ')}</div>
        {/each}
      {:else}
        {tr`Keine Aktion im Messintervall`}
      {/if}
    </dd>
    <dt>Windows</dt>
    <dd class={{ error: failed(sample) }}>
      {#if delivery && (delivery.submitted || delivery.cursorAttempts)}
        {#if delivery.submitted}<div>SendInput · {tr`${delivery.accepted} von ${delivery.submitted} angenommen`}</div>{/if}
        {#if delivery.cursorAttempts}<div>SetCursorPos · {tr`${delivery.cursorMoves} von ${delivery.cursorAttempts} angenommen`}</div>{/if}
        {#if failed(sample)}<div>{sample.outputError ?? tr`Ausgabefehler`}</div>{/if}
      {:else}
        {tr`Keine Übermittlung im Messintervall`}
      {/if}
    </dd>
  </dl>
  <p>{tr`Die Zähler zeigen, wie viele Ereignisse Windows angenommen hat. Ob das Zielprogramm sie verwendet, bleibt offen.`}</p>
{:else}
  <p>{tr`Warte auf Messwerte …`}</p>
{/if}

<style>
  .toolbar {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--sp-2);
  }
  strong {
    margin-right: auto;
  }
  .timeline {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: var(--sp-3);
    padding: var(--sp-2);
    background: var(--surface-2);
    border-radius: var(--r-md);
  }
  .legend {
    display: grid;
    grid-template-rows: 34px 21px 21px;
    align-items: center;
    font-size: var(--fs-12);
  }
  svg, input {
    display: block;
    width: 100%;
    margin: 0;
  }
  svg {
    height: 76px;
    stroke-width: 3;
  }
  input {
    accent-color: var(--accent);
    cursor: pointer;
  }
  dl {
    display: grid;
    grid-template-columns: max-content 1fr;
    gap: var(--sp-3);
    padding: var(--sp-3);
    border: 1px solid var(--border);
    border-radius: var(--r-md);
  }
  dl, dd, p {
    margin: 0;
  }
  dt, p {
    color: var(--text-2);
  }
  p, code {
    font-size: var(--fs-12);
  }
  code {
    font-family: var(--font-mono);
    display: block;
  }
  .error {
    color: var(--danger);
  }
</style>
