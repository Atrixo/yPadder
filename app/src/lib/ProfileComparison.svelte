<script lang="ts">
  import { onMount } from 'svelte'
  import { invoke } from '@tauri-apps/api/core'
  import { tr, lang } from './i18n'
  import { api } from './api'
  import { family } from './live.svelte'
  import type { GameCatalog } from './templates'
  import bundled from '../../../library/games.json'
  import { inTauri, type Comparison, type ComparisonSource, type Change, type ProfileInfo, type ProfileView } from './tauri'
  import { differences, type Diff } from './comparison'
  import ProfileTool from './ProfileTool.svelte'

  let { target, initialCatalogId, profiles, onapply, onclose }: {
    target: ProfileView
    initialCatalogId?: string
    profiles: ProfileInfo[]
    onapply: (target: ProfileView, source: ComparisonSource, fingerprint: string, changes: Change[]) => Promise<void>
    onclose: () => void
  } = $props()

  type Item = { label: string; group: string; source: ComparisonSource }
  let items = $state.raw<Item[]>([])
  let index = $state(0)
  let preview = $state.raw<Comparison | null>(null)
  let selected = $state.raw<Set<string>>(new Set())
  const id = (row: Diff) => JSON.stringify(row.change)
  let saving = $state(false)
  let loading = $state(true)
  let error = $state('')
  let issue = $state('')
  let request = 0
  const fam = $derived(family())
  const groups = $derived(preview ? differences(target, preview.profile, fam) : [])
  const rows = $derived(groups.flatMap((group) => group.rows))
  const categories = [tr`Profile`, tr`Sicherungen`, tr`Profilbibliothek`]

  onMount(async () => {
    const list: Item[] = profiles.filter((p) => p.id !== target.id)
      .map((p) => ({ label: p.folder ? p.folder + ' / ' + p.name : p.name, group: categories[0], source: { kind: 'profile', id: p.id } }))
    try {
      const backups = await api.listBackups()
      for (const b of backups) {
        if (!b.name) continue
        list.push({ group: categories[1], label: b.name + ' · ' + new Date(b.stamp).toLocaleString(lang),
          source: { kind: 'backup', id: b.id, stamp: b.stamp } })
      }
    } catch (e) { issue = String(e) }
    try {
      const catalog = inTauri ? await invoke<GameCatalog>('profile_catalog') : bundled
      for (const item of catalog.profiles) {
        list.push({ group: categories[2], label: item.title[lang], source: { kind: 'catalog', id: item.id, revision: catalog.revision } })
      }
    } catch (e) { issue = String(e) }
    items = list
    const chosen = initialCatalogId ? items.findIndex((i) => i.source.kind === 'catalog' && i.source.id === initialCatalogId) : 0
    if (chosen < 0) {
      loading = false
      index = -1
      error = tr`Bitte öffne die Profilbibliothek erneut.`
    } else await load(chosen)
  })

  async function load(next: number) {
    const sequence = ++request
    index = next
    selected = new Set()
    preview = null
    error = ''
    loading = true
    try {
      if (!items[next]) return
      const result = await api.previewComparison(items[next].source)
      if (sequence === request) preview = result
    } catch (e) {
      if (sequence === request) error = String(e)
    } finally {
      if (sequence === request) loading = false
    }
  }

  async function apply() {
    if (!preview || !selected.size || saving) return
    saving = true
    error = ''
    try {
      await onapply(target, items[index].source, preview.fingerprint, rows.filter((row) => selected.has(id(row))).map((row) => row.change))
      onclose()
    } catch (e) {
      error = String(e)
    } finally {
      saving = false
    }
  }
</script>

<ProfileTool title={tr`Profile vergleichen`} {onclose} busy={saving}>
  <div class="controls">
    <label for="comparison-source">{tr`Vergleichen mit`}</label>
    <select id="comparison-source" data-autofocus value={index} disabled={!items.length || saving} onchange={(e) => load(Number(e.currentTarget.value))}>
      {#each categories as group}
        <optgroup label={group}>
          {#each items as item, i}
            {#if item.group === group}<option value={i}>{item.label}</option>{/if}
          {/each}
        </optgroup>
      {/each}
    </select>
    <button class="btn small" disabled={saving || !rows.length}
      onclick={() => selected = selected.size === rows.length ? new Set() : new Set(rows.map(id))}>
      {selected.size && selected.size === rows.length ? tr`Auswahl aufheben` : tr`Alle auswählen`}
    </button>
  </div>
  {#if issue}<p role="alert">{issue}</p>{/if}
  {#if error}<p role="alert">{error}</p>{/if}
  <div class="scroll">
    {#if loading}<p role="status">{tr`Profil wird geprüft …`}</p>
    {:else if preview}
      <div class="columns header"><b>{tr`Änderung`}</b><b>{target.name}</b><b>{items[index].label}</b></div>
      {#each groups as group}
        <h3>{group.title}</h3>
        {#each group.rows as row}
          {const active = $derived(selected.has(id(row)))}
          <label class={['columns row', { active }]}>
            <span><input type="checkbox" checked={active} disabled={saving}
              onchange={() => {
                const next = new Set(selected)
                if (active) next.delete(id(row))
                else next.add(id(row))
                selected = next
              }} />{row.label}</span>
            <span>{row.before || '—'}</span>
            <span>{row.after || '—'}</span>
          </label>
        {/each}
      {:else}
        <p>{tr`Keine Unterschiede in den Belegungen oder Einstellungen.`}</p>
      {/each}
    {/if}
  </div>
  <footer>
    <small>{tr`Ebenen, Makros und Schritte werden nach Position verglichen. Alle ausgewählten Änderungen lassen sich zusammen rückgängig machen.`}</small>
    <button class="btn primary" onclick={apply} disabled={!selected.size || saving}>{tr`Auswahl übernehmen (${selected.size})`}</button>
  </footer>
</ProfileTool>

<style>
  .controls, footer { padding: 12px 16px; display: flex; gap: 12px; align-items: center; }
  select { flex: 1; min-width: 0; font: inherit; background: var(--surface-2); color: var(--text-1); border: 1px solid var(--border-strong); border-radius: var(--r-sm); padding: 6px; }
  .scroll { flex: 1; overflow: auto; min-height: 0; border-block: 1px solid var(--border); scroll-padding: 50px; }
  .columns { display: grid; grid-template-columns: minmax(0, 1fr) repeat(2, minmax(0, 1.25fr)); padding: 9px 16px; gap: 14px; white-space: pre-wrap; overflow-wrap: anywhere; }
  .header { position: sticky; top: 0; background: var(--surface-1); border-bottom: 1px solid var(--border); }
  h3 { margin: 0; padding: 7px 16px; background: var(--surface-2); font-size: var(--fs-12); color: var(--text-2); overflow-wrap: anywhere; }
  .row { cursor: pointer; border-bottom: 1px solid var(--border); }
  .row:hover, .active { background: var(--surface-3); }
  .row span:first-child { display: flex; align-items: start; gap: 8px; }
  input { accent-color: var(--accent); margin: 2px 0 0; }
  .active span:last-child { color: var(--accent); }
  footer { justify-content: space-between; }
  button { flex-shrink: 0; }
  small { font-size: var(--fs-12); color: var(--text-2); }
  p { margin: 12px 16px; }
  [role=alert] { color: var(--danger); }
</style>
