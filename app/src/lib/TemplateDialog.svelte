<script lang="ts">
  import { onMount, untrack } from 'svelte'
  import { trap } from './a11y'
  import Icon from './Icon.svelte'
  import { tr } from './i18n'
  import { family } from './live.svelte'
  import { api } from './api'
  import { lang } from './i18n'
  import { invoke } from '@tauri-apps/api/core'
  import { inTauri, type ProfileInfo } from './tauri'
  import { updater } from './updater.svelte'
  import bundled from '../../../library/games.json'
  import { actions, localize, type GameCatalog, recommend, sections, suggestName, templates, type TemplateOptions } from './templates'

  let { options, profiles, oncreate, onfile, onclose }: {
    options: TemplateOptions
    profiles: ProfileInfo[]
    oncreate: (id: string, name: string, revision?: number) => Promise<void>
    onfile: (file: File) => void
    onclose: () => void
  } = $props()

  const library = untrack(() => !!options.library)
  let catalog = $state.raw<GameCatalog>(bundled)
  let checking = $state(library && inTauri)
  let status = $state('')
  let input = $state<HTMLInputElement>()
  const items = $derived(library ? localize(catalog.profiles) : templates())
  let installed = $state.raw<number[]>([])
  let onlyInstalled = $state(false)
  let scheme = $state('')
  let selected = $state(untrack(() => (library && options.appId && catalog.profiles.find((p) => p.details.app_id === options.appId)?.id) || recommend(items, options.suggestedName).id))
  const index = $derived(new Map(catalog.profiles.map((p) => [p.id, p.details])))
  const schemes: Record<string, string> = { fps: tr`Ego-Shooter`, action: tr`Action`, cursor: tr`Mauszeiger`, classic: tr`Klassisch` }
  let query = $state('')
  let customName = $state<string | null>(null)
  let saving = $state(false)
  let error = $state('')
  let table = $state<HTMLDivElement>()

  onMount(() => {
    if (!library || !inTauri) return
    void api.steamGames().then((data) => { installed = data.games.map((game) => game.appId) }).catch(() => {})
    void invoke<GameCatalog>('profile_catalog').then((data) => {
      if (data) catalog = data
    }).catch((e) => { error = String(e) }).finally(() => { checking = false })
  })

  async function refresh() {
    if (checking || saving) return
    checking = true
    error = ''
    status = ''
    try {
      const text = await invoke<string>('fetch_catalog', { auth: updater.auth })
      const data = await invoke<GameCatalog>('cache_catalog', { text })
      status = data.revision === catalog.revision ? tr`Der Katalog ist aktuell.` : tr`Katalog aktualisiert.`
      catalog = data
      customName = null
    } catch (e) {
      error = String(e)
    } finally {
      checking = false
    }
  }

  function scrollBindings(direction: number) {
    table?.scrollBy({ top: direction * Math.max(50, table.clientHeight - 78) })
  }
  const search = $derived(query.trim().toLowerCase())
  const searchLabel = $derived(library ? tr`Spiele durchsuchen` : tr`Vorlagen durchsuchen`)
  const groups = $derived(sections.map(({ id, title }) => ({
    id, title, items: items.filter((t) => {
      if (t.section !== id) return false
      const info = library ? index.get(t.id) : null
      if (info && ((scheme && info.scheme !== scheme) || (onlyInstalled && !installed.includes(info.app_id)))) return false
      const tags = info ? [String(info.app_id || ''), schemes[info.scheme], info.layout, info.device[lang]] : []
      return [title, t.title, t.summary, ...tags, ...t.bindings.map((b) => b.action)].some((s) => s.toLowerCase().includes(search))
    }),
  })).filter((g) => g.items.length))
  const visible = $derived(groups.flatMap((g) => g.items))
  const current = $derived(visible.find((t) => t.id === selected) ?? visible[0])
  const name = $derived(customName ?? suggestName(options.suggestedName?.trim() || current?.title || '', profiles))
  const details = $derived(library && current ? index.get(current.id) : undefined)
  const rows = $derived(current ? actions(current, family()) : [])

  async function create() {
    if (saving || checking || !current || !name.trim()) return
    saving = true
    error = ''
    try {
      await oncreate(current.id, name.trim(), library ? catalog.revision : undefined)
    } catch (e) {
      error = String(e)
    } finally {
      saving = false
    }
  }
</script>

<div class="backdrop" role="presentation" onkeydown={(e) => {
  if (e.key === 'Escape') {
    e.preventDefault()
    e.stopPropagation()
    if (!saving) onclose()
  }
}}>
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="template-title" {@attach trap}>
    <header>
      <h2 id="template-title">{library ? tr`Profilbibliothek` : tr`Profilvorlagen`}</h2>
      <label class="search">
        <Icon name="search" size={16} />
        <input type="search" aria-label={searchLabel} placeholder={searchLabel} bind:value={query} disabled={saving} />
      </label>
      {#if library && inTauri}
        <button class="btn" disabled={saving || checking} onclick={() => input?.click()}>{tr`Profil importieren`}</button>
        <input bind:this={input} hidden type="file" accept=".toml" onchange={(e) => {
          const file = e.currentTarget.files?.[0]
          if (file) onfile(file)
        }} />
        <button class="btn" disabled={saving || checking} onclick={refresh}>{tr`Online aktualisieren`}</button>
      {/if}
    </header>
    {#if library}
      <div class="catalog">
        <b>{tr`Katalog · ${catalog.revision}`}</b>
        {#if checking}
          <span role="status">{tr`Katalog wird geprüft …`}</span>
        {:else if status}
          <span role="status">{status}</span>
        {:else if inTauri}
          <span>{tr`Nur auf Wunsch von GitHub abrufen. Für private Kataloge die GitHub CLI unter Einstellungen → Updates aktivieren.`}</span>
        {:else}
          <span>{tr`Online-Aktualisierung und TOML-Dateien sind in der Desktop-App verfügbar.`}</span>
        {/if}
      </div>
    {/if}
    {#if library}
      <div class="filters">
        <select aria-label={tr`Steuerungsschema`} bind:value={scheme} disabled={saving}>
          <option value="">{tr`Alle Steuerungen`}</option>
          {#each Object.entries(schemes) as [key, title]}<option value={key}>{title}</option>{/each}
        </select>
        {#if inTauri}
          <label><input type="checkbox" bind:checked={onlyInstalled} disabled={saving} />{tr`Auf Steam installiert`}</label>
        {/if}
        <span>{visible.length} / {items.length}</span>
        {#if options.onsubmitProfile && inTauri}
          <button type="button" class="btn small" disabled={checking || saving} onclick={options.onsubmitProfile}>{tr`Profil vorschlagen`}</button>
        {/if}
        {#if options.oncompare}
          <button type="button" class="btn small" disabled={!current || checking || saving} onclick={() => options.oncompare?.(current.id)}>{tr`Mit aktivem Profil vergleichen`}</button>
        {/if}
      </div>
    {/if}
    <div class="content">
      <nav aria-label={library ? tr`Spiele` : tr`Vorlagen`}>
        {#each groups as group (group.id)}
          <h3>{group.title}</h3>
          {#each group.items as item (item.id)}
            <button type="button" class="entry" aria-pressed={current?.id === item.id}
              data-autofocus={current?.id === item.id ? '' : undefined} disabled={saving}
              onclick={() => { selected = item.id; error = '' }}>
              {item.title}{#if library && installed.includes(index.get(item.id)?.app_id ?? -1)} <small> · Steam</small>{/if}
            </button>
          {/each}
        {:else}
          <p role="status">{tr`Keine passende Vorlage.`}</p>
        {/each}
      </nav>
      {#if current}
        <article aria-label={tr`Vorschau`}>
          <div class="summary">
            <div class="preview-title">
              <h2>{current.title}</h2>
              <button type="button" class="btn" aria-label={tr`Belegungen nach oben`} onclick={() => scrollBindings(-1)}>↑</button>
              <button type="button" class="btn" aria-label={tr`Belegungen nach unten`} onclick={() => scrollBindings(1)}>↓</button>
            </div>
            <p>{current.summary}</p>
            {#if details}
              <details>
                <summary>{schemes[details.scheme]} · {details.tested ? tr`Im Spiel geprüft` : tr`Spieltest offen`} · {details.layout}</summary>
                <p>{details.game_version[lang]} · {details.device[lang]}{details.app_id ? ' · Steam ' + details.app_id : ''}</p>
                <p>{details.settings[lang]}</p>
                {#if details.protocol}<p>{details.protocol}</p>{/if}
              </details>
            {:else if current.section !== 'desktop'}
              <p class="hint">{tr`Prüfe die Tastenzuordnung im Spiel. Schalte bei doppelten Eingaben die direkte Controller-Steuerung aus.`}</p>
            {/if}
          </div>
          {#key current.id + catalog.revision}
            <div bind:this={table} class="bindings" role="region" aria-label={tr`Belegungen`}>
              <table>
                <thead><tr><th>{tr`Controller-Taste`}</th><th>{tr`Aktion`}</th><th>{tr`Tastatur und Maus`}</th></tr></thead>
                <tbody>
                  {#each rows as row}
                    <tr><th scope="row">{row.control}</th><td>{row.action}</td><td>{row.output}</td></tr>
                  {/each}
                </tbody>
              </table>
            </div>
          {/key}
        </article>
      {/if}
    </div>
    {#if error}<p role="alert">{error}</p>{/if}
    <form onsubmit={(e) => { e.preventDefault(); void create() }}>
      <div class="name">
        <label for="template-name">{tr`Profilname`}</label>
        <input id="template-name" maxlength="60" required value={name} oninput={(e) => (customName = e.currentTarget.value)}
          disabled={saving || !current} />
        <small>{library ? tr`Das aktive Profil und der Mapping-Schalter bleiben unverändert.` : tr`Du kannst die Kopie später frei bearbeiten.`}</small>
      </div>
      <button type="button" class="btn" disabled={saving} onclick={onclose}>{tr`Abbrechen`}</button>
      <button type="submit" class="btn primary" disabled={saving || checking || !current || !name.trim()}>{library ? tr`Als Kopie speichern` : tr`Als eigenes Profil anlegen`}</button>
    </form>
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 70;
    display: grid;
    place-items: center;
    background: rgb(8 9 12 / 55%);
    backdrop-filter: blur(2px);
  }
  .dialog {
    width: min(880px, 96vw);
    height: min(680px, 94vh);
    display: flex;
    flex-direction: column;
    overflow: hidden;
    background: var(--surface-1);
    color: var(--text-1);
    border-radius: var(--r-lg);
    border: 1px solid var(--border);
    box-shadow: var(--shadow-1);
    font-size: var(--fs-13);
  }
  header, form {
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    justify-content: space-between;
    padding: var(--sp-3) var(--sp-4);
  }
  header { border-bottom: 1px solid var(--border); flex-wrap: wrap; }
  .catalog {
    display: flex;
    gap: var(--sp-3);
    background: var(--surface-2);
    color: var(--text-2);
    padding: var(--sp-2) var(--sp-4);
    font-size: var(--fs-12);
    border-bottom: 1px solid var(--border);
  }
  .filters { display: flex; flex-wrap: wrap; align-items: center; gap: var(--sp-3); padding: 6px var(--sp-4); font-size: var(--fs-12); border-bottom: 1px solid var(--border); }
  .filters label { display: flex; align-items: center; gap: var(--sp-1); }
  .filters button { margin-left: auto; }
  .filters input { width: 15px; height: 15px; padding: 0; }
  .filters select { background: var(--surface-1); color: var(--text-1); padding: 4px; border: 1px solid var(--border); border-radius: var(--r-sm); }
  details { margin-top: 6px; font-size: var(--fs-12); overflow-wrap: anywhere; }
  summary { cursor: pointer; color: var(--accent-text); }
  .summary:has(details) { overflow: auto; max-height: 145px; }
  .catalog b { white-space: nowrap; }
  form { border-top: 1px solid var(--border); }
  .name { display: grid; flex: 1; min-width: 0; gap: var(--sp-1); }
  form input { width: 100%; max-width: 340px; }
  input {
    width: 100%;
    min-width: 0;
    height: 32px;
    padding: 0 10px;
    border-radius: var(--r-sm);
    border: 1px solid var(--border-strong);
    background: var(--surface-2);
    color: var(--text-1);
    font: inherit;
    user-select: text;
  }
  input::placeholder { color: var(--text-3); }
  .search { display: flex; align-items: center; gap: var(--sp-2); color: var(--text-3); }
  h2, h3, p { margin: 0; }
  h2 { font-size: var(--fs-16); }
  h3 {
    margin: var(--sp-3) var(--sp-2) var(--sp-1);
    font-size: var(--fs-12);
    color: var(--text-3);
  }
  h3:first-child { margin-top: var(--sp-1); }
  p { color: var(--text-2); line-height: var(--lh-normal); }
  .hint, small { color: var(--text-3); font-size: var(--fs-12); }
  [role='alert'] { padding: var(--sp-2) var(--sp-4); color: var(--danger); }
  .content {
    display: grid;
    grid-template-columns: minmax(185px, 27%) minmax(0, 1fr);
    grid-template-rows: minmax(0, 1fr);
    min-height: 0;
    flex: 1;
  }
  nav {
    background: var(--surface-2);
    border-right: 1px solid var(--border);
    overflow: auto;
    padding: var(--sp-2);
  }
  .entry {
    display: block;
    text-align: left;
    width: 100%;
    border: none;
    border-radius: var(--r-sm);
    background: transparent;
    font: inherit;
    padding: var(--sp-2);
    cursor: pointer;
    color: var(--text-1);
  }
  .entry:hover { background: var(--surface-3); }
  .entry[aria-pressed='true'] {
    color: var(--accent);
    background: var(--accent-soft);
    font-weight: var(--fw-semibold);
  }
  article { display: flex; flex-direction: column; min-height: 0; }
  .summary { display: grid; gap: var(--sp-2); padding: var(--sp-4); }
  .preview-title { display: flex; align-items: center; gap: var(--sp-1); }
  .preview-title h2 { margin-right: auto; }
  .preview-title button { min-width: 32px; }
  .bindings { min-height: 0; overflow: auto; }
  table { width: 100%; border-spacing: 0; text-align: left; }
  th, td { padding: var(--sp-2) var(--sp-3); border-bottom: 1px solid var(--border); }
  th { font-weight: var(--fw-medium); }
  thead th {
    position: sticky;
    top: 0;
    background: var(--surface-2);
    color: var(--text-2);
    font-size: var(--fs-12);
  }
  td:last-child { color: var(--text-2); }
  @media (max-width: 680px), (max-height: 460px) {
    .dialog { overflow: auto; }
    .content { min-height: 320px; }
    form { flex-wrap: wrap; }
    .name { min-width: 100%; }
    .summary, th, td { padding: var(--sp-2); }
  }
</style>
