<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { tr } from './i18n'
  import { live } from './live.svelte'
  import { diagnose, previewReport } from './diagnostics'
  import { deviceLabel } from './devices'
  import { controlName } from './labels'
  import { inTauri, type ProfileView } from './tauri'
  import { fail, toast } from './toasts.svelte'

  let { profile, locked, onconflicts }: { profile: ProfileView | null; locked: boolean; onconflicts: () => void } = $props()
  const summary = $derived(diagnose(live, profile, locked))
  const batch = $derived(summary.delivery)
  let report = $state('')
  let saving = $state(false)

  async function save() {
    if (!report || saving) return
    saving = true
    try {
      if (await invoke<boolean>('export_diagnostics', { report })) {
        report = ''
        toast(tr`Diagnosebericht gespeichert`)
      }
    } catch (e) {
      fail(e)
    } finally {
      saving = false
    }
  }
</script>

<dl class="facts">
  <div>
    <dt>{tr`Aktiver Controller`} · {live.backend || '–'}</dt>
    <dd>{summary.active ? deviceLabel(summary.active, live.devices) : live.device ?? tr`Kein Controller verbunden`}</dd>
  </div>
  <div>
    <dt>{tr`Profil`} · {live.enabled ? tr`Mapping aktiv` : tr`Mapping aus`}</dt>
    <dd>{summary.name ?? '–'}</dd>
  </div>
  <div>
    <dt>{tr`Auswahlgrund`}</dt>
    <dd>{summary.reason}</dd>
  </div>
  <div>
    <dt>{tr`Aktive Ebene`}</dt>
    <dd>{summary.layer ? [summary.layer, summary.layerName].filter(Boolean).join(' · ') : '–'}</dd>
  </div>
  <div class="wide">
    <dt>{tr`Zuletzt aufgelöste Aktionen`}</dt>
    {#each summary.actions as action}
      <dd>
        {#if action.chord}{controlName(action.chord, live.family)} + {/if}{controlName(action.control, live.family)} → <code>{action.outputs.join(' + ')}</code>
        {#if action.layer != null} · {tr`Ebene ${action.layer + 1}`}{/if}
        {#if action.overridesBase}<strong>{tr`Überlagert die Basisbelegung`}</strong>{/if}
      </dd>
    {:else}
      <dd>{tr`Keine`}</dd>
    {/each}
  </div>
  <div class="wide">
    <dt>{tr`Letzte Windows-Ausgabe · alle Controller`}</dt>
    {#if batch}
      {#if batch.submitted}<dd>SendInput · {tr`${batch.accepted} von ${batch.submitted} angenommen`}</dd>{/if}
      {#if batch.cursorAttempts}<dd>SetCursorPos · {tr`${batch.cursorMoves} von ${batch.cursorAttempts} angenommen`}</dd>{/if}
      {#if summary.failed}<dd class="error">{tr`Windows hat Eingaben abgewiesen. Prüfe die Rechte unter Konflikte.`}</dd>{/if}
    {:else}
      <dd>{tr`Noch keine Übermittlung`}</dd>
    {/if}
  </div>
</dl>
{#if summary.source === 'unassigned'}
  <p>{tr`Weise diesem Controller unter Allgemein → Mehrspieler ein Profil zu.`}</p>
{:else if !live.enabled && !live.osk && !live.calibrating && summary.name}
  <p>{tr`Vorschau bei ausgeschaltetem Mapping`}</p>
{:else if summary.source === 'player' && !summary.active?.player?.running}
  <p>{tr`Lass Tasten und Sticks los, um die Belegung zu starten.`}</p>
{/if}
{#if summary.duplicate}
  <strong>{tr`Mögliche Doppelausgabe · dieselbe Ausgabe kommt mehrfach vor.`}</strong>
{/if}
<p>{tr`Die Zähler zeigen, wie viele Ereignisse Windows angenommen hat. Ob das Zielprogramm sie verwendet, bleibt offen.`}</p>
<div class="tools">
  <button class="btn" onclick={onconflicts}>{tr`Doppelte Eingaben prüfen`}</button>
  {#if inTauri}
    <button class="btn" disabled={saving} aria-expanded={!!report} onclick={() => (report = report ? '' : previewReport(live, summary))}>
      {report ? tr`Vorschau schließen` : tr`Diagnosebericht anzeigen`}
    </button>
  {/if}
</div>
{#if report}
  <p>{tr`Lokale Momentaufnahme ohne Namen, Fenstertitel, Pfade, Seriennummern, Makroinhalte oder Tastenverlauf. Nur dieser Text wird gespeichert.`}</p>
  <pre>{report}</pre>
  <div class="tools">
    <button class="btn" disabled={saving} onclick={save}>{tr`Bericht lokal speichern …`}</button>
    <button class="btn" disabled={saving} onclick={() => (report = previewReport(live, summary))}>{tr`Aktualisieren`}</button>
  </div>
{/if}

<style>
  dl, dd, p, pre {
    margin: 0;
  }
  dl {
    display: grid;
    gap: var(--sp-1);
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
  @container (min-width: 720px) {
    dl {
      grid-template-columns: repeat(4, minmax(0, 1fr));
    }
    .wide {
      grid-column: span 2;
    }
  }
  dl div, pre {
    padding: var(--sp-2);
    border-radius: var(--r-sm);
    background: var(--surface-2);
  }
  dt, p {
    color: var(--text-2);
    font-size: var(--fs-12);
  }
  dd {
    margin-top: var(--sp-1);
  }
  code, pre {
    font-family: var(--font-mono);
    font-size: var(--fs-12);
  }
  pre {
    white-space: pre-wrap;
  }
  strong {
    display: block;
    color: var(--accent-text);
  }
  .error {
    color: var(--danger);
  }
  .tools {
    display: flex;
    flex-wrap: wrap;
    gap: var(--sp-2);
  }
</style>
