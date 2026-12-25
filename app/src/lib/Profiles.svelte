<script lang="ts">
  import { tick } from 'svelte'
  import { api } from './api'
  import { tr } from './i18n'
  import type { ProfileInfo } from './tauri'
  import { fail } from './toasts.svelte'

  let { profiles, current, onopen, onrename, refresh }: {
    profiles: ProfileInfo[]
    current: string | null
    onopen: (id: string) => void
    onrename: () => void
    refresh: () => Promise<void>
  } = $props()
  let query = $state('')
  let favorites = $state(false)
  let editing = $state('')
  let folder = $state('')
  let field = $state<HTMLInputElement>()
  let saving = $state(false)
  let collapsed = $state<string[]>([])
  const folders = $derived([...new Set(profiles.map((p) => p.folder || ''))].sort((a, b) => a.localeCompare(b)))
  const search = $derived(query.trim().toLocaleLowerCase())
  const groups = $derived(folders.map((name) => ({
    name, rows: profiles.filter((p) => (p.folder || '') === name && (!favorites || p.favorite)
      && (!search || [p.name, name].some((text) => text.toLocaleLowerCase().includes(search))))
      .sort((a, b) => Number(!!b.favorite) - Number(!!a.favorite)),
  })).filter((g) => g.rows.length))

  async function organize(p: ProfileInfo, changes: { folder?: string; favorite?: boolean }) {
    if (saving) return
    saving = true
    try {
      await api.organizeProfile(p.id, changes)
      if (changes.folder != null) {
        editing = ''
        collapsed = collapsed.filter((f) => f !== changes.folder)
        query = ''
      }
      await refresh()
    } catch (e) {
      fail(e)
    } finally {
      saving = false
    }
  }

  async function edit(p: ProfileInfo) {
    editing = editing === p.id ? '' : p.id
    folder = p.folder ?? ''
    await tick()
    field?.select()
  }
</script>

<div class="catalog">
  <div class="top">
    <span class="label">{tr`Profile`}</span>
    {#if profiles.length}
      <button class="tool star" aria-pressed={favorites} aria-label={tr`Nur Favoriten`} title={tr`Nur Favoriten`} onclick={() => favorites = !favorites}>★</button>
    {/if}
  </div>
  {#if profiles.length > 1 || query}
    <input type="search" aria-label={tr`Profile suchen`} placeholder={tr`Profile suchen`} bind:value={query} onkeydown={(e) => { if (e.key === 'Escape') query = '' }} />
  {/if}
  {#each groups as group (group.name)}
    {const open = $derived(!group.name || !!search || !collapsed.includes(group.name))}
    {#if group.name}
      <button class="folder" aria-expanded={open} title={group.name} onclick={() => {
        if (search) query = ''
        collapsed = open ? [...collapsed, group.name] : collapsed.filter((x) => x !== group.name)
      }}><span aria-hidden="true">{open ? '▾' : '▸'}</span><span class="name">{group.name}</span><span>{group.rows.length}</span></button>
    {/if}
    {#if open}
      {#each group.rows as p (p.id)}
        <div class={['row', { active: current === p.id }]}>
          <button class="prof" title={p.name} onclick={() => onopen(p.id)} ondblclick={() => current === p.id && onrename()}><span class="name">{p.name}</span></button>
          <button class="tool star" aria-label={tr`${p.name} als Favorit`} aria-pressed={!!p.favorite} title={tr`Favorit`} disabled={saving} onclick={() => organize(p, { favorite: !p.favorite })}>{p.favorite ? '★' : '☆'}</button>
          <button class="tool" aria-label={tr`Ordner für ${p.name}`} aria-expanded={editing === p.id} title={tr`Ordner wählen`} disabled={saving} onclick={() => edit(p)}>
            <svg width="15" height="15" viewBox="0 0 20 20" fill="none" stroke="currentColor" stroke-width="1.5" aria-hidden="true"><path d="M2 5Q2 3 4 3H8L10 6H16Q18 6 18 8V15Q18 17 16 17H4Q2 17 2 15Z" /></svg>
          </button>
        </div>
        {#if editing === p.id}
          <form onsubmit={(e) => { e.preventDefault(); void organize(p, { folder: folder.trim() }) }}>
            <input bind:this={field} bind:value={folder} list="profile-folders" maxlength="64" aria-label={tr`Ordnername`} placeholder={tr`Ohne Ordner`} onkeydown={(e) => { if (e.key === 'Escape') editing = '' }} />
            <small>{tr`Ordner wählen oder neu benennen. Leer lassen zum Entfernen.`}</small>
            <div class="actions">
              <button type="button" class="btn small" onclick={() => editing = ''}>{tr`Abbrechen`}</button>
              <button class="btn small primary" disabled={saving}>{tr`Speichern`}</button>
            </div>
          </form>
        {/if}
      {/each}
    {/if}
  {:else}
    {#if profiles.length}<small>{favorites ? tr`Keine passenden Favoriten` : tr`Keine Treffer`}</small>{/if}
  {/each}
  <datalist id="profile-folders">
    {#each folders.filter(Boolean) as name}<option value={name}></option>{/each}
  </datalist>
</div>

<style>
  .catalog { display: grid; gap: 2px; min-width: 0; grid-template-columns: minmax(0, 1fr); margin-top: 8px; }
  .top, .row, .actions, .folder, .prof, .tool { display: flex; align-items: center; min-width: 0; }
  .top, .actions { justify-content: space-between; }
  .top { min-height: 27px; padding: 0 4px 0 9px; }
  .row { padding-right: 3px; border-radius: var(--r-sm); }
  .tool, .prof, .folder { background: transparent; border: 0; color: var(--text-2); cursor: pointer; border-radius: var(--r-sm); font-size: var(--fs-13); }
  .prof { flex: 1; text-align: left; padding: 8px 0 8px 10px; }
  .folder { font-weight: var(--fw-medium); padding: 5px 8px; gap: 6px; margin-top: 4px; }
  .name { flex: 1; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; text-align: left; }
  .row:hover, .folder:hover, .tool:hover { background: var(--surface-3); }
  .active, form { background: var(--surface-1); box-shadow: var(--shadow-1); }
  .active .prof, .tool:hover { color: var(--text-1); }
  .tool { width: 25px; height: 26px; padding: 0; justify-content: center; color: var(--text-3); }
  .star { font-size: 16px; }
  .star[aria-pressed=true] { color: var(--accent); }
  input { box-sizing: border-box; min-width: 0; width: 100%; padding: 6px 8px; font-size: var(--fs-12); }
  form { display: grid; padding: 8px; gap: 6px; border-radius: var(--r-sm); }
  small { font-size: var(--fs-12); line-height: 1.4; color: var(--text-3); padding: 4px 2px; }
</style>
