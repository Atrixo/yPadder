<script lang="ts">
  import { onMount } from 'svelte'
  import { api } from './api'
  import { tr, lang } from './i18n'
  import { inTauri, type ProfileInfo, type SwitchEntry } from './tauri'

  let { profiles }: { profiles: ProfileInfo[] } = $props()
  let entries = $state.raw<SwitchEntry[]>([])
  let error = $state('')
  let clearing = $state(false)
  let request = 0

  const time = new Intl.DateTimeFormat(lang, { timeStyle: 'medium', hourCycle: 'h23' })
  const labels: Record<SwitchEntry['reason'], string> = {
    ignored: tr`Programm ignoriert`,
    locked: tr`Profil fixiert`,
    unmatched: tr`Keine passende Regel und kein Standardprofil`,
    current: tr`Bereits aktiv`,
    pending: tr`Wechsel vorgemerkt`,
    waiting: tr`Wartet auf ruhenden Controller`,
    switched: tr`Gewechselt`,
    failed: tr`Profil konnte nicht geladen werden`,
    cancelled: tr`Wechsel verworfen`,
    unavailable: tr`Aktives Fenster kann nicht ermittelt werden`,
  }

  async function refresh(clear = false) {
    if (clearing) return
    const id = ++request
    clearing = clear
    try {
      if (clear) await api.clearSwitchHistory()
      const list = await api.switchHistory()
      if (id === request) {
        entries = list
        error = ''
      }
    } catch (e) {
      if (id === request) error = String(e)
    } finally {
      if (id === request) clearing = false
    }
  }

  onMount(() => {
    void refresh()
    const timer = setInterval(() => { if (!document.hidden) void refresh() }, 1000)
    return () => clearInterval(timer)
  })
</script>

<div class="history">
  <div class="intro">
    <p>{tr`Die letzten 100 Entscheidungen dieser Sitzung. Fenstertitel und Programmpfade werden nicht protokolliert.`}</p>
    <button class="btn small" disabled={!entries.length || clearing} onclick={() => refresh(true)}>{tr`Protokoll leeren`}</button>
  </div>
  {#if error}<p class="bad" role="alert">{error}</p>{/if}
  {#if entries.length}
    <ol aria-label={tr`Wechselprotokoll`}>
      {#each entries as entry}
        <li>
          <time datetime={new Date(entry.stamp).toISOString()}>{time.format(entry.stamp)}</time>
          <div>
            <b>{entry.exe || 'yPadder'}</b>
            {#if entry.target}
              <span> → {profiles.find((p) => p.id === entry.target)?.name ?? entry.target}</span>
              <small>{entry.steamAppId ? `Steam · ${entry.steamAppId}` : entry.rule ? tr`Regel ${entry.rule}` : tr`Standardprofil`}</small>
            {/if}
          </div>
          <span class:ok={entry.reason === 'switched'} class:bad={entry.reason === 'failed' || entry.reason === 'unavailable'}>{labels[entry.reason]}</span>
        </li>
      {/each}
    </ol>
  {:else if !error}
    <p>{inTauri ? tr`Noch keine Einträge. Aktiviere Auto-Profile und wechsle zu einem anderen Programm.` : tr`Das Wechselprotokoll erfasst Programme in der Desktop-App.`}</p>
  {/if}
</div>

<style>
  .history { display: grid; gap: var(--sp-3); background: var(--surface-2); padding: var(--sp-3); border-radius: var(--r-md); font-size: var(--fs-12); }
  .intro { display: flex; gap: 12px; align-items: center; justify-content: space-between; }
  .intro button { flex-shrink: 0; }
  p, ol { margin: 0; color: var(--text-2); }
  ol { padding: 0; overflow-y: auto; max-height: 240px; list-style: none; }
  li { border-top: 1px solid var(--border); padding: 8px 4px; display: grid; grid-template-columns: auto 1.4fr 1fr; gap: 12px; overflow-wrap: anywhere; }
  time { font-family: var(--font-mono); }
  b { color: var(--text-1); }
  small { display: block; font-size: inherit; color: var(--text-3); }
  .ok { color: var(--success); }
  .bad { color: var(--danger); }
</style>
