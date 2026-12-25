<script lang="ts">
  import RuleEditor from './RuleEditor.svelte'
  import Updates from './Updates.svelte'
  import { appVersion } from './version'
  import { lang, langSetting, storeLang, tr, type LangSetting } from './i18n'
  import { onMount, tick } from 'svelte'
  import { api } from './api'
  import Diagnostics from './Diagnostics.svelte'
  import Players from './Players.svelte'
  import VirtualPads from './VirtualPads.svelte'
  import Calibration from './Calibration.svelte'
  import Backups from './Backups.svelte'
  import SwitchHistory from './SwitchHistory.svelte'
  import { buttonName, controlName } from './labels'
  import { family, live } from './live.svelte'
  import { HOLD_BACK } from './padnav.svelte'
  import { getTheme, setTheme, type Theme } from './theme'
  import { toast } from './toasts.svelte'
  import type { Backup, ProfileInfo, ProfileView, Rule, Settings } from './tauri'

  let {
    profiles,
    enabled,
    onmapping,
    profile,
    onback,
    oncreateDesktop,
    onrestore,
    blockedExe,
    elevated,
    locked = false,
    onunlock,
    onsettings,
    focus = null,
  }: {
    profiles: ProfileInfo[]
    enabled: boolean
    onmapping: (next: boolean) => Promise<void>
    profile: ProfileView | null
    onback: (() => void) | null
    oncreateDesktop: () => Promise<string>
    onrestore: (backup: Backup, original: ProfileView | null) => Promise<void>
    blockedExe: string | null
    elevated: boolean
    locked?: boolean
    onunlock?: () => void
    onsettings?: (s: Settings) => void
    focus?: string | null
  } = $props()

  const fam = $derived(family())
  const n = (id: string) => buttonName(id, fam)

  let creatingDesktop = $state(false)

  async function desktopDefault() {
    if (!settings || creatingDesktop) return
    creatingDesktop = true
    error = ''
    try {
      let id = profiles.find((p) => p.name.trim().toLowerCase() === 'desktop')?.id
      if (!id) {
        id = await oncreateDesktop()
        toast(tr`Profil „Desktop“ angelegt und geöffnet`)
      }
      settings.defaultProfile = id
      await save()
    } catch (e) {
      error = String(e)
    } finally {
      creatingDesktop = false
    }
  }

  type Tab = 'general' | 'auto' | 'panic' | 'diagnostics' | 'calibration' | 'backups' | 'virtual' | 'about'
  const TABS: [Tab, string][] = [
    ['general', tr`Allgemein`],
    ['auto', tr`Auto-Profile`],
    ['panic', tr`Notfall`],
    ['diagnostics', tr`Diagnose`],
    ['calibration', tr`Kalibrierung`],
    ['backups', tr`Sicherungen`],
    ['virtual', tr`Virtuelle Pads`],
    ['about', tr`Über yPadder`],
  ]
  const THEMES: [Theme, string][] = [
    ['system', tr`Wie Windows`],
    ['light', tr`Hell`],
    ['dark', tr`Dunkel`],
  ]
  const LANGS: [LangSetting, string][] = [
    ['en', 'English'],
    ['de', 'Deutsch'],
    ['system', tr`Wie Windows`],
  ]
  const language = langSetting()

  function pickLanguage(l: LangSetting) {
    if (l === language) return
    storeLang(l)
    location.reload()
  }

  let tab = $state<Tab>('general')
  let showHistory = $state(false)
  let theme = $state<Theme>(getTheme())

  function pickTheme(t: Theme) {
    theme = t
    setTheme(t)
  }

  let settings = $state<Settings | null>(null)
  let rules = $state<Rule[]>([])
  let recent = $state<string[]>([])
  let error = $state('')
  let saved = $state(false)
  let saveRequest = 0

  onMount(async () => {
    settings = await api.getSettings()
    rules = $state.snapshot(settings.rules)
    recent = await api.recentApps()
    if (focus === 'backups' || focus === 'about') tab = focus
    else if (focus) {
      await tick()
      const el = document.getElementById(focus)
      el?.scrollIntoView({ block: 'center' })
      el?.classList.add('flash')
    }
  })

  const ruleFor = (exe: string) => rules.find((r) => r.exe.trim().toLowerCase() === exe.toLowerCase())
  const profileName = (id: string) => profiles.find((p) => p.id === id)?.name ?? tr`unbekanntes Profil`

  async function save() {
    if (!settings) return
    const request = ++saveRequest
    saved = false
    error = ''
    try {
      const updated = await api.saveSettings($state.snapshot(settings))
      if (request !== saveRequest) return
      settings = updated
      onsettings?.($state.snapshot(settings))
      saved = true
      setTimeout(() => {
        if (request === saveRequest) saved = false
      }, 1200)
    } catch (e) {
      if (request !== saveRequest) return
      error = String(e)
      try {
        const registered = await api.getSettings()
        if (request !== saveRequest) return
        settings = registered
        onsettings?.($state.snapshot(settings))
      } catch (reloadError) {
        if (request === saveRequest) error += ' · ' + String(reloadError)
      }
    }
  }

  function addRule(exe = '') {
    if (!settings) return
    const current = profile?.id
    const target = current && profiles.some((p) => p.id === current) ? current : (profiles[0]?.id ?? '')
    const rule: Rule = { exe, titleContains: '', profile: target, enabled: true }
    rules = [...rules, rule]
  }

  function removeRule(i: number) {
    if (!settings) return
    const rule = rules[i]
    rules = rules.filter((_, j) => j !== i)
    toast(tr`Regel für ${rule.exe || 'ein Programm'} gelöscht`, 'info', {
      label: tr`Rückgängig`,
      run: () => {
        if (!settings) return
        if (!rules.includes(rule)) rules = [...rules.slice(0, i), rule, ...rules.slice(i)]
      },
    })
  }

  async function saveRules() {
    if (!settings) return
    settings.rules = $state.snapshot(rules)
    await save()
  }

  function showSteamHint() {
    if (!settings) return
    settings.steamHintDismissed = false
    void save()
  }

  const PANIC_BUTTONS = ['button.back', 'button.start', 'button.left_shoulder', 'button.right_shoulder', 'button.left_stick', 'button.right_stick', 'button.south', 'button.east', 'button.west', 'button.north']
  const MODIFIERS: Record<string, string> = { Control: 'Ctrl', Alt: 'Alt', Shift: 'Shift', Meta: 'Super' }

  let recording = $state(false)

  function toggleButton(id: string) {
    if (!settings) return
    const set = settings.panic.buttons
    settings.panic.buttons = set.includes(id) ? set.filter((b) => b !== id) : [...set, id]
    void save()
  }

  function recordHotkey() {
    recording = true
    const handler = (e: KeyboardEvent) => {
      e.preventDefault()
      e.stopPropagation()
      if (e.key in MODIFIERS) return
      window.removeEventListener('keydown', handler, true)
      recording = false
      if (!settings || (e.code === 'Escape' && !e.ctrlKey && !e.altKey)) return
      const mods = [e.ctrlKey && 'Ctrl', e.altKey && 'Alt', e.shiftKey && 'Shift', e.metaKey && 'Super'].filter(Boolean)
      settings.panic.hotkey = [...mods, e.code].join('+')
      void save()
    }
    window.addEventListener('keydown', handler, true)
  }

  function showKey(k: string) {
    const names: Record<string, string> = { Ctrl: tr`Strg`, Shift: tr`Umschalt`, Super: 'Win' }
    return k
      .split('+')
      .map((p) => names[p] ?? p.replace(/^Key|^Digit/, ''))
      .join('+')
  }

  function clearHotkey() {
    if (!settings) return
    settings.panic.hotkey = null
    void save()
  }

  function ignore(exe: string) {
    if (!settings || settings.ignoreApps.some((e) => e.toLowerCase() === exe.toLowerCase())) return
    settings.ignoreApps = [...settings.ignoreApps, exe]
    void save()
  }

  function unignore(i: number) {
    if (!settings) return
    settings.ignoreApps = settings.ignoreApps.filter((_, j) => j !== i)
    void save()
  }

  async function refreshRecent() {
    recent = await api.recentApps()
  }
</script>

<div class="settings">
  <div class="head">
    {#if onback}<button class="back" onclick={onback}>{tr`← Zurück zum Editor`}</button>{/if}
    <h2>{tr`Einstellungen`}</h2>
    {#if saved}<span class="saved">{tr`Gespeichert`}</span>{/if}
  </div>
  <div class="seg tabs" role="tablist" aria-label={tr`Bereiche`}>
    {#each TABS as [id, label] (id)}
      <button role="tab" aria-selected={tab === id} class={{ on: tab === id }} onclick={() => (tab = id)}>{label}</button>
    {/each}
  </div>

  {#if settings}
    {#if tab === 'general'}
    <section>
      <h3>{tr`Allgemein`}</h3>
      {#if settings.portable}
        <p id="admin"><b>{tr`Portabler Modus`}</b> · {tr`Profile und Einstellungen liegen im Ordner Data neben der Anwendung. Der Windows-Autostart bleibt unverändert.`}</p>
      {:else}
      <label class="toggle">
        <input type="checkbox" bind:checked={settings.autostart} onchange={save} />
        <span><b>{tr`Mit Windows starten`}</b><small>{tr`yPadder startet minimiert im Tray.`}</small></span>
      </label>
      <label class={['toggle sub', { off: !settings.autostart }]} id="admin">
        <input type="checkbox" bind:checked={settings.autostartElevated} onchange={save} disabled={!settings.autostart} />
        <span
          ><b>{tr`Mit Administratorrechten starten`}</b><small
            >{tr`Nötig für Spiele, die als Administrator laufen. Wird über die Aufgabenplanung eingerichtet – Windows fragt dabei einmal nach, danach startet yPadder ohne Rückfrage.`}</small
          ></span
        >
      </label>
      {/if}
      <label class="toggle">
        <input type="checkbox" bind:checked={settings.closeToTray} onchange={save} />
        <span><b>{tr`Schließen minimiert in den Tray`}</b><small>{tr`Das Mapping läuft im Hintergrund weiter. Beenden über das Tray-Menü.`}</small></span>
      </label>
      <label class="toggle">
        <input type="checkbox" bind:checked={settings.enableOnStart} onchange={save} />
        <span><b>{tr`Mapping beim Start einschalten`}</b><small>{tr`Das zuletzt genutzte Profil wird geladen und aktiviert.`}</small></span>
      </label>
      <label class="toggle">
        <input type="checkbox" bind:checked={settings.controllerNav} onchange={save} />
        <span
          ><b>{tr`yPadder mit dem Controller bedienen`}</b><small
            >{tr`Solange das Mapping aus ist und yPadder im Vordergrund liegt: ${n('button.left_shoulder')}/${n('button.right_shoulder')} wechseln den Bereich, ${n('button.south')} wählt, ${n('button.east')} geht zurück.`}
            {tr`Zum Navigieren im Editor ${n('button.east')} ${HOLD_BACK} ms halten.`}</small
          ></span
        >
      </label>
      {#if settings.steamHintDismissed}
        <button class="link left" onclick={showSteamHint}>{tr`Steam-Hinweis wieder anzeigen`}</button>
      {/if}
    </section>
    <section>
      <h3>{tr`Im Spiel`}</h3>
      <div class="field">
        <label class="label" for="overlay-position">{tr`Profil und Ebene einblenden`}</label>
        <select id="overlay-position" bind:value={settings.overlayPosition} onchange={save}>
          <option value="off">{tr`Aus`}</option>
          <option value="topLeft">{tr`Oben links`}</option>
          <option value="topRight">{tr`Oben rechts`}</option>
          <option value="bottomLeft">{tr`Unten links`}</option>
          <option value="bottomRight">{tr`Unten rechts`}</option>
        </select>
        <small class="muted">{tr`Bei aktivem Mapping liegt die Anzeige über dem Fenster. Im exklusiven Vollbild kann sie verdeckt sein.`}</small>
      </div>
      {#if !settings.multiplayer}
      <label class="toggle">
        <input type="checkbox" bind:checked={settings.layerRumble} onchange={save} />
        <span><b>{tr`Beim Ebenenwechsel kurz vibrieren`}</b><small>{tr`Der aktive Controller bestätigt den Wechsel, wenn er Vibration unterstützt.`}</small></span>
      </label>
      {/if}
    </section>
    <section id="multiplayer">
      <h3>{tr`Mehrspieler`}</h3>
      <label class="toggle">
        <input type="checkbox" bind:checked={settings.multiplayer} onchange={save} />
        <span><b>{tr`Mehrere Controller gleichzeitig verwenden`}</b><small>{tr`Jeder Controller steuert sein festes Profil. Ohne Zuordnung bleibt er inaktiv.`}</small></span>
      </label>
      {#if settings.multiplayer}
        <Players {profiles} players={settings.players ?? []} layerRumble={settings.layerRumble}
          onchange={(players) => { if (settings) { settings.players = players; void save() } }} />
      {/if}
    </section>
    <section>
      <h3>{tr`Darstellung`}</h3>
      <div class="field">
        <span class="label">{tr`Design`}</span>
        <div class="seg" role="radiogroup" aria-label={tr`Design`}>
          {#each THEMES as [id, label] (id)}
            <button role="radio" aria-checked={theme === id} class={{ on: theme === id }} onclick={() => pickTheme(id)}>{label}</button>
          {/each}
        </div>
      </div>
      <div class="field">
        <span class="label">{tr`Sprache`}</span>
        <div class="seg" role="radiogroup" aria-label={tr`Sprache`}>
          {#each LANGS as [id, label] (id)}
            <button role="radio" aria-checked={language === id} class={{ on: language === id }} onclick={() => pickLanguage(id)}>{label}</button>
          {/each}
        </div>
        <small class="muted">{tr`Die Oberfläche wird neu geladen, um die Sprache zu wechseln.`}</small>
      </div>
      <p class="muted">{tr`Abtastung: ${live.tickRate} Hz`}</p>
    </section>
    <Updates version={appVersion} />
    {:else if tab === 'auto'}
    <section>
      <div class="history-head">
        <h3>{tr`Auto-Profile`}</h3>
        <button class="btn small" aria-expanded={showHistory} onclick={() => (showHistory = !showHistory)}>{tr`Wechselprotokoll`}</button>
      </div>
      {#if showHistory}<SwitchHistory {profiles} />{/if}
      <label class="toggle">
        <input type="checkbox" bind:checked={settings.autoProfiles} onchange={save} />
        <span><b>{tr`Profil automatisch wechseln`}</b><small>{tr`Passend zum Programm im Vordergrund. Über das Profilmenü (···) im Editor oder im Tray lässt sich der Wechsel jederzeit pausieren.`}</small></span>
      </label>
      {#if locked && settings.autoProfiles}
        <p class="paused">{tr`Gerade pausiert (Profil fixiert)`} <button class="link" onclick={onunlock}>{tr`Fortsetzen`}</button></p>
      {/if}

      <div class={['deps', { off: !settings.autoProfiles }]}>
      <label class="slider" title={tr`So lange muss ein Programm im Vordergrund sein, bevor gewechselt wird`}>
        <span>{tr`Wechsel nach`}</span>
        <input type="range" min="0" max="3000" step="100" bind:value={settings.switchDelayMs} onchange={save} />
        <output>{(settings.switchDelayMs / 1000).toLocaleString(lang, { minimumFractionDigits: 1 })} s</output>
      </label>
      <label class="toggle">
        <input type="checkbox" bind:checked={settings.waitForIdle} onchange={save} />
        <span><b>{tr`Erst wechseln, wenn der Controller ruht`}</b><small>{tr`Solange eine Taste gehalten oder ein Stick bewegt wird, wartet der Wechsel – so reißt er keine Aktion mitten ab.`}</small></span>
      </label>

      <div class="field">
        <span class="label">{tr`Standardprofil, wenn keine Regel passt`}</span>
        <select bind:value={settings.defaultProfile} onchange={save}>
          <option value={null}>{tr`Profil nicht wechseln`}</option>
          {#each profiles as p (p.id)}<option value={p.id}>{p.name}</option>{/each}
        </select>
        <button class="link left" onclick={desktopDefault} disabled={creatingDesktop}>{tr`Desktop-Vorlage anlegen und hier verwenden`}</button>
        <small class="muted"
          >{tr`Damit lässt sich Windows mit dem Controller bedienen, wann immer kein Spiel läuft: linker Stick = Maus, ${n('button.south')}/${n('button.east')} = Klicks, rechter Stick = Mausrad, ${n('button.back')} = Bildschirmtastatur.`}</small
        >
      </div>

      <RuleEditor bind:rules {profiles} {settings} {locked} add={addRule} remove={removeRule} save={saveRules} />

      <div class="field">
        <span class="label">
          {tr`Zuletzt aktive Programme`}
          <button class="link" onclick={refreshRecent}>{tr`aktualisieren`}</button>
        </span>
        <div class="apps">
          {#each recent as exe (exe)}
            {const rule = $derived(ruleFor(exe))}
            <div class="app">
              <span class="exe">{exe}</span>
              {#if rule}
                <span class="muted" title={tr`Für dieses Programm gibt es schon eine Regel`}>→ {profileName(rule.profile)}</span>
              {:else}
                <button class="btn small" onclick={() => addRule(exe)} disabled={!profiles.length}>{tr`Regel anlegen`}</button>
                <button class="link" title={tr`Dieses Programm löst nie einen Wechsel aus`} onclick={() => ignore(exe)}>{tr`Ignorieren`}</button>
              {/if}
            </div>
          {:else}
            <span class="muted">{tr`Wechsle kurz in ein Spiel oder Programm, dann erscheint es hier.`}</span>
          {/each}
        </div>
      </div>
      <div class="field">
        <span class="label">{tr`Nie wechseln bei (zusätzlich zu Taskleiste, Alt+Tab, Start und Overlays)`}</span>
        <div class="recent">
          {#each settings.ignoreApps as exe, i (exe)}
            <span class="kbd ign">{exe}<button aria-label={tr`${exe} nicht mehr ignorieren`} onclick={() => unignore(i)}>×</button></span>
          {:else}
            <span class="muted">{tr`Keine. Klicke oben bei einem Programm auf „Ignorieren“.`}</span>
          {/each}
        </div>
      </div>
      </div>
    </section>
    {:else if tab === 'diagnostics'}
    <Diagnostics {profile} {blockedExe} {elevated} {locked} />
    {:else if tab === 'calibration'}
    <Calibration />
    {:else if tab === 'virtual'}
    <VirtualPads {enabled} {onmapping} />
    {:else if tab === 'backups'}
    <Backups {profile} {profiles} {onrestore} />
    {:else if tab === 'about'}
    {#await import('./About.svelte') then { default: About }}
      <About />
    {:catch e}
      <p class="error" role="alert">{String(e)}</p>
    {/await}
    {:else}
    <section>
      <h3>{tr`Notfall`}</h3>
      <label class="toggle">
        <input type="checkbox" bind:checked={settings.panic.enabled} onchange={save} />
        <span><b>{tr`Notfall-Schalter`}</b><small>{tr`Schaltet das Mapping aus, lässt alle Tasten los und trennt virtuelle Pads. Ein erneuter Druck verbindet die Pads nicht wieder.`}</small></span>
      </label>
      <div class={['field', { off: !settings.panic.enabled }]}>
        <span class="label">{tr`Tastenkombination am Controller (gleichzeitig halten)`}</span>
        <div class="recent">
          {#each PANIC_BUTTONS as id (id)}
            <button
              class={['kbd pick', { sel: settings.panic.buttons.includes(id) }]}
              aria-pressed={settings.panic.buttons.includes(id)}
              title={controlName(id, fam)}
              disabled={!settings.panic.enabled}
              onclick={() => toggleButton(id)}>{n(id)}</button
            >
          {/each}
        </div>
      </div>
      <label class={['slider', { off: !settings.panic.enabled }]}>
        <span>{tr`Haltezeit`}</span>
        <input type="range" min="200" max="3000" step="100" bind:value={settings.panic.holdMs} onchange={save} disabled={!settings.panic.enabled} />
        <output>{(settings.panic.holdMs / 1000).toLocaleString(lang, { minimumFractionDigits: 1 })} s</output>
      </label>
      <div class={['field', { off: !settings.panic.enabled }]}>
        <span class="label">{tr`Tastenkürzel auf der Tastatur`}</span>
        <div class="hotkey">
          <span class={['kbd', { rec: recording }]}>{recording ? tr`Kombination drücken … (Esc bricht ab)` : settings.panic.hotkey ? showKey(settings.panic.hotkey) : tr`Keins`}</span>
          <button class="btn small" onclick={recordHotkey} disabled={!settings.panic.enabled || recording}>{tr`Aufnehmen`}</button>
          {#if settings.panic.hotkey}<button class="link" onclick={clearHotkey}>{tr`entfernen`}</button>{/if}
        </div>
      </div>
    </section>
    {/if}
    {#if error}<p class="error" role="alert">{error}</p>{/if}
  {/if}
</div>

<style>
  .settings {
    flex: 1;
    min-height: 0;
    padding: var(--sp-6);
    overflow: auto;
    display: grid;
    gap: var(--sp-6);
    align-content: start;
    grid-template-columns: minmax(0, 1fr);
  }
  .settings > :global(*) {
    width: 100%;
    max-width: 820px;
  }
  .back {
    border: 0;
    background: transparent;
    color: var(--accent-text);
    font: inherit;
    font-size: var(--fs-13);
    cursor: pointer;
    padding: 0 var(--sp-2) 0 0;
  }
  .head {
    display: flex;
    align-items: baseline;
    gap: var(--sp-3);
  }
  h2 {
    margin: 0;
    font-size: var(--fs-20);
    font-weight: var(--fw-semibold);
  }
  h3 {
    margin: 0 0 var(--sp-2);
    font-size: var(--fs-14);
    font-weight: var(--fw-semibold);
  }
  .saved {
    font-size: var(--fs-12);
    color: var(--success);
  }
  .history-head {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
  }
  .seg.tabs {
    flex-wrap: wrap;
    max-width: 100%;
    box-sizing: border-box;
  }
  .seg.tabs button {
    padding: 0 10px;
  }
  @media (max-width: 1030px) {
    .seg.tabs button { padding: 0 7px; }
  }
  @media (max-height: 680px) {
    .settings { padding-block: var(--sp-4); gap: var(--sp-4); }
  }
  .seg {
    display: inline-flex;
    justify-self: start;
    width: auto;
    padding: 3px;
    gap: 2px;
    border-radius: var(--r-md);
    background: var(--surface-2);
  }
  .seg button {
    height: 28px;
    padding: 0 14px;
    border: 0;
    border-radius: var(--r-sm);
    background: transparent;
    color: var(--text-2);
    font: inherit;
    font-size: var(--fs-13);
    font-weight: var(--fw-medium);
    cursor: pointer;
  }
  .seg button:hover {
    color: var(--text-1);
  }
  .seg button.on {
    background: var(--surface-1);
    color: var(--text-1);
    box-shadow: var(--shadow-1);
  }
  .apps {
    display: grid;
    gap: 4px;
    max-width: 520px;
  }
  .app {
    display: flex;
    align-items: center;
    gap: 10px;
    min-height: 30px;
    padding: 2px 4px 2px 10px;
    border-radius: var(--r-sm);
    background: var(--surface-2);
  }
  .exe {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
    font-family: var(--font-mono);
    font-size: var(--fs-12);
  }
  section {
    display: grid;
    gap: var(--sp-3);
  }
  .toggle {
    display: flex;
    gap: var(--sp-3);
    align-items: flex-start;
    cursor: pointer;
  }
  .toggle input {
    margin-top: 3px;
    accent-color: var(--accent);
  }
  .toggle span {
    display: grid;
  }
  .toggle b {
    font-weight: var(--fw-medium);
  }
  .toggle small {
    color: var(--text-3);
    font-size: var(--fs-12);
  }
  .field {
    display: grid;
    gap: 6px;
  }
  .label {
    font-size: var(--fs-12);
    color: var(--text-3);
    font-weight: var(--fw-medium);
  }
  select {
    height: 30px;
    border-radius: var(--r-sm);
    border: 1px solid var(--border-strong);
    background: var(--surface-1);
    color: var(--text-1);
    font: inherit;
    font-size: var(--fs-13);
    padding: 0 8px;
    min-width: 0;
  }
  .field select {
    max-width: 320px;
  }
  .recent {
    display: flex;
    flex-wrap: wrap;
    gap: 6px;
  }
  .pick {
    cursor: pointer;
  }
  .pick:hover {
    border-color: var(--accent);
  }
  .toggle.sub {
    margin-left: 28px;
  }
  .link.left {
    justify-self: start;
    padding: 0;
  }
  .ign {
    display: inline-flex;
    align-items: center;
    gap: 4px;
  }
  .ign button {
    border: 0;
    background: transparent;
    color: var(--text-3);
    cursor: pointer;
  }
  .ign button:hover {
    color: var(--danger);
  }
  .pick.sel {
    border-color: var(--accent);
    background: var(--accent-soft);
    color: var(--accent-text);
  }
  .off {
    opacity: 0.5;
  }
  .deps {
    display: grid;
    gap: var(--sp-3);
    transition: opacity var(--dur-fast) var(--ease-out);
  }
  .paused {
    margin: 0;
    padding: 6px 10px;
    border-radius: var(--r-md);
    background: var(--warning-soft);
    font-size: var(--fs-12);
    color: var(--text-1);
  }
  :global(.flash) {
    animation: flash 1.6s var(--ease-out);
    border-radius: var(--r-md);
  }
  @keyframes flash {
    0%,
    40% {
      background: var(--accent-soft);
    }
  }
  .slider {
    display: grid;
    grid-template-columns: 120px minmax(0, 320px) auto;
    justify-content: start;
    align-items: center;
    gap: 10px;
    font-size: var(--fs-13);
    color: var(--text-2);
  }
  .slider input {
    accent-color: var(--accent);
  }
  .slider output {
    font-variant-numeric: tabular-nums;
    color: var(--text-1);
  }
  .hotkey {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .rec {
    border-color: var(--accent);
    color: var(--accent-text);
  }
  .link {
    border: 0;
    background: transparent;
    color: var(--accent-text);
    cursor: pointer;
    font-size: var(--fs-12);
    padding: 0 0 0 6px;
  }
  .muted {
    color: var(--text-3);
    font-size: var(--fs-13);
    margin: 0;
  }
  .error {
    color: var(--danger);
    font-size: var(--fs-12);
  }
</style>
