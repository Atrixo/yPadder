<script lang="ts">
  import { onMount } from 'svelte'
  import { trap } from './a11y'
  import { api } from './api'
  import { tr } from './i18n'
  import SteamArt from './SteamArt.svelte'
  import catalog from '../../../library/games.json'
  import type { ProfileInfo, SteamGame, SteamLibrary } from './tauri'
  import type { TemplateOptions } from './templates'

  let { profiles, locked, ontemplate, onclose }: {
    profiles: ProfileInfo[]
    locked: boolean
    ontemplate: (options: TemplateOptions) => void
    onclose: () => void
  } = $props()

  let library = $state<SteamLibrary | null>(null)
  let loading = $state(true)
  let saving = $state(false)
  let error = $state('')
  let status = $state('')
  let query = $state('')
  let linked = $state(false)
  let revision = $state(0)

  const matches = $derived((library?.games ?? []).filter((game) =>
    (!linked || game.profile) && (game.name.toLowerCase().includes(query.trim().toLowerCase()) ||
      String(game.appId).includes(query.trim()))))

  async function refresh() {
    loading = true
    error = ''
    status = ''
    try {
      library = await api.steamGames()
      revision++
    } catch (e) {
      error = String(e)
    } finally {
      loading = false
    }
  }

  async function assign(game: SteamGame, id: string | null) {
    saving = true
    error = ''
    status = ''
    try {
      await api.assignSteam(game.appId, id)
      game.profile = id
      status = id ? tr`Profil für ${game.name} gespeichert` : tr`Zuordnung für ${game.name} entfernt`
    } catch (e) {
      error = String(e)
    } finally {
      saving = false
    }
  }

  async function start(game: SteamGame) {
    error = ''
    status = ''
    saving = true
    try {
      await api.startSteam(game.appId)
      status = tr`Start an Steam übergeben`
    } catch (e) {
      error = String(e)
    } finally {
      saving = false
    }
  }

  onMount(() => { void refresh() })
</script>

<div class="scrim" role="presentation" onclick={(e) => e.target === e.currentTarget && onclose()} onkeydown={(e) => e.key === 'Escape' && onclose()}>
  <div class="library" role="dialog" aria-modal="true" aria-label={tr`Steam-Spiele`} {@attach trap}>
    <header>
      <h2>{tr`Steam-Spiele`}</h2>
      <button class="btn small" disabled={saving || loading} onclick={refresh}>{tr`Aktualisieren`}</button>
      <button class="btn small" onclick={onclose}>{tr`Schließen`}</button>
    </header>
    <div class="filters">
      <input type="search" data-autofocus aria-label={tr`Spiel oder App-ID suchen`} placeholder={tr`Spiel oder App-ID suchen`} bind:value={query} />
      <label><input type="checkbox" bind:checked={linked} />{tr`Nur mit Profil`}</label>
      <span>{matches.length} / {library?.games.length ?? 0}</span>
    </div>
    <div class="notes">
      {#if library && !library.automatic}
        <p class="warning">{tr`Aktiviere Auto-Profile in den Einstellungen für den automatischen Wechsel.`}</p>
      {:else if locked}
        <p class="warning">{tr`Gerade pausiert (Profil fixiert)`}</p>
      {:else if library?.multiplayer}
        <p class="warning">{tr`Im Mehrspielermodus bleiben die festen Geräteprofile aktiv.`}</p>
      {:else}
        <p>{tr`Das Profil wechselt, wenn das Spielfenster aktiv ist. Passende Programmregeln haben Vorrang.`}</p>
      {/if}
      {#each library?.warnings ?? [] as warning}
        <p class="warning">{warning}</p>
      {/each}
      {#if error}<p role="alert">{error}</p>{/if}
    </div>
    <div class="results" aria-busy={loading}>
      {#if loading}
        <p>{tr`Steam-Bibliotheken werden gelesen …`}</p>
      {:else if !library?.games.length}
        <p>{tr`Keine installierten Steam-Spiele gefunden.`}</p>
      {:else if !matches.length}
        <p>{tr`Kein Spiel entspricht dem Filter.`}</p>
      {:else}
        {#key revision}
          {#each matches as game (game.appId)}
            <article aria-label={game.name}>
              <SteamArt {game} />
              <div class="details">
                <strong title={game.name}>{game.name}</strong>
                <small>App-ID · {game.appId}</small>
                <select aria-label={tr`Profil für ${game.name}`} value={game.profile ?? ''} disabled={saving}
                  onchange={(e) => {
                    const value = e.currentTarget.value
                    e.currentTarget.value = game.profile ?? ''
                    void assign(game, value || null)
                  }}>
                  <option value="">{tr`Nicht zugeordnet`}</option>
                  {#if game.profile && !profiles.some((p) => p.id === game.profile)}
                    <option value={game.profile} disabled>{tr`Profil fehlt`}</option>
                  {/if}
                  {#each profiles as p (p.id)}
                    <option value={p.id}>{p.name}</option>
                  {/each}
                </select>
                <button class="link" disabled={saving}
                  onclick={() => ontemplate({ suggestedName: game.name, oncreated: (id) => void assign(game, id) })}>
                  {tr`Profil aus Vorlage`}
                </button>
                {#if catalog.profiles.some((p) => p.details.app_id === game.appId)}
                  <button class="btn small" disabled={saving} onclick={() => ontemplate({ library: true, appId: game.appId, suggestedName: game.name, oncreated: (id) => void assign(game, id) })}>
                    {tr`Passendes Spielprofil`}
                  </button>
                {/if}
                <button class="btn small" disabled={saving} onclick={() => start(game)}>{tr`Über Steam starten`}</button>
              </div>
            </article>
          {/each}
        {/key}
      {/if}
    </div>
    <small role="status">{status || tr`Cover und Symbole stammen aus dem lokalen Steam-Cache.`}</small>
  </div>
</div>

<style>
  .scrim { z-index: 40; }
  .library {
    width: min(1060px, 92vw);
    height: min(820px, 90vh);
    display: grid;
    grid-template-rows: auto auto auto 1fr auto;
    gap: 14px;
    padding: 20px;
    background: var(--surface-1);
    border: 1px solid var(--border-strong);
    border-radius: 16px;
    box-shadow: 0 14px 50px #0004;
    font-size: var(--fs-13);
    color: var(--text-2);
  }
  header, .filters, label { display: flex; align-items: center; gap: 10px; }
  h2 { margin: 0 auto 0 0; font-size: 18px; color: var(--text-1); }
  .filters span { min-width: 62px; text-align: end; font-variant-numeric: tabular-nums; }
  input[type='search'], select {
    height: 34px;
    flex: 1;
    color: var(--text-1);
    font: inherit;
    min-width: 0;
    padding: 0 8px;
    background: var(--surface-1);
    border: 1px solid var(--border-strong);
    border-radius: var(--r-sm);
  }
  label { cursor: pointer; gap: 6px; }
  input { accent-color: var(--accent); }
  p { margin: 0; }
  .warning { color: var(--warning); }
  [role="alert"] { color: var(--danger); }
  .results {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(166px, 1fr));
    gap: 14px;
    overflow-y: auto;
    padding: 2px 6px 6px 2px;
    align-content: start;
  }
  .results > p { grid-column: 1/-1; margin: 24px auto; }
  article {
    min-width: 0;
    border-radius: var(--r-md);
    border: 1px solid var(--border);
    background: var(--surface-2);
    overflow: hidden;
  }
  .details { display: grid; gap: 8px; padding: 10px; }
  strong { color: var(--text-1); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  select { width: 100%; }
  small { font-size: var(--fs-12); color: var(--text-3); }
</style>
