<script lang="ts">
  import { onMount, tick } from 'svelte'
  import { api } from './api'
  import { setOutputEnabled } from './virtual.svelte'
  import { trap } from './a11y'
  import { startCouchNavigation } from './couch'
  import CouchCover from './CouchCover.svelte'
  import { deviceLabel, powerLabel } from './devices'
  import { tr } from './i18n'
  import { badgeName } from './labels'
  import { family, live } from './live.svelte'
  import { show } from './padnav.svelte'
  import type { ProfileInfo, ProfileView, SteamGame } from './tauri'

  let { profiles, profile, enabled, locked, onprofile, onenabled, refresh, onclose }: {
    profiles: ProfileInfo[]
    profile: ProfileView | null
    enabled: boolean
    locked: boolean
    onprofile: (p: ProfileView) => void
    onenabled: (value: boolean) => void
    refresh: () => Promise<void>
    onclose: (templates?: boolean) => Promise<void>
  } = $props()

  let root: HTMLElement
  const sections = [tr`Spiele`, tr`Profile`, tr`Favoriten`]
  let tab = $state(0)
  let games = $state<SteamGame[]>([])
  let loading = $state(true)
  let warning = $state('')
  let automatic = $state(false)
  let busy = $state(false)
  let error = $state('')
  let notice = $state('')
  let gameId = $state<number | null>(null)
  let profileId = $state<string | null>(null)
  let assigning = $state(false)
  const game = $derived(games.find((g) => g.appId === gameId))
  const detail = $derived(profiles.find((p) => p.id === profileId))
  const list = $derived(tab === 2 ? profiles.filter((p) => p.favorite) : profiles)
  const device = $derived(live.devices.find((d) => d.active))
  const control = (key: string) => badgeName('button.' + key, family())
  const name = (id: string | null) => profiles.find((p) => p.id === id)?.name ?? tr`Kein Profil zugeordnet`
  const selection = $derived(live.multiplayer ? tr`Mehrspieler` : profile?.name ?? tr`Kein aktives Profil`)
  const pad = $derived(device ? deviceLabel(device, live.devices) : live.device ?? tr`Kein Controller verbunden`)

  async function load() {
    loading = true
    warning = ''
    try {
      const library = await api.steamGames()
      games = library.games
      automatic = library.automatic
      warning = library.warnings.join(' · ')
    } catch (e) {
      warning = String(e)
    } finally {
      loading = false
    }
  }

  function focus(selector: string) {
    void tick().then(() => show(root?.querySelector<HTMLButtonElement>(selector) ?? null))
  }

  function change(index: number) {
    if (busy) return
    assigning = false
    gameId = profileId = null
    tab = (index + sections.length) % sections.length
    notice = error = ''
    focus('[aria-current="page"]')
  }

  function open(id: number | string) {
    if (typeof id === 'number') gameId = id
    else profileId = id
    error = notice = ''
    focus('[data-first]')
  }

  function home() {
    const selector = gameId != null ? '[data-game="' + gameId + '"]' : '[data-profile="' + CSS.escape(profileId ?? '') + '"]'
    gameId = profileId = null
    assigning = false
    void tick().then(() => {
      show(root?.querySelector<HTMLButtonElement>(selector) ?? root?.querySelector<HTMLButtonElement>('[aria-current="page"]') ?? null)
    })
  }

  async function close(templates = false) {
    try {
      await onclose(templates)
    } catch (e) {
      error = String(e)
    }
  }

  function back() {
    if (assigning) {
      assigning = false
      focus('[data-assign]')
    } else if (game || detail) home()
    else void close()
  }

  async function run(action: () => Promise<void>) {
    if (busy) return
    busy = true
    notice = error = ''
    try {
      await action()
    } catch (e) {
      error = String(e)
    } finally {
      busy = false
    }
  }

  function mapping() {
    void run(async () => {
      const status = await setOutputEnabled(!enabled)
      onenabled(status.enabled)
      if (status.enabled) notice = tr`Mapping wirkt, sobald du zum Spiel wechselst.`
    })
  }

  function activate(id: string) {
    void run(async () => {
      const p = await api.openProfile(id)
      if (p.id !== id) throw new Error(tr`Das Profil hat sich geändert. Bitte versuche es erneut.`)
      onprofile(p)
      notice = tr`„${p.name}“ ist jetzt aktiv.`
      home()
    })
  }

  function favorite(p: ProfileInfo | undefined) {
    if (!p) return
    const focused = document.activeElement
    void run(async () => {
      await api.organizeProfile(p.id, { favorite: !p.favorite })
      await refresh()
      notice = p.favorite ? tr`Aus Favoriten entfernt` : tr`Zu Favoriten hinzugefügt`
      if (focused && !root.contains(focused)) focus('[aria-current="page"]')
    })
  }

  function shortcut() {
    if (game) return
    const id = document.activeElement?.getAttribute('data-profile')
    favorite(detail ?? profiles.find((p) => p.id === id))
  }

  function assign(entry: SteamGame, id: string | null) {
    void run(async () => {
      await api.assignSteam(entry.appId, id)
      entry.profile = id
      notice = id ? tr`Profil zugeordnet` : tr`Zuordnung entfernt`
      assigning = false
      focus('[data-assign]')
    })
  }

  function launch(entry: SteamGame) {
    void run(async () => {
      await api.startSteam(entry.appId)
      notice = tr`Start an Steam übergeben.`
    })
  }

  onMount(() => {
    void load()
    focus('[aria-current="page"]')
    return startCouchNavigation(root, back, (step) => change(tab + step), shortcut)
  })
</script>

<div bind:this={root} class="couch" role="dialog" aria-modal="true" aria-label={tr`Couch-Modus`} {@attach trap}>
  <header>
    <div class="brand">
      <svg viewBox="0 0 42 42" width="1.55em" height="1.55em" aria-hidden="true">
        <rect width="42" height="42" rx="12" fill="#7764ff" />
        <path d="M14 14L21 23L28 14M21 23V32" stroke="#cbc5ff" stroke-width="3" fill="none" stroke-linecap="round" />
        <path d="M9 14H19M14 9V19M17 28H25" stroke="white" stroke-width="4" stroke-linecap="round" />
        <circle cx="28" cy="14" r="4.3" fill="#65edff" />
      </svg>
      yPadder
    </div>
    <span class={['device', { connected: !!live.device }]}><span title={pad}>{pad}</span>{device?.battery ? ' · ' + powerLabel(device) : ''}</span>
    <button class="leave" onclick={() => close()}>{tr`Couch-Modus verlassen`} <kbd>Esc</kbd></button>
  </header>

  <div class="summary">
    <div class="current">
      <small>{live.multiplayer ? tr`Profile pro Controller` : tr`Aktives Profil`}</small>
      <strong title={selection}>{selection}</strong>
    </div>
    <button class="switch" role="switch" aria-label={tr`Mapping`} aria-checked={enabled} disabled={!enabled && !profile && !live.multiplayer} onclick={mapping}>
      {enabled ? tr`Mapping aktiv` : tr`Mapping aus`} <span></span>
    </button>
  </div>

  {#if game || detail}
    {const title = $derived(game?.name ?? detail?.name ?? '')}
    <div class="details">
      <div class={['portrait', { profile: !!detail }]}>
        <CouchCover name={title} {game} />
      </div>
      <div class="actions">
        <small>{game ? 'Steam' : detail?.folder || tr`Profil`}</small>
        <h1>{title}</h1>
        {#if game}
          {#if assigning}
            <p>{tr`Profil für dieses Spiel wählen`}</p>
            {#each profiles as p (p.id)}
              <button data-choice aria-pressed={game.profile === p.id} onclick={() => game && assign(game, p.id)}>
                {p.favorite ? '★ ' : ''}{p.name}{game.profile === p.id ? ' ✓' : ''}
              </button>
            {:else}
              <button data-choice onclick={() => close(true)}>{tr`Profil aus Vorlage erstellen`}</button>
            {/each}
            {#if game.profile}
              <button onclick={() => game && assign(game, null)}>{tr`Zuordnung aufheben`}</button>
            {/if}
          {:else}
            <p>{name(game.profile)}</p>
            {#if game.profile && (locked || !automatic || live.multiplayer)}
              <p class="attention">{tr`Automatischer Profilwechsel ist aus, pausiert oder durch Mehrspieler ersetzt.`}</p>
            {/if}
            <button data-first class="primary" onclick={() => game && launch(game)}>{tr`Über Steam starten`}</button>
            <button data-assign onclick={() => { assigning = true; focus('[data-choice]') }}>{tr`Profil zuordnen`}</button>
          {/if}
        {:else if detail}
          {#if live.multiplayer}
            <p>{tr`Mehrspieler aktiv · Die Zuordnung pro Controller steht unter Einstellungen → Allgemein.`}</p>
          {:else}
            <button data-first class="primary" onclick={() => detail && activate(detail.id)}>{tr`Profil aktivieren`}</button>
          {/if}
          <button data-first={live.multiplayer ? '' : undefined} aria-pressed={!!detail.favorite} onclick={() => favorite(detail)}>
            {detail.favorite ? tr`Aus Favoriten entfernen` : tr`Als Favorit markieren`}
          </button>
        {/if}
        <button class="muted" onclick={back}>← {tr`Zurück`}</button>
      </div>
    </div>
  {:else}
    <div class="library">
      <nav aria-label={tr`Bibliothek`}>
        {#each sections as section, i}
          <button aria-current={tab === i ? 'page' : undefined} onclick={() => change(i)}>
            {section} <span>{i === 0 ? games.length : i === 1 ? profiles.length : profiles.filter((p) => p.favorite).length}</span>
          </button>
        {/each}
        {#if tab === 0}
          <button class="utility" disabled={loading} onclick={load}>↻ {tr`Aktualisieren`}</button>
        {:else if tab === 1}
          <button class="utility" onclick={() => close(true)}>＋ {tr`Vorlagen`}</button>
        {/if}
      </nav>
      <div class="shelf">
        {#if tab === 0 && warning}<p class="attention">{warning}</p>{/if}
        {#key tab}
          <div class={['tiles', { games: tab === 0 }]}>
            {#if tab === 0}
              {#each games as entry (entry.appId)}
                <button class="tile" data-game={entry.appId} onclick={() => open(entry.appId)}>
                  <span class="cover"><CouchCover name={entry.name} game={entry} /></span>
                  <span class="copy"><strong>{entry.name}</strong><span>{entry.profile ? name(entry.profile) : 'Steam'}</span></span>
                </button>
              {:else}
                <p class="empty">{loading ? tr`Spiele werden geladen …` : tr`Keine Steam-Spiele gefunden. Wähle ein Profil oder aktualisiere die Bibliothek.`}</p>
              {/each}
            {:else}
              {#each list as p (p.id)}
                <button class="tile" data-profile={p.id} onclick={() => open(p.id)}>
                  <span class="cover">
                    <CouchCover name={p.name} />
                    {#if p.favorite}<b class="star" aria-label={tr`Favorit`}>★</b>{/if}
                  </span>
                  <span class="copy">
                    <strong>{p.name}</strong>
                    {#if profile?.id === p.id && !live.multiplayer}
                      <span class="active">● {tr`Aktives Profil`}</span>
                    {:else}
                      <span>{p.folder || tr`Profil`}</span>
                    {/if}
                  </span>
                </button>
              {:else}
                <p class="empty">{tab === 2 ? tr`Markiere unter „Profile“ ein Profil als Favorit.` : tr`Erstelle dein erstes Profil aus einer Vorlage.`}</p>
              {/each}
            {/if}
          </div>
        {/key}
      </div>
    </div>
  {/if}

  {#if error || notice}
    <div class="notice" role={error ? 'alert' : 'status'}>{error || notice}</div>
  {/if}
  <footer>
    <span><kbd>{live.device ? control('south') : 'Enter'}</kbd>{tr`Auswählen`}</span>
    <span><kbd>{live.device ? control('east') : 'Esc'}</kbd>{tr`Zurück`}</span>
    <span><kbd>{live.device ? control('left_shoulder') + ' / ' + control('right_shoulder') : 'PgUp / PgDn'}</kbd>{tr`Bereich wechseln`}</span>
    {#if !game && tab !== 0}<span><kbd>{live.device ? control('north') : 'F'}</kbd>{tr`Favorit`}</span>{/if}
  </footer>
</div>

<style>
  .couch {
    --tv-accent: #a9a0ff;
    --tv-pale: #bac3e0;
    --tv-mint: #75efd7;
    --tv-edge: #ffffff20;
    --tv-space: clamp(14px, 1.6vw, 42px);
    position: fixed; inset: 0; z-index: 100; isolation: isolate;
    display: flex; flex-direction: column; gap: .9em; overflow: hidden;
    padding: clamp(18px, 3.2vh, 68px) clamp(22px, 4vw, 144px);
    font-size: clamp(17px, min(1.48vw, 2.45vh), 56px);
    color: #fbfbff; color-scheme: dark;
    background:
      radial-gradient(80% 130% at 98% -23%, #3633956b, transparent 70%),
      radial-gradient(50% 140% at -15% 65%, #10396959, transparent 72%),
      #0a0e1e;
  }
  header, footer, nav, .brand, .summary, .switch, footer span, .leave, .device {
    display: flex; align-items: center;
  }
  header, nav, footer { gap: .65em; }
  .brand { gap: .42em; font-weight: 720; font-size: 1.22em; letter-spacing: -.04em; }
  .device { margin-left: auto; font-size: .94em; min-width: 0; white-space: nowrap; color: var(--tv-pale); gap: .55em; }
  .device span { min-width: 0; overflow: hidden; text-overflow: ellipsis; }
  .device::before { content: ''; width: .56em; height: .56em; border-radius: 50%; flex: none; background: #838ca7; }
  .connected::before { background: var(--tv-mint); box-shadow: 0 0 .75em #75efd788; }
  button {
    font: inherit; font-weight: 600; color: inherit; background: #ffffff0f;
    border: 1px solid var(--tv-edge); border-radius: .7em; cursor: pointer;
    min-height: 2.55em; padding: .55em .92em; text-align: left;
    transition: background-color .12s, transform .12s;
  }
  button:hover:not(:disabled) { background-color: #ffffff23; }
  button:focus { outline: .145em solid #91ebff; outline-offset: .15em; }
  button:disabled { cursor: default; opacity: .58; }
  .leave { margin-left: .9em; gap: .78em; font-size: .89em; white-space: nowrap; }
  kbd {
    display: inline-grid; place-items: center; padding: 0 .42em; min-width: 1.78em; height: 1.78em;
    border-radius: .44em; color: #f2f3ff; border: 1px solid #ffffff47; background: #ffffff0a;
    font: inherit; font-size: .9em; font-weight: 670; white-space: nowrap;
  }
  .summary {
    gap: 1em; padding: .9em 1.3em; border-radius: 1.08em;
    background: linear-gradient(113deg, #39357b 0%, #23264b 50%, #1b2944);
    border: 1px solid #b5baff29;
  }
  .current { display: grid; min-width: 0; gap: .13em; }
  small { font-size: .84em; letter-spacing: .045em; font-weight: 590; color: #cecaff; }
  .current strong { font-size: 1.75em; letter-spacing: -.025em; }
  .switch { margin-left: auto; gap: .9em; background: #10162999; flex: none; }
  .switch span {
    display: block; position: relative; width: 2.36em; height: 1.36em; border-radius: 99px;
    background: #5a627e;
  }
  .switch span::after {
    content: ''; position: absolute; width: 1em; height: 1em; top: .18em; left: .18em;
    border-radius: 50%; background: white;
  }
  .switch[aria-checked=true] span { background: var(--tv-mint); }
  .switch[aria-checked=true] span::after { left: 1.18em; background: #162036; }
  .library, .details { flex: 1; min-height: 0; }
  .library { display: flex; flex-direction: column; gap: .65em; }
  nav button { background: transparent; border-color: transparent; color: var(--tv-pale); }
  nav button span { margin-left: .3em; font-size: .84em; opacity: .8; }
  nav button[aria-current], nav button[aria-current]:hover { color: #171630; background: #d3ceff; }
  .utility { margin-left: auto; color: #e8ebff; border-color: var(--tv-edge); }
  .shelf, .actions {
    overflow: auto; margin: -.43em; padding: .43em; scrollbar-width: thin; scrollbar-color: #8785ae7f transparent;
    scroll-padding: .5em;
  }
  .tiles { display: grid; gap: var(--tv-space); grid-template-columns: repeat(4, minmax(0, 1fr)); }
  .games { grid-template-columns: repeat(6, minmax(0, 1fr)); }
  .tile {
    display: grid; position: relative; padding: 0; background: #1b2138;
    border-radius: .88em; overflow: hidden; min-width: 0; align-content: start; scroll-margin: .46em;
  }
  .tile:focus { background: #303758; }
  .cover { display: block; position: relative; width: 100%; aspect-ratio: 2.1; }
  .games .cover { aspect-ratio: 2/3; }
  .star { position: absolute; top: .6em; right: .6em; background: #10132abf; padding: .2em .42em; color: #ffda7c; border-radius: .55em; }
  .copy { display: grid; min-width: 0; gap: .23em; padding: .82em; }
  .copy strong, .copy span, .current strong { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
  .copy span { font-size: .84em; color: var(--tv-pale); font-weight: 480; }
  .copy .active, .actions [aria-pressed=true] { color: var(--tv-mint); }
  .details {
    display: grid; grid-template-columns: minmax(0, .88fr) minmax(0, 1.25fr); gap: 5vw;
    align-items: center; padding: .52em 5vw; grid-template-rows: minmax(0, 1fr);
  }
  .portrait { border-radius: 1em; overflow: hidden; max-width: 100%; aspect-ratio: 2/3; height: 100%; justify-self: center; }
  .portrait.profile { aspect-ratio: 1; }
  .actions { display: grid; gap: .6em; width: 100%; max-height: 100%; align-content: start; }
  h1, p { margin: 0; overflow-wrap: anywhere; }
  h1 { font-size: 1.96em; letter-spacing: -.025em; line-height: 1.15; }
  p { color: var(--tv-pale); line-height: 1.4; }
  .actions button { overflow-wrap: anywhere; }
  .actions .primary { color: #161430; background: #b7adff; }
  .actions .primary:hover { background: #d2ccff; }
  .muted { background: transparent; border-color: transparent; color: var(--tv-pale); }
  .empty { grid-column: 1/-1; padding: 2em 1em; border-radius: .8em; background: #ffffff08; text-align: center; }
  .notice { color: var(--tv-mint); overflow: auto; max-height: 18vh; overflow-wrap: anywhere; }
  .notice[role=alert], .attention { color: #ffd2a4; }
  .shelf .attention { margin-bottom: .8em; }
  footer { padding-top: .8em; border-top: 1px solid var(--tv-edge); gap: 1.6em; color: var(--tv-pale); font-size: .92em; }
  footer span { gap: .48em; }
  @media (max-aspect-ratio: 3/2), (max-width: 1140px) {
    .tiles { grid-template-columns: repeat(3, minmax(0, 1fr)); }
    .games { grid-template-columns: repeat(5, minmax(0, 1fr)); }
  }
  @media (max-width: 860px) {
    .games { grid-template-columns: repeat(4, minmax(0, 1fr)); }
    nav, footer { gap: .45em; flex-wrap: wrap; }
    nav button { padding: .45em .55em; }
    .device { font-size: .78em; }
    .leave { margin-left: 0; }
  }
  @media (max-height: 675px) {
    .couch { gap: .72em; }
    .summary { padding: .55em 1em; }
    .current strong { font-size: 1.36em; }
    .details { padding: .35em 3vw; }
    .actions { gap: .4em; }
    .actions h1 { font-size: 1.55em; }
  }
</style>
