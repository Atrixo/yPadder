<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { onMount } from 'svelte'
  import { api } from './api'
  import { bindingConflicts, type Finding } from './conflicts'
  import { tr } from './i18n'
  import { live } from './live.svelte'
  import { inTauri, type ProfileView } from './tauri'
  import { fail } from './toasts.svelte'

  let { profile, blockedExe, elevated }: { profile: ProfileView | null; blockedExe: string | null; elevated: boolean } = $props()
  let running = $state<string[]>([])
  let scanning = $state(false)
  let scanError = $state('')

  async function refresh() {
    if (scanning || !inTauri) return
    scanning = true
    try {
      running = await invoke<string[]>('running_mappers')
      scanError = ''
    } catch (e) {
      running = []
      scanError = String(e)
    } finally {
      scanning = false
    }
  }

  onMount(() => {
    void refresh()
    const timer = setInterval(refresh, 5000)
    return () => clearInterval(timer)
  })

  const links = $derived(live.dualLink || live.devices.some((a) =>
    a.connection === 'wired' && live.devices.some((b) => b.connection === 'bluetooth' && a.family === b.family)))
  const bindings = $derived(profile ? bindingConflicts(profile, live.family ?? null) : [])
  const checks = $derived.by(() => {
    const results: Finding[] = []
    if (links) {
      results.push({
        fact: tr`USB und Bluetooth melden Controller derselben Familie.`,
        advice: tr`Es können zwei Geräte sein. Wenn nur ein Controller angeschlossen ist, trenne eine Verbindung und prüfe die Rohwerte erneut.`,
      })
    }
    if (blockedExe && !elevated) {
      results.push({
        fact: tr`${blockedExe} läuft als Administrator, yPadder mit normalen Rechten.`,
        advice: tr`Windows kann Eingaben blockieren. Starte das Zielprogramm nach Möglichkeit ohne Administratorrechte und teste erneut.`,
      })
    }
    if (live.outputError) {
      results.push({
        fact: tr`Letzter Ausgabefehler: ${live.outputError}`,
        advice: tr`Wiederhole die Eingabe im Eingabetest. Vergleiche die Übermittlung in einem normalen Editor und im Zielprogramm.`,
      })
    }
    return results
  })
</script>

<h3>{tr`Reagiert das Spiel zweimal?`}</h3>
<article>
  <strong>{tr`Direkte Controller-Steuerung im Spiel`}</strong>
  <p>{tr`Drücke die Taste im Eingabetest einmal. Prüfe die Rohwerte und die Belegung. Schalte dann das Mapping aus und teste im Spiel erneut. Reagiert es weiterhin, prüfe die Controller-Belegung im Spiel und pausiere weitere Mapper einzeln.`}</p>
  <p>{tr`yPadder ändert keine Einstellungen anderer Programme.`}</p>
</article>

<div class="head">
  <h3>{tr`Laufende Mapper`}</h3>
  {#if inTauri}<button class="btn" disabled={scanning} onclick={refresh}>{tr`Erneut prüfen`}</button>{/if}
</div>
{#if !inTauri}
  <p>{tr`Die Prozessprüfung ist nur in der Windows-App verfügbar.`}</p>
{:else if scanError}
  <p role="alert">{tr`Prozessprüfung fehlgeschlagen: ${scanError}`}</p>
{:else if running.length}
  <p>{tr`Erkannte Prozesse zeigen, welche Programme laufen. Ob sie diesen Controller steuern, ist unbekannt.`}</p>
  {#each running as program (program)}
    <article>
      <strong>{program}</strong>
      {#if program === 'Steam'}
        <p>{tr`Teste das Spiel einmal ohne Steam Input. Bei doppelten Eingaben auf dem Desktop prüfe das Desktop-Layout in den Steam-Controller-Einstellungen.`}</p>
        <button class="btn" onclick={() => api.openSteamControllerSettings().catch(fail)}>{tr`Steam-Einstellungen`}</button>
      {:else}
        <p>{tr`Pausiere die Belegung in ${program}. Teste dieselbe Taste erneut und aktiviere nur die gewünschte Belegung.`}</p>
      {/if}
    </article>
  {/each}
{:else if !scanning}
  <p>{tr`Keine bekannten Mapper-Prozesse gefunden.`}</p>
{/if}

{#snippet findings(title: string, rows: Finding[], empty: string)}
  <h3>{title}</h3>
  {#each rows as row}
    <article><strong>{row.fact}</strong><p>{row.advice}</p></article>
  {:else}
    <p>{empty}</p>
  {/each}
{/snippet}

{@render findings(tr`Verbindungen und Rechte`, checks, tr`Keine Hinweise auf Verbindungs- oder Rechteprobleme.`)}
{@render findings(tr`Belegungen · ${profile?.name ?? '–'}`, bindings, profile ? tr`Keine Überschneidungen erkannt.` : tr`Öffne ein Profil, um die Belegungen zu prüfen.`)}

<style>
  h3, p {
    margin: 0;
  }
  .head {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  h3 {
    font-size: var(--fs-14);
  }
  article {
    display: grid;
    gap: var(--sp-1);
    justify-items: start;
    padding: var(--sp-3);
    background: var(--surface-2);
    border-radius: var(--r-md);
  }
  p {
    color: var(--text-2);
    line-height: var(--lh-normal);
  }
  article .btn {
    margin-top: var(--sp-1);
  }
</style>
