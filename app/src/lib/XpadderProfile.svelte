<script lang="ts">
  import { onMount, untrack } from 'svelte'
  import { trap } from './a11y'
  import { api } from './api'
  import { tr } from './i18n'
  import type { ProfileView, XpadderSummary } from './tauri'
  import { toast } from './toasts.svelte'

  let { source, onimport, onclose }: {
    source: File | ProfileView
    onimport: (bytes: number[], name: string, set: number) => Promise<void>
    onclose: () => void
  } = $props()

  const file = $derived(source instanceof File ? source : null)
  const expected = $derived(source instanceof File ? null : { id: source.id, revision: source.revision })
  let name = $state(untrack(() => source.name.replace(/\.xpadderprofile$/i, '').slice(0, 60)))
  let bytes: number[] = []
  let summary = $state.raw<XpadderSummary>()
  let set = $state(1)
  let error = $state('')
  let loading = $state(true)
  let busy = $state(false)

  async function preview() {
    loading = true
    error = ''
    try {
      if (file) {
        if (file.size > 2 * 1024 * 1024) throw new Error(tr`Das Profil ist größer als 2 MB`)
        if (!bytes.length) bytes = Array.from(new Uint8Array(await file.arrayBuffer()))
        summary = await api.previewXpadderProfile(bytes, set)
      } else if (expected) summary = await api.previewXpadderExport(expected)
    } catch (e) {
      summary = undefined
      error = String(e)
    } finally {
      loading = false
    }
  }

  onMount(() => { void preview() })

  async function save(original = false) {
    if (busy || loading || !summary) return
    busy = true
    error = ''
    try {
      if (expected) {
        if (!await api.exportXpadderProfile(expected, original)) return
        toast(tr`Xpadder-Profil gespeichert`)
      } else await onimport(bytes, name.trim(), set)
      onclose()
    } catch (e) {
      error = String(e)
    } finally {
      busy = false
    }
  }
</script>

<div class="backdrop" role="presentation" onkeydown={(e) => {
  if (e.key === 'Escape' && !busy) onclose()
}}>
  <div role="dialog" aria-modal="true" aria-labelledby="xp-title" {@attach trap}>
    <header>
      <h2 id="xp-title">{file ? tr`Xpadder-Profil importieren` : tr`Xpadder-Profil exportieren`}</h2>
      <p>{file ? file.name : source.name + '.xpadderprofile'}</p>
    </header>
    {#if summary}
      {#if file}
        <div class="fields">
          <label>{tr`Profilname`}<input maxlength="60" bind:value={name} disabled={busy} /></label>
          <label>{tr`Set für die Basis`}
            <select value={set} disabled={loading || busy} onchange={(e) => {
              set = Number(e.currentTarget.value)
              void preview()
            }}>
              {#each [...summary.sets].sort((a,b) => a.number-b.number) as s}
                <option value={s.number}>Set {s.number} {s.name}</option>
              {/each}
            </select>
          </label>
        </div>
        <p>{tr`Alle Sets werden als Ebenen übernommen. Das Original bleibt im Profilarchiv.`}</p>
      {/if}
      <div class="sets">
        {#each summary.sets as s}
          <details>
            <summary><b>Set {s.number} {s.name}</b> <span>{tr`Belegungen · ${s.count}`}</span></summary>
            {#if s.entries.length}
              <ul aria-label={tr`Xpadder-Belegungen`}>
                {#each s.entries as entry}<li>{entry}</li>{/each}
              </ul>
            {:else}<p>{tr`Keine Belegungen`}</p>{/if}
          </details>
        {/each}
      </div>
      <section>
        <h3>{tr`Kompatibilitätsbericht`}{summary.notes.length ? ' · ' + summary.notes.length : ''}</h3>
        {#if summary.notes.length}
          <ul>{#each summary.notes as note}<li>{note}</li>{/each}</ul>
        {:else}
          <p>{tr`Keine Einschränkungen erkannt.`}</p>
        {/if}
      </section>
      {#if summary.original}<p>{tr`Die Originaldatei enthält keine nachträglichen Änderungen.`}</p>{/if}
    {/if}
    {#if loading}<p role="status">{tr`Profil wird geprüft …`}</p>{/if}
    {#if error}<p role="alert">{error}</p>{/if}
    <footer>
      <button class="btn" disabled={busy} onclick={onclose}>{tr`Abbrechen`}</button>
      {#if summary}
        {#if summary.original}<button class="btn" disabled={busy} onclick={() => save(true)}>{tr`Original speichern`}</button>{/if}
        <button class="btn primary" disabled={busy || loading || (!!file && !name.trim())} onclick={() => save()}>
          {file ? tr`Als neues Profil importieren` : tr`Aktuelle Belegung speichern`}
        </button>
      {/if}
    </footer>
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 65;
    display: grid;
    place-items: center;
    background: rgb(8 9 12 / 55%);
    backdrop-filter: blur(2px);
  }
  [role='dialog'] {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--sp-3);
    width: min(590px, 95vw);
    max-height: 94vh;
    overflow: auto;
    padding: var(--sp-4);
    border: 1px solid var(--border);
    border-radius: var(--r-lg);
    background: var(--surface-1);
    box-shadow: var(--shadow-1);
    font-size: var(--fs-13);
    overflow-wrap: anywhere;
  }
  h2, h3, p, ul { margin: 0; }
  h2 { font-size: var(--fs-16); }
  h3 { font-size: inherit; margin-bottom: var(--sp-1); }
  p, label { font-size: var(--fs-12); color: var(--text-2); }
  label { display: grid; gap: var(--sp-1); }
  select, input { width: 100%; min-width: 0; }
  .fields, .sets {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(min(150px, 100%), 1fr));
    gap: var(--sp-2);
  }
  .sets { align-items: start; }
  details[open] { grid-column: 1 / -1; }
  details ul { font-size: var(--fs-12); margin-top: var(--sp-2); }
  summary { cursor: pointer; }
  summary span { display: block; color: var(--text-2); font-size: var(--fs-12); }
  details { padding: var(--sp-2); border-radius: var(--r-md); background: var(--surface-2); }
  ul { padding-left: var(--sp-4); max-height: 24vh; overflow: auto; line-height: 1.6; }
  footer { display: flex; flex-wrap: wrap; justify-content: flex-end; gap: var(--sp-2); }
  [role='alert'] { color: var(--danger); }
</style>
