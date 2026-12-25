<script lang="ts">
  import { live } from './live.svelte'
  import { deviceLabel } from './devices'
  import { tr } from './i18n'
  import type { PlayerAssignment, ProfileInfo } from './tauri'

  let { players, profiles, layerRumble, onchange }: {
    players: PlayerAssignment[]
    profiles: ProfileInfo[]
    layerRumble: boolean
    onchange: (players: PlayerAssignment[]) => void
  } = $props()

  const rows = $derived([
    ...live.devices.filter((d) => !d.setup?.choices.length).map((d) => ({
      key: d.key,
      name: deviceLabel(d, live.devices),
      device: d,
    })),
    ...players.filter((p) => !live.devices.some((d) => d.key === p.key))
      .map((p) => ({ key: p.key, name: p.name, device: null })),
  ])

  function update(key: string, name: string, profile: string, feedback: boolean) {
    const next = players.filter((p) => p.key !== key)
    if (profile) next.push({ key, name, profile, layerRumble: feedback })
    onchange(next)
  }
</script>

<div class="players">
  {#each rows as row (row.key)}
    {const player = $derived(players.find((p) => p.key === row.key))}
    {const missing = $derived(player && !profiles.some((p) => p.id === player.profile))}
    <div class="row">
      <div>
        <strong>{row.name}</strong>
        {#if !row.device}
          <small>{tr`Nicht verbunden`}</small>
        {:else if row.device.player?.running}
          <small class="running">{tr`Ebene ${row.device.player.layer + 1}`}</small>
        {:else if player && live.enabled && !live.calibrating && !live.osk}
          <small>{tr`Tasten loslassen und Sticks zentrieren`}</small>
        {/if}
        {#if row.device?.identity === 'slot'}
          <small>{tr`Zuordnung gilt für den Steckplatz.`}</small>
        {/if}
      </div>
      <div>
        <select aria-label={tr`Profil für ${row.name}`} value={player?.profile ?? ''}
          onchange={(e) => update(row.key, row.name, e.currentTarget.value, player?.layerRumble ?? layerRumble)}>
          <option value="">{tr`Nicht zugeordnet`}</option>
          {#if missing && player}
            <option value={player.profile} disabled>{tr`Profil fehlt`}</option>
          {/if}
          {#each profiles as p (p.id)}
            <option value={p.id}>{p.name}</option>
          {/each}
        </select>
        {#if player && row.device?.rumble !== false && !missing}
          <label>
            <input type="checkbox" checked={player.layerRumble} aria-label={tr`Ebenenwechsel bestätigen für ${row.name}`}
              onchange={(e) => update(row.key, row.name, player.profile, e.currentTarget.checked)} />
            {tr`Vibration bei Ebenenwechsel`}
          </label>
        {/if}
      </div>
    </div>
  {:else}
    <small>{tr`Kein Controller verbunden`}</small>
  {/each}
  <small>{tr`Die Geräteauswahl bestimmt die Live-Anzeige und Kalibrierung. Auto-Profile ändern die Zuordnungen nicht. Not-Aus und Kalibrierung pausieren alle Controller.`}</small>
</div>

<style>
  .players, .row, .row > div { display: grid; gap: 8px; min-width: 0; }
  .row {
    grid-template-columns: repeat(auto-fit, minmax(min(210px, 100%), 1fr));
    align-items: start;
    padding: 12px;
    background: var(--surface-1);
    border: 1px solid var(--border);
    border-radius: var(--r-md);
    font-size: var(--fs-13);
    overflow-wrap: anywhere;
  }
  .row strong { font-weight: var(--fw-medium); padding-top: 6px; }
  small, label { color: var(--text-3); font-size: var(--fs-12); line-height: 1.5; }
  .running { color: var(--accent-text); }
  select {
    font: inherit;
    min-width: 0;
    height: 32px;
    padding: 0 8px;
    border-radius: var(--r-sm);
    border: 1px solid var(--border-strong);
    color: var(--text-1);
    background: var(--surface-1);
  }
  label { display: flex; align-items: center; gap: 4px; cursor: pointer; }
  input { accent-color: var(--accent); }
</style>
