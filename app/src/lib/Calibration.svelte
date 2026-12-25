<script lang="ts">
  import { onDestroy } from 'svelte'
  import { calibrate, type CalibrationAction } from './calibration'
  import { confirm } from './confirm.svelte'
  import { tr } from './i18n'
  import { badgeName, controlName } from './labels'
  import { live } from './live.svelte'
  import { inTauri, snake } from './tauri'
  import { toast } from './toasts.svelte'

  const device = $derived(live.devices.find((d) => d.active))
  const status = $derived(live.calibration)
  const stage = $derived(status?.stage)
  const values = $derived(status?.values)
  const preview = $derived(stage === 'preview' || (stage === 'idle' && !!values))
  const buttons = $derived([
    'South', 'East', 'West', 'North', 'LeftShoulder', 'RightShoulder', 'Back', 'Start',
    'LeftStick', 'RightStick', 'DPadUp', 'DPadDown', 'DPadLeft', 'DPadRight', 'Guide',
    ...(live.hasTouchpad ? ['Touchpad'] : []),
    ...(device?.setup?.extras ?? []).map((id) => id.slice(7).replace(/(?:^|_)([a-z])/g, (_, c: string) => c.toUpperCase())),
  ])
  const steps = [tr`Tasten prüfen`, tr`Ruhe messen`, tr`Bereich messen`, tr`Vorschau`]
  const step = $derived(['buttons', 'rest', 'range', 'preview'].indexOf(stage ?? ''))
  const sticks = $derived([live.leftStick, live.rightStick])
  const triggers = $derived([live.leftTrigger, live.rightTrigger])
  const percent = (v: number) => `${Math.round(v * 100)} %`

  let busy = $state(false)
  let error = $state('')
  let session = $state<{ key: string; token: number } | null>(null)
  let disposed = false

  $effect(() => {
    if (session && (!device || device.key !== session.key || (status && status.token > session.token))) {
      session = null
      if (!busy) error = tr`Die Messung wurde unterbrochen. Prüfe den Controller und starte erneut.`
    }
  })

  function stop() {
    const current = session ?? (device && status && step >= 0 ? { key: device.key, token: status.token } : null)
    session = null
    if (current) void calibrate(current.key, current.token, 'cancel').catch(() => {})
  }

  onDestroy(() => {
    disposed = true
    stop()
  })

  async function run(action: CalibrationAction) {
    if (busy || !device || !status) return
    const { key, name } = device
    const { token } = status
    busy = true
    error = ''
    try {
      if (action === 'reset' && !(await confirm(tr`Kalibrierung zurücksetzen?`, tr`Für ${name} gelten dann wieder die ursprünglichen Gerätewerte.`, tr`Zurücksetzen`))) return
      if (disposed) return
      const next = await calibrate(key, token, action)
      if (action === 'start') {
        session = { key, token: next }
        if (disposed || document.hidden) stop()
      } else if (action === 'save' || action === 'cancel' || action === 'reset') {
        session = null
        if (action === 'save') toast(tr`Kalibrierung für ${name} gespeichert`)
        if (action === 'reset') toast(tr`Kalibrierung für ${name} zurückgesetzt`)
      }
    } catch (e) {
      error = String(e)
    } finally {
      busy = false
    }
  }
</script>

<svelte:window onpagehide={stop} />
<svelte:document onvisibilitychange={() => document.hidden && stop()} />

<section aria-label={tr`Kalibrierung`}>
  <h3>{tr`Hardwaretest und Kalibrierung`}</h3>
  {#if !inTauri}
    <p>{tr`Der Hardwaretest benötigt einen echten Controller und ist nur in der Desktop-App verfügbar.`}</p>
  {:else if !device || !status}
    <p>{tr`Verbinde einen Controller und drücke eine Taste, um ihn auszuwählen.`}</p>
  {:else}
    <div class="device">
      <strong>{device.name}</strong>
      {#if stage === 'idle'}
        <span>{values ? tr`Kalibrierung aktiv` : tr`Originalwerte`}</span>
      {:else}
        <span>{tr`Ausgabe und Controller-Navigation pausiert`}</span>
      {/if}
    </div>

    {#if stage === 'idle'}
      <p>{tr`Prüfe die Tasten und miss beide Sticks und Trigger. Die Korrektur gilt für diesen Controller in allen Profilen. Die Totzonen im Profil bleiben zusätzlich wirksam.`}</p>
      {#if device.identity === 'slot'}
        <p>{tr`Ohne eindeutige Gerätekennung gilt die Kalibrierung für diesen Anschluss. Prüfe sie nach einem Controllerwechsel.`}</p>
      {/if}
      <p>{tr`Für die nächsten Schritte brauchst du Maus oder Tastatur.`}</p>
    {:else if stage === 'release'}
      <p role="status">{tr`Lass alle Tasten, Sticks und Trigger los, um fortzufahren.`}</p>
    {:else}
      <ol>
        {#each steps as name, i}
          <li class={{ current: step === i, done: step > i }} aria-current={step === i ? 'step' : undefined}>
            <b>{step > i ? '✓' : i + 1}</b> {name}
          </li>
        {/each}
      </ol>
    {/if}

    {#if stage === 'buttons'}
      <p>{tr`Drücke jede verfügbare Taste einmal. Ein Häkchen bestätigt die Eingabe. Nicht vorhandene oder von Windows belegte Tasten kannst du überspringen.`}</p>
      <div class="buttons">
        {#each buttons as button}
          {const id = $derived(`button.${snake(button)}`)}
          {const seen = $derived(status.buttons.includes(button))}
          <div class={{ seen, held: live.buttons.includes(button) }} title={button === 'Guide' ? 'Guide' : controlName(id, device.family)}>
            {button === 'Guide' ? 'Guide' : badgeName(id, device.family)} {seen ? '✓' : ''}
          </div>
        {/each}
      </div>
      <p>{tr`${status.buttons.length} Tasten erkannt`}</p>
    {:else if stage === 'rest'}
      <p role="status">{tr`Lege den Controller ab und berühre ihn 1,5 Sekunden lang nicht. Bei Bewegung startet die Messung erneut.`}</p>
      <progress max="1" value={status.progress} aria-label={tr`Ruhe messen`}></progress>
      <small>{tr`Maximal 20 % Auslenkung pro Stick, 4 % Schwankung je Achse und 12 % pro Trigger.`}</small>
    {:else if stage === 'range'}
      <p role="status">{tr`Führe beide Sticks langsam einmal am Rand entlang. Drücke beide Trigger vollständig durch. Jede Richtung und jeder Trigger muss mindestens 65 % erreichen.`}</p>
    {:else if stage === 'preview'}
      <p>{tr`Teste die Korrektur. In Ruhe sollten alle Werte bei null liegen. Speichere nur, wenn die Sticks und Trigger den ganzen Bereich erreichen.`}</p>
    {/if}

    {#if live.hasGyro}
      {#if stage === 'idle' || stage === 'rest'}
        <p>{tr`Gyro · experimentell. Beim Messen des Ruhepunkts muss der Controller flach und ruhig liegen. Die Korrektur gilt für alle Profile dieses Geräts.`}</p>
      {/if}
      {#if values?.gyro_bias && stage !== 'rest'}
        <p>{tr`Gyro-Ruhepunkt XYZ`} · {values.gyro_bias.map((v) => v.toFixed(2)).join(' / ')} °/s</p>
        {#if preview}
          <p>{tr`Korrigiert`} · {live.gyro.map((v, i) => (live.gyro.some(Boolean) ? v - (values?.gyro_bias?.[i] ?? 0) : 0).toFixed(2)).join(' / ')} °/s</p>
        {/if}
      {/if}
    {/if}

    {#if preview || stage === 'range' || stage === 'rest'}
      <div class="panels">
        {#each sticks as [x, y], i}
          {const stick = $derived(values?.sticks[i])}
          {const corrected = $derived(status.corrected)}
          {const trigger = $derived(values?.triggers[i])}
          <div class="panel">
            <h4>{i === 0 ? tr`Linker Stick` : tr`Rechter Stick`}</h4>
            <div class="meter">
              <svg viewBox="-57 -57 114 114" aria-hidden="true">
                <circle r="50" class="ring" />
                <path d="M-50 0H50 M0 -50V50" />
                {#if stick && stage !== 'rest'}
                  <circle cx={stick.center[0] * 50} cy={-stick.center[1] * 50} r={stick.deadzone * 50} class="zone" />
                {/if}
                <circle cx={x * 50} cy={-y * 50} r="5" class="raw" />
                {#if preview}
                  <circle cx={corrected[i * 2] * 50} cy={-corrected[i * 2 + 1] * 50} r="3.5" class="corrected" />
                {/if}
              </svg>
              <dl>
                <dt>{tr`Rohwert`}</dt>
                <dd>{x.toFixed(2)} / {y.toFixed(2)}</dd>
                {#if preview}
                  <dt class="accent">{tr`Korrigiert`}</dt>
                  <dd>{corrected[i * 2].toFixed(2)} / {corrected[i * 2 + 1].toFixed(2)}</dd>
                {/if}
                {#if stick && stage !== 'rest'}
                  <dt>{tr`Drift · Totzone`}</dt>
                  <dd>{percent(Math.hypot(...stick.center))} · {percent(stick.deadzone)}</dd>
                {/if}
              </dl>
            </div>
            {#if stick && stage !== 'rest'}
              <div class="bounds">
                {#each stick.outer as extent, j}
                  <span class={{ ok: extent >= 0.65 }}>{['←', '→', '↓', '↑'][j]} {percent(extent)}</span>
                {/each}
              </div>
            {/if}
            <div class="trigger">
              <b>{controlName(i === 0 ? 'trigger.left' : 'trigger.right', device.family)}</b>
              <span>{percent(triggers[i])}{#if preview} → <span class="accent">{percent(corrected[i + 4])}</span>{/if}</span>
            </div>
            <div class="track"><div style:width={`${100 * (preview ? corrected[i + 4] : triggers[i])}%`}></div></div>
            {#if trigger && stage === 'range'}
              <small>{tr`Totzone ${percent(trigger[0])} · Maximum ${percent(trigger[1])}`}</small>
            {:else if trigger && preview}
              <small>{tr`Messbereich`} {percent(trigger[0])} – {percent(trigger[1])}</small>
            {/if}
          </div>
        {/each}
      </div>
    {/if}

    <div class="actions">
      {#if stage === 'idle'}
        <button class="btn primary" disabled={busy} onclick={() => run('start')}>{tr`Hardwaretest starten`}</button>
        {#if values}
          <button class="btn" disabled={busy} onclick={() => run('reset')}>{tr`Zurücksetzen`}</button>
        {/if}
      {:else if step >= 0}
        {#if stage === 'buttons'}
          <button class="btn primary" disabled={busy} onclick={() => run('measure')}>{tr`Ruhe messen`}</button>
        {:else if stage === 'range'}
          <button class="btn primary" disabled={busy || !status.ready} onclick={() => run('preview')}>{tr`Vorschau`}</button>
        {:else if stage === 'preview'}
          <button class="btn primary" disabled={busy || !status.ready} onclick={() => run('save')}>{tr`Speichern`}</button>
        {/if}
        {#if stage === 'range' || stage === 'preview'}
          <button class="btn" disabled={busy} onclick={() => run('measure')}>{tr`Erneut messen`}</button>
        {/if}
        <button class="btn" disabled={busy} onclick={() => run('cancel')}>{tr`Abbrechen`}</button>
      {/if}
    </div>
    {#if status.error}<p role="alert">{status.error}</p>{/if}
  {/if}
  {#if error}<p role="alert">{error}</p>{/if}
</section>

<style>
  section, .panel {
    display: grid;
    gap: var(--sp-3);
    font-size: var(--fs-13);
    min-width: 0;
  }
  h3, h4, p, dl, dd, ol { margin: 0; }
  p, small, dt { color: var(--text-2); }
  small, dt, .bounds, .buttons, .device span { font-size: var(--fs-12); }
  [role="alert"] { color: var(--danger); }
  .device, .actions, ol, li, .meter, .trigger, .bounds {
    display: flex;
    align-items: center;
    gap: var(--sp-2);
    flex-wrap: wrap;
  }
  .device, .trigger, .bounds { justify-content: space-between; }
  .device strong { overflow-wrap: anywhere; }
  .device span, .accent, li.current { color: var(--accent-text); }
  ol { padding: 0; list-style: none; }
  li { flex: 1; font-size: var(--fs-12); color: var(--text-2); }
  li b {
    border-radius: 50%;
    background: var(--surface-2);
    width: 22px;
    height: 22px;
    display: grid;
    place-items: center;
  }
  li.current b, .buttons .held { color: var(--on-accent); background: var(--accent); }
  li.done b, .seen, .bounds .ok { background: var(--success-soft); color: var(--text-1); }
  progress { width: 100%; accent-color: var(--accent); }
  .buttons, .panels { display: grid; gap: var(--sp-2); }
  .buttons { grid-template-columns: repeat(auto-fit, minmax(68px, 1fr)); }
  .buttons div, .bounds span { padding: 5px; border-radius: var(--r-sm); text-align: center; }
  .buttons div { border: 1px solid var(--border); }
  .panels { grid-template-columns: repeat(auto-fit, minmax(min(240px, 100%), 1fr)); }
  .panel { padding: var(--sp-3); background: var(--surface-2); border-radius: var(--r-md); gap: var(--sp-2); }
  svg { width: 40%; max-width: 124px; }
  .ring, path { stroke: var(--border-strong); fill: none; }
  .ring { fill: var(--surface-1); }
  .zone { fill: var(--accent-soft); stroke: var(--accent); }
  .raw { fill: none; stroke: var(--text-2); stroke-width: 2; }
  .corrected { fill: var(--accent); }
  .meter { justify-content: space-evenly; }
  dd { font: var(--fs-12) var(--font-mono); }
  dt:not(:first-child) { margin-top: 4px; }
  .trigger { font-variant-numeric: tabular-nums; }
  .track { height: 5px; background: var(--border-strong); overflow: hidden; border-radius: var(--r-full); }
  .track div { height: 100%; background: var(--accent); }
</style>
