<script lang="ts">
  import { checkNow, changeChecks, install, updater } from './updater.svelte'
  import { tr } from './i18n'
  import { inTauri } from './tauri'

  let { version }: { version: string } = $props()
  let advanced = $state(false)
</script>

<section>
  <h3>{tr`Updates`} · yPadder {version}</h3>
  {#if inTauri}
    <label>
      <input type="checkbox" checked={updater.auto} disabled={updater.busy} onchange={(e) => { changeChecks(e.currentTarget.checked, updater.auth); e.currentTarget.checked = updater.auto }} />
      {tr`Beim Start und alle 24 Stunden auf GitHub nach Updates suchen`}
    </label>
    <small>{tr`Die Prüfung ist freiwillig. An GitHub werden keine Profile oder Controllerdaten gesendet. Die Installation beginnt erst nach deiner Bestätigung.`}</small>
    <button class="advanced" aria-expanded={advanced} onclick={() => (advanced = !advanced)}>
      <span aria-hidden="true">{advanced ? '▾' : '▸'}</span>
      {tr`Erweitert`}{updater.auth ? ' · ' + tr`GitHub CLI aktiv` : ''}
    </button>
    {#if advanced}
      <label>
        <input type="checkbox" checked={updater.auth} disabled={updater.busy} onchange={(e) => { changeChecks(updater.auto, e.currentTarget.checked); e.currentTarget.checked = updater.auth }} />
        {tr`Für private Releases die angemeldete GitHub CLI verwenden`}
      </label>
      <small>{tr`Gilt auch für die Profilbibliothek. Für öffentliche Downloads ist keine Anmeldung nötig.`}</small>
    {/if}
    {#if updater.error}
      <p role="alert">{updater.error}</p>
    {:else if updater.installed}
      <p role="status">{tr`Update installiert. Beende yPadder und starte es erneut.`}</p>
    {:else if updater.busy}
      <p role="status">{updater.installing ? tr`Paket wird geladen und geprüft …` : tr`Suche nach Updates …`}</p>
    {:else if updater.offer}
      <p role="status">{tr`Version ${updater.offer.version} verfügbar`} · {(updater.offer.size / 1048576).toFixed(1)} MB</p>
      {#if updater.offer.notes}
        <article>
          <h4>{tr`Versionshinweise (Englisch)`}</h4>
          <p lang="en" dir="ltr">{updater.offer.notes}</p>
        </article>
      {/if}
    {:else if updater.checked}
      <p role="status">{tr`Du verwendest die aktuelle Version.`}</p>
    {/if}
    <div>
      <button class="btn" disabled={updater.busy || updater.installed} onclick={() => checkNow(false)}>{tr`Jetzt prüfen`}</button>
      {#if updater.offer && !updater.installed}
        <button class="btn primary" disabled={updater.busy} onclick={install}>{tr`Update installieren`}</button>
      {/if}
    </div>
  {:else}
    <small>{tr`Updates sind nur in der Windows-App verfügbar.`}</small>
  {/if}
</section>

<style>
  section { display: grid; gap: var(--sp-3); padding-top: var(--sp-4); border-top: 1px solid var(--border); }
  h3, p { margin: 0; }
  h3 { font-size: var(--fs-14); }
  div, label { display: flex; align-items: center; flex-wrap: wrap; gap: var(--sp-2); }
  label, p { font-size: var(--fs-13); }
  small { font-size: var(--fs-12); color: var(--text-2); }
  .advanced { justify-self: start; padding: 2px 0; border: 0; background: transparent; color: var(--accent-text); cursor: pointer; font-size: var(--fs-13); }
  article { padding: var(--sp-3); background: var(--surface-2); border-radius: var(--r-md); }
  h4 { margin: 0 0 var(--sp-2); font-size: var(--fs-13); }
  article p { max-height: 12em; overflow: auto; overflow-wrap: anywhere; white-space: pre-wrap; user-select: text; color: var(--text-2); }
  [role="alert"] { color: var(--danger); }
</style>
