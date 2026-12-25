<script lang="ts">
  import { tr } from './i18n'
  import { live } from './live.svelte'
  import { buttonName, controlName, layerSummary, pressIds } from './labels'
  import type { AimConfig, GyroConfig, ProfileView } from './tauri'

  let { profile, ongyro }: { profile: ProfileView; ongyro: (value: GyroConfig) => Promise<void> } = $props()
  const defaults: AimConfig = { turn: 4320, ads_turn: 4320, calibrated: false, flick: false, menu: 'button.left_shoulder' }
  const aim = $derived(profile.gyro.aim ?? defaults)
  const buttons = $derived(pressIds(profile).filter((id) => id.startsWith('button.')))
  const clash = $derived(layerSummary(profile, aim.menu, 0))
  const device = $derived(live.devices.find((d) => d.active))
  const canMeasure = $derived(live.enabled && !live.osk && !live.calibrating && live.turnMeter && device
    && (live.multiplayer ? device.player?.id === profile.id && device.player.running : live.mappingName === profile.name))
  let target = $state<'turn' | 'ads_turn'>('turn')
  let angle = $state(360)
  let capture = $state<{ epoch: number; units: number; key: string; revision: number } | null>(null)
  let measured = $state<number | null>(null)
  let interrupted = $state(false)
  const distance = $derived(capture && live.turnMeter ? Math.abs(live.turnMeter[1] - capture.units) : 0)
  const proposal = $derived(measured && angle >= 1 && angle <= 360 ? Math.round(measured * 360 / angle) : 0)
  const valid = $derived(proposal >= 360 && proposal <= 100000)

  $effect(() => {
    const d = live.delivery
    if (capture && (!canMeasure || capture.epoch !== live.turnMeter?.[0] || capture.key !== device?.key
      || capture.revision !== profile.revision || (d && d.submitted > d.accepted))) {
      capture = null
      interrupted = true
    }
  })

  function start() {
    if (!canMeasure || !live.turnMeter || !device) return
    interrupted = false
    measured = null
    capture = { epoch: live.turnMeter[0], units: live.turnMeter[1], key: device.key, revision: profile.revision }
  }

  async function save(patch: Partial<AimConfig>) {
    await ongyro({ ...profile.gyro, aim: { ...aim, ...patch } })
  }

  function adjust(key: 'turn' | 'ads_turn', field: HTMLInputElement) {
    if (field.validity.valid) void save({ [key]: field.valueAsNumber })
    else field.value = String(aim[key])
  }
</script>

<section aria-label={tr`Drehkalibrierung`}>
  <strong>{tr`Drehkalibrierung · experimentell`}</strong>
  <p>{tr`Noch nicht in Spielen geprüft. Nutze im Spiel eine feste Empfindlichkeit ohne Mausbeschleunigung.`}</p>
  <div class="numbers">
    <label>{tr`Normal · 360°`}
      <input type="number" min="360" max="100000" required value={aim.turn} disabled={!!capture} onchange={(e) => adjust('turn', e.currentTarget)} />
    </label>
    <label>{tr`Visier · 360°`}
      <input type="number" min="360" max="100000" required value={aim.ads_turn} disabled={!!capture} onchange={(e) => adjust('ads_turn', e.currentTarget)} />
    </label>
  </div>
  <p>{tr`Mauseinheiten je volle Drehung. Ab 50 % am linken Trigger gilt der Visierwert.`}</p>
  <details>
    <summary>{tr`Drehung im Spiel messen`}{capture ? ` · ${distance}` : ''}</summary>
    <div class="steps">
      <p>{tr`1. Fixiere das Profil. Aktiviere das Mapping und nutze einen Stick im relativen Mausmodus oder den Gyro.`}</p>
      <label>{tr`Messung für`}
        <select bind:value={target} disabled={!!capture} onchange={() => (measured = null)}>
          <option value="turn">{tr`Normal`}</option>
          <option value="ads_turn">{tr`Visier`}</option>
        </select>
      </label>
      <p>{tr`2. Starte die Messung. Drehe dich im Spiel mit dem Controller einmal bis zum selben Punkt. Halte fürs Visier den linken Trigger. Stoppe danach hier.`}</p>
      {#if capture}
        <output>{tr`${distance} Mauseinheiten`}</output>
        <button class="btn" onclick={() => { measured = distance; capture = null }}>{tr`Messung stoppen`}</button>
        <button class="btn" onclick={() => (capture = null)}>{tr`Abbrechen`}</button>
      {:else}
        <button class="btn" disabled={!canMeasure} onclick={start}>{tr`Messung starten`}</button>
        {#if !canMeasure}<p>{tr`Für die Messung muss dieser Controller mit dem geöffneten Profil aktiv sein.`}</p>{/if}
      {/if}
      {#if interrupted}<p role="alert">{tr`Ausgabe unterbrochen oder Profil gewechselt. Starte die Messung erneut.`}</p>{/if}
      {#if measured !== null}
        <p>{tr`3. yPadder hat ${measured} horizontale Mauseinheiten gezählt. Gib den im Spiel beobachteten Winkel an.`}</p>
        <label>{tr`Beobachteter Winkel in Grad`}
          <input type="number" min="1" max="360" bind:value={angle} />
        </label>
        {#if valid}
          <button class="btn primary" onclick={() => { void save({ [target]: proposal }); measured = null }}>{tr`${proposal} Einheiten für 360° übernehmen`}</button>
        {:else}
          <p role="alert">{tr`Erwartet werden 360 bis 100.000 Einheiten pro Drehung. Miss erneut oder korrigiere den Winkel.`}</p>
        {/if}
      {/if}
    </div>
  </details>
  <label class="choice"><input type="checkbox" checked={aim.calibrated} disabled={!!capture} onchange={(e) => save({ calibrated: e.currentTarget.checked })} />
    {tr`Drehwerte für den Gyro verwenden`}
  </label>
  <label class="choice"><input type="checkbox" checked={aim.flick} disabled={!!capture} onchange={(e) => save({ flick: e.currentTarget.checked })} />
    {tr`Flick Stick am rechten Stick`}
  </label>
  {#if aim.flick}
    <p>{tr`Stick zentrieren, dann zum Rand bewegen. Rechts dreht um 90°, unten um 180°. Am Rand weiterdrehen für kleine Korrekturen.`}</p>
    {#if !live.hasGyro}<p>{tr`Ohne Gyro bleibt die klassische Stickbelegung aktiv.`}</p>{/if}
    <label>{tr`Für Menüs halten`}
      <select value={aim.menu} disabled={!!capture} onchange={(e) => save({ menu: e.currentTarget.value })}>
        {#each buttons as id}<option value={id}>{controlName(id, live.family)}</option>{/each}
      </select>
    </label>
    <p>{tr`Beim Halten pausiert der Gyro und der rechte Stick nutzt seine normale Belegung. Beim Wechsel den Stick kurz zentrieren.`}</p>
    {#if clash}<p>{tr`${buttonName(aim.menu, live.family)} löst dabei weiterhin die eigene Belegung aus (${clash}).`}</p>{/if}
  {/if}
</section>

<style>
  section, .steps, label {
    display: grid;
    gap: var(--sp-2);
    min-width: 0;
  }
  section {
    font-size: var(--fs-12);
    background: var(--surface-2);
    border-radius: var(--r-md);
    padding: var(--sp-3);
  }
  p {
    margin: 0;
    line-height: var(--lh-normal);
    color: var(--text-2);
  }
  .numbers {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--sp-2);
  }
  .choice {
    grid-template-columns: auto 1fr;
    align-items: center;
  }
  summary {
    cursor: pointer;
    color: var(--accent-text);
  }
  .steps {
    margin-top: var(--sp-2);
  }
  select, input[type="number"] {
    min-width: 0;
    padding: var(--sp-1);
    color: var(--text-1);
    font: inherit;
    border-radius: var(--r-sm);
    border: 1px solid var(--border-strong);
    background: var(--surface-1);
  }
  output {
    font-variant-numeric: tabular-nums;
  }
</style>
