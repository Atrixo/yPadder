<script lang="ts">
  import { startUpdates } from './lib/updater.svelte'
  import { appVersion, recordUpgrade } from './lib/version'
  import { lang, tr } from './lib/i18n'
  import { onMount, tick } from 'svelte'
  import { fromAction } from 'svelte/attachments'
  import AddMenu from './lib/AddMenu.svelte'
  import Icon from './lib/Icon.svelte'
  import Inspector from './lib/Inspector.svelte'
  import ControllerSetup from './lib/ControllerSetup.svelte'
  let setup = $state<number | null>(null)
  let capturing = $state(false)
  import LayerBar from './lib/LayerBar.svelte'
  import Overlays from './lib/Overlays.svelte'
  import SteamGames from './lib/SteamGames.svelte'
  import Accessibility from './lib/Accessibility.svelte'
  import BindingSearch from './lib/BindingSearch.svelte'
  import ProfileComparison from './lib/ProfileComparison.svelte'
  import ProfileTransfer from './lib/ProfileTransfer.svelte'
  import TemplateDialog from './lib/TemplateDialog.svelte'
  import type { TemplateOptions } from './lib/templates'
  import Profiles from './lib/Profiles.svelte'
  import { dragBindings } from './lib/drag'
  import Pad from './lib/Pad.svelte'
  import Couch from './lib/Couch.svelte'
  import { setCouch } from './lib/couch'
  import LayoutEditor from './lib/LayoutEditor.svelte'
  import { getLayout, type Layout } from './lib/layout'
  import XpadderProfile from './lib/XpadderProfile.svelte'
  import RadialEditor from './lib/RadialEditor.svelte'
  import SettingsView from './lib/SettingsView.svelte'
  import VirtualBar from './lib/VirtualBar.svelte'
  import { padBus, watchPads, waitingForPads, setOutputEnabled } from './lib/virtual.svelte'
  import TitleBar from './lib/TitleBar.svelte'
  import { api } from './lib/api'
  import { trap } from './lib/a11y'
  import { deviceLabel, powerLabel } from './lib/devices'
  import { createEditor, guard } from './lib/editor.svelte'
  import { FAMILY_LABEL, activators, buttonName, controlName, summary } from './lib/labels'
  import { family, live, pick, startLive } from './lib/live.svelte'
  import { HOLD_BACK, nav, startPadNav } from './lib/padnav.svelte'
  import { inTauri, snake, type Settings, type BindingInput, type ProfileView } from './lib/tauri'
  import { fail, toast } from './lib/toasts.svelte'

  onMount(startUpdates)
  onMount(watchPads)
  let view = $state<'editor' | 'settings'>('editor')
  let couch = $state(false)
  let transitioning = $state(false)
  let couchEntry: HTMLButtonElement

  async function enterCouch() {
    if (transitioning || couch) return
    transitioning = true
    try {
      await setCouch(true)
      couch = true
    } catch (e) {
      fail(e)
    } finally {
      transitioning = false
    }
  }

  async function leaveCouch(templates = false) {
    if (transitioning || !couch) return
    transitioning = true
    try {
      await setCouch(false)
      couch = false
      queueMicrotask(() => {
        couchEntry?.focus()
        if (templates) openTemplates()
      })
    } finally {
      transitioning = false
    }
  }
  let comparison = $state.raw<{target: ProfileView; initialCatalogId?: string} | null>(null)
  let accessId = $state('')
  let searching = $state(false)
  $effect(() => {
    if (accessId && profile?.id !== accessId) accessId = ''
  })

  function openBinding(control: string, index: number) {
    editor.selected = control === 'button.touchpad' ? 'touchpad' : control.replace(/\.(up|down|left|right)$/, '')
    editor.layer = index
    searching = false
  }

  let transfer = $state.raw<File | ProfileView | null>(null)
  let templateOptions = $state.raw<TemplateOptions | null>(null)
  let xpadder = $state.raw<File | ProfileView | null>(null)
  let radialSource = $state.raw<ProfileView | null>(null)
  const layoutDevice = $derived(live.devices.find((d) => d.active)?.key ?? '')
  let layout = $state.raw<Layout | null>(null)
  let layoutSource = $state.raw<{ device: string; name: string; layout: Layout | null } | null>(null)
  let layoutRevision = $state(0)
  let loadingLayout = $state(true)

  $effect(() => {
    const device = layoutDevice
    void layoutRevision
    let active = true
    layout = null
    loadingLayout = true
    getLayout(device).then((value) => {
      if (active) layout = value
    }).catch((e) => {
      if (active) fail(e)
    }).finally(() => {
      if (active) loadingLayout = false
    })
    return () => { active = false }
  })
  let enabled = $state(false)
  let locked = $state(false)
  let preferred = $state<string | null>(null)
  let steamDismissed = $state(true)
  let steamOpen = $state(false)
  let steamLibrary = $state(false)
  let dualOpen = $state(false)
  let autoProfiles = $state(true)
  let controllerNav = $state(true)
  let pendingSwitch = $state<string | null>(null)
  let settingsFocus = $state<string | null>(null)
  let upgraded = $state(false)
  const STEAM_INPUT_FAMILIES = ['playstation', 'nintendo', 'generic', 'steam']
  const steamHint = $derived(!steamDismissed && live.steam && live.devices.some((d) => STEAM_INPUT_FAMILIES.includes(d.family)))
  const fam = $derived(family())
  const navHint = $derived(tr`${buttonName('button.left_shoulder', fam)}/${buttonName('button.right_shoulder', fam)} Bereich · ${buttonName('button.south', fam)} wählen · ${buttonName('button.east', fam)} zurück`)
  const nameOf = (id: string) => controlName(id, fam)
  const editor = createEditor(nameOf)
  const profiles = $derived(editor.profiles)
  const profile = $derived(editor.profile)
  const selected = $derived(editor.selected)
  const layer = $derived(editor.layer)
  const preferredKey = $derived(preferred && (live.devices.find((d) => d.key === preferred)?.key ?? live.devices.find((d) => d.preferred)?.key))
  const pinnedMissing = $derived(!!preferred && !preferredKey)

  $effect(() => {
    pick.preferred = preferredKey ?? preferred
  })

  function deviceName(key: string) {
    const device = live.devices.find((d) => d.key === key)
    if (device) return deviceLabel(device, live.devices)
    if (key.startsWith('xinput:')) return `XInput · ${Number(key.slice(7)) + 1}`
    const [vendor, product] = key.split(':')
    return [tr`Controller`, vendor, product].filter(Boolean).join(' · ')
  }

  async function pin(key: string | null) {
    try {
      await api.setPreferredDevice(key)
    } catch (e) {
      fail(e)
      return
    }
    preferred = key
    toast(key ? tr`${deviceName(key)} steuert jetzt immer das Mapping` : tr`Der zuletzt benutzte Controller steuert das Mapping`)
  }

  async function dismissSteam() {
    steamDismissed = true
    const s = await guard(api.getSettings)
    if (s) await guard(() => api.saveSettings({ ...s, steamHintDismissed: true }))
  }

  function applySettings(s: Settings) {
    steamDismissed = s.steamHintDismissed
    autoProfiles = s.autoProfiles
    controllerNav = s.controllerNav
    preferred = s.preferredDevice
  }
  let elevated = $state(false)
  let blockedExe = $state<string | null>(null)
  let hiddenFor = $state<string | null>(null)

  async function elevate() {
    try {
      await api.restartElevated()
    } catch (e) {
      if (String(e).includes('abgebrochen')) toast(tr`Neustart abgebrochen – yPadder läuft weiter ohne Administratorrechte.`)
      else fail(e)
    }
  }

  async function ignoreBlocked() {
    const exe = blockedExe
    if (!exe) return
    const s = await guard(api.getSettings)
    if (!s) return
    if (!s.ignoreApps.some((e) => e.toLowerCase() === exe.toLowerCase())) await guard(() => api.saveSettings({ ...s, ignoreApps: [...s.ignoreApps, exe] }))
    hiddenFor = exe
    toast(tr`${exe} wird künftig ignoriert – auch beim automatischen Profilwechsel`)
  }

  function openSettings(focus: string | null = null) {
    settingsFocus = focus
    view = 'settings'
  }
  let naming = $state(false)
  let newName = $state('')
  let renaming = $state(false)
  let rename = $state('')
  let input: HTMLInputElement
  let nameInput = $state<HTMLInputElement>()
  let renameInput = $state<HTMLInputElement>()
  let showKeys = $state(false)

  function profileAction(id: string) {
    if (!profile) return
    if (id === 'rename') startRename()
    else if (id === 'access') accessId = profile.id
    else if (id === 'compare') comparison = { target: profile }
    else if (id === 'search') searching = true
    else if (id === 'duplicate') void editor.duplicate()
    else if (id === 'share') {
      templateOpener = document.activeElement instanceof HTMLElement ? document.activeElement : null
      transfer = profile
    }
    else if (id === 'xpadder') xpadder = profile
    else if (id === 'backups') openSettings('backups')
    else if (id === 'folder') void guard(api.openProfilesFolder)
    else if (id === 'layout' && !loadingLayout) {
      layoutSource = { device: layoutDevice, name: layoutDevice ? deviceName(layoutDevice) : tr`Gemeinsames Standardlayout`, layout }
    }
    else if (id === 'delete') void editor.remove(profile)
    else if (id === 'lock') void toggleLock()
  }

  function typing(e: KeyboardEvent) {
    const t = e.target as HTMLElement | null
    return !!t && (t.isContentEditable || ['INPUT', 'TEXTAREA', 'SELECT'].includes(t.tagName))
  }

  function onKey(e: KeyboardEvent) {
    if (setup != null || couch || transitioning) return
    if (showKeys && e.key === 'Escape') {
      showKeys = false
      return
    }
    if (e.defaultPrevented || typing(e) || view !== 'editor' || !profile) return
    if (document.querySelector('[role="dialog"], [role="alertdialog"]')) return
    const ctrl = e.ctrlKey || e.metaKey
    const k = e.key.toLowerCase()
    if (ctrl && k === 'z' && !e.shiftKey) void editor.undo()
    else if (ctrl && (k === 'y' || (k === 'z' && e.shiftKey))) void editor.redo()
    else if (ctrl && k === 'f') searching = true
    else if (ctrl && k === 'c') editor.copy()
    else if (ctrl && k === 'v') void editor.paste()
    else if (ctrl && k === 'd') void editor.duplicate()
    else if (!ctrl && (e.key === 'Delete' || e.key === 'Backspace')) void editor.clearSelected()
    else if (!ctrl && e.key === 'F2') startRename()
    else if (ctrl && k === 'm') void toggle()
    else if (!ctrl && e.key === '?') showKeys = true
    else return
    e.preventDefault()
  }

  $effect(() => {
    if (naming) nameInput?.focus()
  })

  $effect(() => {
    if (renaming) renameInput?.select()
  })

  let lastButtons: string[] = []
  let lastTriggers = [false, false]
  let lastSticks = [false, false]

  $effect(() => {
    const buttons = live.buttons
    const triggers = [live.leftTrigger > 0.6, live.rightTrigger > 0.6]
    const sticks = [Math.hypot(...live.leftStick) > 0.7, Math.hypot(...live.rightStick) > 0.7]
    if (inTauri && setup == null && !couch && !live.calibrating && !enabled && profile && view === 'editor' && (!nav.on || nav.capture)) {
      const fresh = buttons.find((b) => !lastButtons.includes(b))
      if (fresh) editor.selected = `button.${snake(fresh)}`
      else if (triggers[0] && !lastTriggers[0]) editor.selected = 'trigger.left'
      else if (triggers[1] && !lastTriggers[1]) editor.selected = 'trigger.right'
      else if (sticks[0] && !lastSticks[0]) editor.selected = 'stick.left'
      else if (sticks[1] && !lastSticks[1]) editor.selected = 'stick.right'
    }
    lastButtons = [...buttons]
    lastTriggers = triggers
    lastSticks = sticks
  })

  async function open(id: string) {
    if (!(await editor.open(id))) return false
    view = 'editor'
    return true
  }

  async function create() {
    const p = await editor.create(newName)
    if (!p) return
    naming = false
    newName = ''
    view = 'editor'
    toast(tr`Profil „${p.name}“ angelegt`)
  }

  let renameSource = $state.raw<ProfileView | null>(null)

  $effect(() => {
    if (renaming && profile !== renameSource) renaming = false
  })

  function startRename() {
    if (!profile) return
    renameSource = profile
    rename = profile.name
    renaming = true
  }

  async function commitRename() {
    if (!renaming || !renameSource) return
    renaming = false
    const name = rename.trim()
    if (name && name !== renameSource.name) await editor.rename(name, renameSource)
  }

  function onFile(event: Event) {
    const el = event.currentTarget as HTMLInputElement
    xpadder = el.files?.[0] ?? null
    el.value = ''
  }

  async function importXpadder(bytes: number[], name: string, set: number) {
    const p = await editor.importProfile(bytes, name, set)
    view = 'editor'
    toast(tr`„${p.name}“ importiert`)
  }

  async function change(binding: BindingInput, source: ProfileView) {
    await editor.change(binding, source)
    if (!enabled && binding.outputs.length && !hinted()) {
      try {
        localStorage.setItem('ypadder.hint.enable', '1')
      } catch {
        // ignored
      }
      toast(tr`Belegt! Schalte das Mapping ein, damit es im Spiel wirkt.`, 'info', { label: tr`Einschalten`, run: () => void toggle() })
    }
  }

  function hinted() {
    try {
      return localStorage.getItem('ypadder.hint.enable') === '1'
    } catch {
      return true
    }
  }

  let savedAt = $state(0)
  let lastId: string | null = null
  let lastProfile: ProfileView | null = null

  $effect(() => {
    const p = profile
    if (p && lastProfile && p !== lastProfile && p.id === lastId) {
      savedAt = Date.now()
      setTimeout(() => {
        if (Date.now() - savedAt >= 1400) savedAt = 0
      }, 1500)
    }
    lastId = p?.id ?? null
    lastProfile = p
  })

  let templateOpener: HTMLElement | null = null

  function openTemplates(options: TemplateOptions = {}) {
    templateOpener = document.activeElement instanceof HTMLElement ? document.activeElement : null
    templateOptions = options.library && profile ? {
      ...options,
      oncompare: (id) => {
        if (!profile) return
        templateOptions = null
        comparison = { target: profile, initialCatalogId: id }
      },
      onsubmitProfile: () => { if (profile) transfer = profile }
    } : options
  }

  function closeTemplates() {
    const opener = templateOpener
    transfer = null
    templateOptions = null
    templateOpener = null
    void tick().then(() => opener?.focus())
  }

  async function copied(name: string) {
    closeTemplates()
    await editor.refresh()
    toast(tr`„${name}“ als Kopie gespeichert. Das aktive Profil bleibt unverändert.`)
  }

  async function createTemplate(id: string, name: string, revision?: number) {
    if (revision !== undefined) {
      const callback = templateOptions?.oncreated
      const created = await api.saveCatalogProfile(id, revision, name)
      await copied(name)
      callback?.(created)
      return
    }
    const callback = templateOptions?.oncreated
    const created = await editor.createTemplate(id, name)
    closeTemplates()
    if (callback) callback(created.id)
    else view = 'editor'
    toast(tr`„${created.name}“ aus Vorlage angelegt`)
  }

  async function createDesktop(force = false) {
    const existing = profiles.find((p) => p.name.trim().toLowerCase() === 'desktop')
    if (existing && !force) {
      if (!(await open(existing.id))) return
      toast(tr`Vorhandenes Desktop-Profil geöffnet`, 'info', { label: tr`Trotzdem neu anlegen`, run: () => void createDesktop(true) })
      return
    }
    if (await guard(editor.createDesktop)) {
      view = 'editor'
      const text = tr`Desktop-Profil angelegt – ${nameOf('button.back')} öffnet die Bildschirmtastatur`
      toast(text, 'info', enabled ? undefined : { label: tr`Mapping einschalten`, run: () => void toggle() })
    }
  }

  async function createDirect() {
    if (await editor.create(tr`Neues Profil`)) {
      view = 'editor'
      startRename()
    }
  }

  async function toggle() {
    await setMapping(!enabled)
  }

  async function setMapping(next: boolean) {
    if (next && waitingForPads()) return
    const s = await guard(() => setOutputEnabled(next))
    if (s) enabled = s.enabled
  }

  async function toggleLock(next = !locked) {
    const s = await guard(() => api.setProfileLock(next))
    if (s) {
      locked = s.locked
      toast(locked ? tr`Auto-Wechsel pausiert – das Profil bleibt, bis du fortsetzt` : tr`Auto-Wechsel läuft wieder`)
    }
  }

  async function backAndLock(id: string) {
    if (!(await editor.open(id, true))) return
    locked = true
    view = 'editor'
    toast(tr`Zurückgewechselt – Auto-Wechsel pausiert, bis du ihn fortsetzt`)
  }

  onMount(() => {
    startLive()
    void guard(() => api.setLanguage(lang === 'en'))
    const profileListener = api.onProfileChanged(editor.changed)
    void profileListener.then(editor.load, (e) => {
      fail(e)
      return editor.load()
    })
    void (async () => {
      const settings = await guard(api.getSettings)
      if (settings) {
        applySettings(settings)
        if (inTauri) upgraded = recordUpgrade(!!settings.lastProfile)
      }
      const st = await guard(api.getStatus)
      enabled = st?.enabled ?? false
      locked = st?.locked ?? false
      elevated = st?.elevated ?? false
    })()
    const offs = [
      profileListener,
      api.onStatus((s) => {
        enabled = s.enabled
        locked = s.locked
        elevated = s.elevated
      }),
      api.onElevationNeeded((exe) => (blockedExe = exe)),
      api.onSwitchPending((name) => (pendingSwitch = name)),
      api.onAutoSwitched((a) => {
        if (a.revision < editor.revision) return
        const back = a.from
        toast(
          tr`Automatisch zu „${a.toName}“ gewechselt (${a.exe})`,
          'info',
          back ? { label: tr`Zurück zu „${a.fromName ?? tr`vorher`}“ und fixieren`, run: () => void backAndLock(back) } : undefined,
        )
      }),
    ]
    const stopNav = startPadNav({
      active: () => inTauri && !capturing && !couch && controllerNav && !live.calibrating && !enabled && !live.osk && document.hasFocus() && !!live.device,
      screen: () => view === 'settings' ? 'settings' : profile ? 'editor' : 'welcome',
      zones: () => ['.side', '.stage', '.insp', '.toasts:has(button)'].map((q) => document.querySelector<HTMLElement>(q)),
      pad: 1,
      onback: () => {
        if (view === 'settings') {
          view = 'editor'
          return true
        }
        return false
      },
      ontoggle: () => void toggle(),
    })
    return () => {
      stopNav()
      offs.forEach((o) => void o.then((f) => f()))
    }
  })
</script>

{#if profile && accessId === profile.id}
  <Accessibility {profile} onsetting={editor.changeAccess} onchange={editor.change} onclose={() => accessId = ''} />
{:else if comparison}
  <ProfileComparison {...comparison} {profiles} onapply={editor.compare} onclose={() => (comparison = null)} />
{:else if searching && profile}
  <BindingSearch {profile} onselect={openBinding} onclose={() => (searching = false)} />
{:else if transfer}
  <ProfileTransfer source={transfer} {profiles} oncopied={copied} onclose={() => templateOptions ? (transfer = null) : closeTemplates()} />
{:else if templateOptions}
  <TemplateDialog options={templateOptions} {profiles} oncreate={createTemplate} onfile={(file) => (transfer = file)} onclose={closeTemplates} />
{/if}

{#if setup != null}
  <ControllerSetup instance={setup} onclose={() => (setup = null)} oncapture={(value) => (capturing = value)} />
{/if}
<div class="window" inert={setup != null || couch || !!templateOptions || !!transfer || !!comparison || searching || (!!profile && accessId === profile.id)}>
  <TitleBar crumb={view === 'settings' ? tr`Einstellungen` : (profile?.name ?? '')} admin={elevated} />
  {#if blockedExe && !elevated && hiddenFor !== blockedExe}
    <div class="elevbar" role="alert">
      <span class="ewarn" aria-hidden="true">!</span>
      <span class="etext"><b>{blockedExe}</b> {tr`läuft als Administrator – yPadder kann dort keine Tasten senden.`}</span>
      <button class="btn small" onclick={elevate} title={tr`Windows fragt einmal nach, dann startet yPadder kurz neu – Profil und Mapping bleiben erhalten`}>{tr`Als Administrator neu starten`}</button>
      <AddMenu
        label={tr`Mehr`}
        groups={[
          {
            title: tr`Hinweis`,
            items: [
              ['always', tr`Immer als Administrator starten …`],
              ['ignore', tr`Für dieses Programm nicht mehr anzeigen`],
            ],
          },
        ]}
        onpick={(id) => (id === 'always' ? openSettings('admin') : void ignoreBlocked())}
      />
      <button class="ehide x" onclick={() => (hiddenFor = blockedExe)} aria-label={tr`Hinweis ausblenden`}>×</button>
    </div>
  {/if}
  <VirtualBar {enabled} onmapping={setMapping} />
  <div class={['body', { wide: view === 'settings' || !profile }]}>
    <aside class={['side', { navzone: nav.on && nav.zone === 0 }]}>
      <div class="label">{tr`Controller`}</div>
      {#if live.devices.length || pinnedMissing}
        {#each live.devices as d (d.key)}
          {const name = $derived(deviceLabel(d, live.devices))}
          {const pending = $derived(!!d.setup?.choices.length)}
          {const virtualPlayer = $derived(padBus.status?.active ? padBus.status.config?.groups.findIndex((g) => g.keys.includes(d.key)) ?? -1 : -1)}
          {const controls = $derived(!pending && (padBus.status?.active ? enabled && virtualPlayer >= 0 : live.multiplayer ? !!d.player?.running : d.active))}
          <div class={['item dev static', { on: controls }]} title={preferred || live.multiplayer ? undefined : tr`Automatisch: der zuletzt benutzte Controller steuert`}>
            <span class={['dot', { ok: controls, idle: !controls }]}></span>
            <span class="dtext">
              <span class="dname">{name}</span>
              {#if pending}
                <small role="alert">{d.setup?.pressed ? tr`Taste erkannt` : tr`Zuordnung offen`}</small>
              {:else if padBus.status?.active}
                <small>{virtualPlayer >= 0 ? tr`Spieler ${virtualPlayer + 1}` : tr`Nicht zugeordnet`}</small>
              {:else if live.multiplayer}
                <small>{d.player ? [d.player.profile, tr`Ebene ${d.player.layer + 1}`].join(' · ') : tr`Nicht zugeordnet`}</small>
              {:else}
                <small>{[FAMILY_LABEL[d.family], d.active ? tr`steuert gerade` : tr`verbunden`].filter(Boolean).join(' · ')}</small>
              {/if}
              {#if d.battery}
                <small class={['battery', { low: d.battery.level === 'low' || d.battery.level === 'empty' }]} title={tr`Akkustand`}>
                  {#if d.battery.percent != null}
                    <meter aria-label={tr`Akkustand`} min="0" max="100" low="20" optimum="90" value={d.battery.percent}></meter>
                  {/if}
                  {powerLabel(d)}
                </small>
              {/if}
              {#if d.setup && d.instance != null}
                <button class={['setup', { warning: pending || d.setup.needsSetup }]} disabled={live.calibrating || live.osk} onclick={() => (setup = d.instance!)}>
                  {pending ? tr`Jetzt zuordnen` : tr`Einrichten`}
                </button>
              {/if}
            </span>
            <button
              class={['pinbtn', { pinned: preferredKey === d.key }]}
              disabled={pending}
              aria-pressed={preferredKey === d.key}
              aria-label={tr`Immer ${name} verwenden`}
              title={live.multiplayer ? tr`Gerät für die Live-Anzeige wählen` : preferredKey === d.key ? tr`Fest gewählt – klicken, um wieder automatisch zu wählen` : tr`Immer diesen Controller verwenden`}
              onclick={() => pin(preferredKey === d.key ? null : d.key)}><Icon name="pin" size={14} /></button
            >
          </div>
        {/each}
        {#if pinnedMissing && preferred}
          <div class="item dev static gone">
            <span class="dot off"></span>
            <span class="dtext"><span class="dname">{deviceName(preferred)}</span><small>{tr`fest gewählt, nicht verbunden`}</small></span>
            <button class="link" onclick={() => pin(null)}>{tr`Lösen`}</button>
          </div>
        {/if}
      {:else if live.device}
        <div class="item dev on static">
          <span class="dot ok"></span>
          <span class="dtext"><span class="dname">{live.device}</span>{#if fam && FAMILY_LABEL[fam]}<small>{FAMILY_LABEL[fam]}</small>{/if}</span>
        </div>
      {:else}
        <div class="empty-row"><span class="dot off"></span>{tr`Kein Controller verbunden`}</div>
      {/if}
      {#if live.dualLink}
        <div class="steamhint" role="status">
          <button class="sline" aria-expanded={dualOpen} onclick={() => (dualOpen = !dualOpen)}
            ><span aria-hidden="true">⚠</span><span class="stext">{tr`Kabel + Bluetooth zugleich`}</span><span class="chev" aria-hidden="true">{dualOpen ? '▾' : '▸'}</span></button
          >
          {#if dualOpen}
            <span>{tr`Es können zwei Geräte sein. Wenn nur ein Controller angeschlossen ist, trenne eine Verbindung und prüfe die Rohwerte erneut.`}</span>
          {/if}
        </div>
      {/if}
      {#if steamHint}
        <div class="steamhint">
          <button class="sline" aria-expanded={steamOpen} onclick={() => (steamOpen = !steamOpen)}
            ><span aria-hidden="true">⚠</span><span class="stext">{tr`Steam: doppelte Eingaben möglich`}</span><span class="chev" aria-hidden="true">{steamOpen ? '▾' : '▸'}</span></button
          >
          {#if steamOpen}
            <span>{tr`Steam steuert diesen Controller evtl. mit – dann kommen Eingaben doppelt an. So schaltest du es ab:`}</span>
            <span class="steps">{tr`Steam → Einstellungen → Controller → Desktop-Layout → „Deaktiviert“`}</span>
            <span class="sactions">
              <button class="btn small" onclick={() => guard(api.openSteamControllerSettings)}>{tr`Steam-Einstellungen`}</button>
              <button class="link" onclick={dismissSteam}>{tr`Verstanden`}</button>
            </span>
          {/if}
        </div>
      {/if}

      <Profiles {profiles} current={view === 'editor' ? profile?.id ?? null : null}
        onopen={open} onrename={startRename} refresh={editor.refresh} />
      {#if naming}
        <form class="newform" onsubmit={(e) => (e.preventDefault(), create())}>
          <input bind:this={nameInput} bind:value={newName} placeholder={tr`Name, dann Enter`} onkeydown={(e) => e.key === 'Escape' && (naming = false)} onblur={() => !newName && (naming = false)} />
        </form>
      {:else}
        <div class="new-actions">
          <button class="item add" onclick={() => (naming = true)}>{tr`+ Neues Profil`}</button>
          <button class="item add" onclick={() => openTemplates()}>{tr`Vorlagen`}</button>
        </div>
      {/if}
      <button class="item add" onclick={() => input.click()}><Icon name="import" size={15} /> {tr`Xpadder importieren`}</button>
      <input bind:this={input} type="file" accept=".xpadderprofile" hidden onchange={onFile} />
      <div class="spacer"></div>
      {#if upgraded && view === 'editor'}
        <div class="upgrade" role="status">
          <button class="item" onclick={() => { upgraded = false; openSettings('about') }}>{tr`Neu in ${appVersion}`} →</button>
          <button class="item" aria-label={tr`Hinweis ausblenden`} onclick={() => (upgraded = false)}>×</button>
        </div>
      {/if}
      <button class="item" onclick={() => openTemplates({ library: true })}>
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true">
          <rect x="3" y="3" width="7" height="7" rx="1.5" /><rect x="14" y="3" width="7" height="7" rx="1.5" />
          <rect x="3" y="14" width="7" height="7" rx="1.5" /><rect x="14" y="14" width="7" height="7" rx="1.5" />
        </svg>
        {tr`Profilbibliothek`}
      </button>
      <button class="item" onclick={() => (steamLibrary = true)}>
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
          <path d="M3 4v16M7 4v16M12 4v16M16 5l5 14" />
        </svg>
        {tr`Steam-Spiele`}
      </button>
      <button class="item" bind:this={couchEntry} disabled={transitioning || live.calibrating || live.osk || waitingForPads()} onclick={enterCouch}>
        <svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
          <rect x="2" y="4" width="20" height="14" rx="3" /><path d="M8 21h8" />
        </svg>
        {tr`Couch-Modus`}
      </button>
      <button class={['item settings', { on: view === 'settings' }]} onclick={() => (view === 'settings' ? (view = 'editor') : openSettings())}><Icon name="settings" size={15} /> {tr`Einstellungen`}</button>
    </aside>

    <main class={['stage', { navzone: nav.on && nav.zone === 1 }]}>
      {#if view === 'settings'}
        <SettingsView
          {enabled}
          onmapping={setMapping}
          {profiles}
          {profile}
          onback={profile ? () => (view = 'editor') : null}
          oncreateDesktop={editor.createDesktop}
          {blockedExe}
          {elevated}
          onrestore={async (b, original) => {
            const restored = await editor.restore(b, original)
            view = 'editor'
            toast(tr`„${restored.name}“ wiederhergestellt`)
          }}
          {locked}
          onunlock={() => toggleLock(false)}
          onsettings={applySettings}
          focus={settingsFocus}
        />
      {:else if !profile}
        <div class="welcome">
          <div class="hero">
            <h1>{tr`Willkommen bei yPadder`}</h1>
            <p>{tr`Lege ein Profil an, um deinen Controller mit Tastatur und Maus zu belegen – oder übernimm ein vorhandenes Xpadder-Profil.`}</p>
            <div class="cards">
              <button class="card primary" onclick={createDirect}><b>{tr`+ Leeres Profil`}</b><small>{tr`Für ein Spiel – du belegst die Tasten selbst`}</small></button>
              <button class="card" onclick={() => createDesktop()}><b>{tr`Desktop`}</b><small>{tr`Windows mit dem Controller bedienen: Maus, Klicks, Bildschirmtastatur`}</small></button>
              <button class="card" onclick={() => openTemplates()}><b>{tr`Vorlagen`}</b><small>{tr`Fertige Belegungen für Spiele, Genres und Desktop`}</small></button>
              <button class="card" onclick={() => input.click()}><b>{tr`Xpadder-Profil übernehmen`}</b><small>{tr`Eine .xpadderprofile-Datei importieren`}</small></button>
            </div>
            <p class="status">{live.device ? tr`✓ ${live.device} verbunden` : tr`Noch kein Controller erkannt – schließe ihn an oder schalte ihn ein.`}</p>
            {#if nav.on}<p class="status">{navHint}</p>{/if}
          </div>
        </div>
      {:else}
        <header class="stagehead">
          {#if renaming}
            <input
              class="rename"
              bind:this={renameInput}
              bind:value={rename}
              aria-label={tr`Profilname`}
              onblur={commitRename}
              onkeydown={(e) => {
                if (e.key === 'Enter') commitRename()
                if (e.key === 'Escape') renaming = false
              }}
            />
          {:else}
            <button class="pname" title={tr`Klicken zum Umbenennen (F2)`} onclick={startRename}><span class="ptext">{profile.name}</span><span class="edit" aria-hidden="true"><Icon name="pencil" size={14} /></span></button>
          {/if}
          {#if locked && autoProfiles}
            <button class="pausechip" onclick={() => toggleLock(false)} title={tr`Auto-Wechsel fortsetzen`}>{tr`Auto-Wechsel pausiert`} <span aria-hidden="true">×</span></button>
          {/if}
          <AddMenu
            icon="dots"
            ariaLabel={tr`Profilaktionen`}
            groups={[
              {
                title: tr`Profil`,
                items: [
                  ['rename', tr`Umbenennen`, 'F2'],
                  ['duplicate', tr`Duplizieren`, tr`Strg+D`],
                  ['access', tr`Ebenen und Einhandmodus`],
                  ['search', tr`Belegungen suchen`, tr`Strg+F`],
                  ['compare', tr`Profile vergleichen`],
                  ['share', tr`Profil teilen …`],
                  ['xpadder', tr`Xpadder-Profil exportieren`],
                  ['backups', tr`Sicherungen`],
                  ['folder', tr`Profilordner öffnen`],
                  ['layout', tr`Controller-Layout`],
                  ['delete', tr`Löschen …`],
                ],
              },
              ...(autoProfiles ? [{ title: tr`Auto-Wechsel`, items: [['lock', locked ? tr`Auto-Wechsel fortsetzen` : tr`Dieses Profil festhalten`] as [string, string]] }] : []),
            ]}
            onpick={profileAction}
          />
          <button class="icon" title={tr`Radialmenüs`} aria-label={tr`Radialmenüs`} onclick={() => (radialSource = profile)}>
            <svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true">
              <circle cx="12" cy="12" r="10" /><circle cx="12" cy="12" r="4" />
              <path d="M12 2v6 M12 16v6 M2 12h6 M16 12h6 M5 5l4 4 M15 15l4 4 M5 19l4-4 M15 9l4-4" />
            </svg>
          </button>
          <span class="spacer"></span>
          <div class="history">
            <button class="icon" title={tr`Rückgängig (Strg+Z)`} aria-label={tr`Rückgängig`} disabled={!profile.canUndo} onclick={editor.undo}><Icon name="undo" /></button>
            <button class="icon" title={tr`Wiederholen (Strg+Y)`} aria-label={tr`Wiederholen`} disabled={!profile.canRedo} onclick={editor.redo}><Icon name="redo" /></button>
          </div>
          <button class={['power', { on: enabled }]} disabled={!enabled && waitingForPads()} role="switch" aria-checked={enabled} aria-label={tr`Mapping`} onclick={toggle} title={enabled ? tr`Mapping ausschalten (Strg+M)` : tr`Mapping einschalten (Strg+M)`}>
            <span class="track"><span class="knob"></span></span>
            <span class="state long" aria-hidden="true">{enabled ? tr`Mapping aktiv` : tr`Mapping aus`}</span>
            <span class="state short" aria-hidden="true">{enabled ? tr`An` : tr`Aus`}</span>
          </button>
        </header>
        <LayerBar
          layers={profile.layers}
          selected={layer}
          active={live.enabled && (!live.multiplayer || live.devices.some((d) => d.active && d.player?.running && d.player.id === profile?.id)) ? live.layer : null}
          onselect={(i) => (editor.layer = i)}
          onadd={editor.addLayer}
          onupdate={editor.updateLayer}
          ondelete={editor.deleteLayer}
          activators={(i) => (profile ? activators(profile, i, fam) : [])}
          onactivate={editor.activate}
          ondeactivate={editor.deactivate}
        />
        <div class="pad" {@attach fromAction(dragBindings, () => ({ profile, layer, transfer: editor.transfer }))}>
          <Pad
            {layout}
            {live}
            summary={(id) => summary(profile, id, layer)}
            {selected}
            onselect={(id) => (editor.selected = id)}
            sensors={{
              gyro: live.hasGyro || profile.gyro.enabled || !!profile.gyro.aim?.flick,
              touchpad: live.hasTouchpad || profile.touchpad.enabled || !!profile.touchpad.gestures || fam === 'playstation',
              gyroOn: profile.gyro.enabled,
              touchOn: profile.touchpad.enabled || !!profile.touchpad.gestures,
            }}
          />
        </div>
        <footer class="foot">
          <span class="hint">
            {#if pendingSwitch}
              {tr`Wechsel zu „${pendingSwitch}“ wartet, bis der Controller ruht …`}
            {:else if nav.on && nav.capture}
              {tr`Taste drücken zum Auswählen · ${buttonName('button.east', fam)} ${HOLD_BACK} ms halten zum Navigieren`}
            {:else if nav.on}
              {navHint} · {buttonName('button.start', fam)}+{buttonName('button.south', fam)} Mapping
            {:else if padBus.status?.active}
              {tr`Virtuelle Pads verbunden · Tastatur- und Mausprofile pausieren.`}
            {:else if live.multiplayer && enabled}
              {tr`Mehrspieler aktiv · Die Zuordnung pro Controller steht unter Einstellungen → Allgemein.`}
            {:else if enabled}
              {tr`Belegungen wirken gerade. Zum Ausprobieren ohne Wirkung: Mapping ausschalten (Strg+M).`}
            {:else if live.device}
              {tr`Tipp: Drücke eine Taste am Controller, um sie hier auszuwählen.`}
            {:else}
              {tr`Klicke auf eine Taste oder ein Feld, um sie zu belegen.`}
            {/if}
          </span>
          <span class={['saved', { flash: savedAt > 0 }]} aria-live="polite">{savedAt > 0 ? tr`✓ Gespeichert` : tr`Automatisch gespeichert`}</span>
          <button class="keys" onclick={() => (showKeys = true)}><Icon name="keyboard" size={15} /> {tr`Tastenkürzel`}</button>
        </footer>
      {/if}
    </main>

    {#if view === 'editor' && profile}
      {#key editor.session}
        <Inspector {selected} {profile} {layer} onselect={(id) => (editor.selected = id)} canPaste={editor.canPaste} oncopy={editor.copy} onpaste={editor.paste} onclear={editor.clearSelected} onreplace={editor.replace} ongyro={editor.changeGyro} ontouchpad={editor.changeTouchpad} onchange={change} onstick={editor.changeStick} onsavemacro={editor.saveMacro} ondeletemacro={editor.deleteMacro} />
      {/key}
    {/if}
  </div>
</div>

<Overlays />

{#if steamLibrary}
  <SteamGames {profiles} {locked} ontemplate={openTemplates} onclose={() => (steamLibrary = false)} />
{/if}

{#if couch}
  <Couch {profiles} {profile} {enabled} {locked}
    onprofile={(p) => { editor.changed(p); view = 'editor' }}
    onenabled={(value) => (enabled = value)}
    refresh={editor.refresh}
    onclose={leaveCouch} />
{/if}

{#if xpadder}
  <XpadderProfile source={xpadder} onimport={importXpadder} onclose={() => (xpadder = null)} />
{/if}

{#if radialSource}
  <RadialEditor profile={radialSource} onsave={editor.changeRadial} onclose={() => (radialSource = null)} />
{/if}

{#if layoutSource}
  <LayoutEditor source={layoutSource} current={layoutDevice} onclose={() => (layoutSource = null)} onsaved={() => {
    layoutSource = null
    layoutRevision++
    toast(tr`Controller-Layout gespeichert`)
  }} />
{/if}

<svelte:window onkeydown={onKey} />

{#if showKeys}
  <div class="scrim keysbg" role="presentation" onclick={(e) => e.target === e.currentTarget && (showKeys = false)} onkeydown={(e) => e.key === 'Escape' && (showKeys = false)}>
    <div class="keysdialog" role="dialog" aria-modal="true" aria-label={tr`Tastenkürzel`} {@attach trap}>
      <h3>{tr`Tastenkürzel`}</h3>
      <h4>{tr`Tastatur`}</h4>
      <dl>
        <dt>{tr`Strg+Z`}</dt><dd>{tr`Rückgängig`}</dd>
        <dt>{tr`Strg+Y`}</dt><dd>{tr`Wiederholen`}</dd>
        <dt>{tr`Strg+C`}</dt><dd>{tr`Belegung der gewählten Taste kopieren`}</dd>
        <dt>{tr`Strg+V`}</dt><dd>{tr`Belegung einfügen (ersetzt die vorhandene)`}</dd>
        <dt>{tr`Entf`}</dt><dd>{tr`Belegung der gewählten Taste leeren`}</dd>
        <dt>{tr`Strg+D`}</dt><dd>{tr`Profil duplizieren`}</dd>
        <dt>F2</dt><dd>{tr`Profil umbenennen`}</dd>
        <dt>{tr`Strg+M`}</dt><dd>{tr`Mapping ein- oder ausschalten`}</dd>
        <dt>{tr`Ziehen`}</dt><dd>{tr`Belegungen verschieben oder tauschen. Mit Strg kopieren.`}</dd>
        <dt>{tr`Pfeiltasten`}</dt><dd>{tr`Auf dem Pad zwischen den Bedienelementen wechseln`}</dd>
      </dl>
      <h4>{tr`Controller (bei ausgeschaltetem Mapping)`}</h4>
      <dl>
        <dt>{tr`Taste`}</dt><dd>{tr`Drücken wählt sie aus`}</dd>
        <dt>{buttonName('button.left_shoulder', fam)}/{buttonName('button.right_shoulder', fam)}</dt><dd>{tr`Bereich wechseln (Seitenleiste, Pad, Belegung, Meldungen)`}</dd>
        <dt>{tr`${buttonName('button.east', fam)} ${HOLD_BACK} ms halten`}</dt><dd>{tr`Pad verlassen und mit dem Steuerkreuz navigieren`}</dd>
        <dt>{buttonName('button.start', fam)}+{buttonName('button.south', fam)}</dt><dd>{tr`Mapping ein- oder ausschalten`}</dd>
      </dl>
      <button class="btn" data-autofocus onclick={() => (showKeys = false)}>{tr`Schließen`}</button>
    </div>
  </div>
{/if}

<style>
  .window {
    height: 100%;
    display: flex;
    flex-direction: column;
  }
  .body {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-columns: 220px minmax(0, 1fr) 320px;
    grid-template-rows: minmax(0, 1fr);
  }
  .body.wide {
    grid-template-columns: 220px minmax(0, 1fr);
  }
  .side {
    background: var(--surface-2);
    border-right: 1px solid var(--border);
    padding: var(--sp-3) var(--sp-2);
    display: flex;
    flex-direction: column;
    gap: 2px;
    overflow: hidden auto;
  }
  .side .label {
    padding: var(--sp-3) var(--sp-2) var(--sp-1);
  }
  .empty-row {
    padding: 7px 10px;
    color: var(--text-3);
    font-size: var(--fs-13);
  }
  .item {
    display: flex;
    align-items: center;
    gap: 8px;
    text-align: left;
    padding: 7px 10px;
    border: 0;
    border-radius: var(--r-sm);
    background: transparent;
    color: var(--text-2);
    font-size: var(--fs-13);
    cursor: pointer;
  }
  .item:hover {
    background: var(--surface-3);
    color: var(--text-1);
  }
  .item.on {
    background: var(--surface-1);
    color: var(--text-1);
    box-shadow: var(--shadow-1);
  }
  .item.static {
    cursor: default;
  }
  .item.add {
    color: var(--text-3);
  }
  .spacer {
    flex: 1;
  }
  .upgrade {
    display: flex;
    background: var(--accent-soft);
    border-radius: var(--r-sm);
    margin-bottom: var(--sp-1);
  }
  .upgrade .item { color: var(--accent-text); font-weight: var(--fw-medium); }
  .upgrade .item:first-child { flex: 1; }
  .settings {
    position: sticky;
    bottom: calc(-1 * var(--sp-3));
    margin: 0 calc(-1 * var(--sp-2)) calc(-1 * var(--sp-3));
    padding: 12px calc(10px + var(--sp-2));
    border-radius: 0;
    border-top: 1px solid var(--border);
    background: var(--surface-2);
  }
  .settings.on {
    box-shadow: none;
    background: var(--surface-3);
  }
  .new-actions {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  .new-actions .item {
    padding-inline: var(--sp-2);
    white-space: nowrap;
  }
  .new-actions .item:last-child {
    color: var(--accent);
  }
  .newform input {
    width: 100%;
    height: 30px;
    border-radius: var(--r-sm);
    border: 1px solid var(--accent);
    background: var(--surface-1);
    color: var(--text-1);
    padding: 0 10px;
    font: inherit;
    font-size: var(--fs-13);
  }
  .dot {
    width: 7px;
    height: 7px;
    border-radius: 50%;
  }
  .dot.ok {
    background: var(--success);
    box-shadow: 0 0 0 3px var(--success-soft);
  }
  .stage {
    background: var(--surface-1);
    display: flex;
    flex-direction: column;
    min-width: 0;
    min-height: 0;
  }
  .pad {
    flex: 1;
    min-height: 0;
    display: grid;
    padding: var(--sp-3) var(--sp-4);
  }
  .foot {
    display: flex;
    align-items: center;
    gap: var(--sp-4);
    padding: var(--sp-2) var(--sp-4);
    border-top: 1px solid var(--border);
    font-size: var(--fs-12);
    color: var(--text-2);
  }
  .dot.off {
    background: var(--text-3);
  }
  .empty-row {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .stagehead {
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    padding: var(--sp-3) var(--sp-4) 0;
  }
  .pname {
    min-width: 0;
    flex: 0 1 auto;
    display: inline-flex;
    align-items: center;
    gap: 8px;
    border: 0;
    padding: 2px 6px;
    margin-left: -6px;
    border-radius: var(--r-sm);
    background: transparent;
    color: var(--text-1);
    font: inherit;
    font-size: var(--fs-20);
    font-weight: var(--fw-semibold);
    cursor: text;
  }
  .pname .edit {
    font-size: var(--fs-13);
    color: var(--text-3);
    opacity: 0;
    transition: opacity var(--dur-fast) var(--ease-out);
  }
  .pname:hover {
    background: var(--surface-2);
  }
  .pname:hover .edit {
    opacity: 1;
  }
  .rename {
    height: 34px;
    min-width: 260px;
    border: 1px solid var(--accent);
    border-radius: var(--r-sm);
    background: var(--surface-1);
    color: var(--text-1);
    font: inherit;
    font-size: var(--fs-20);
    font-weight: var(--fw-semibold);
    padding: 0 6px;
    margin-left: -6px;
  }
  .power {
    display: inline-flex;
    align-items: center;
    gap: 10px;
    height: 36px;
    padding: 0 14px 0 8px;
    border-radius: var(--r-full);
    border: 1px solid var(--border-strong);
    background: var(--surface-1);
    color: var(--text-2);
    font: inherit;
    font-size: var(--fs-13);
    font-weight: var(--fw-semibold);
    cursor: pointer;
    transition:
      background var(--dur-base) var(--ease-out),
      border-color var(--dur-base) var(--ease-out);
  }
  .power:hover {
    border-color: var(--text-3);
  }
  .power.on {
    border-color: var(--success);
    background: var(--success-soft);
    color: var(--success);
  }
  .track {
    position: relative;
    width: 36px;
    height: 20px;
    border-radius: var(--r-full);
    background: var(--surface-3);
    transition: background var(--dur-base) var(--ease-out);
  }
  .power.on .track {
    background: var(--success);
  }
  .track .knob {
    position: absolute;
    top: 2px;
    left: 2px;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: var(--surface-1);
    box-shadow: var(--shadow-1);
    transition: transform var(--dur-base) var(--ease-spring);
  }
  .power.on .knob {
    transform: translateX(16px);
  }
  .hint {
    flex: 1;
    min-width: 0;
    overflow-wrap: anywhere;
    line-height: var(--lh-normal);
  }
  .saved {
    white-space: nowrap;
    color: var(--text-3);
    transition: color var(--dur-base) var(--ease-out);
  }
  .saved.flash {
    color: var(--success);
  }
  .ptext {
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .power .short {
    display: none;
  }
  .power {
    flex: none;
    margin-left: var(--sp-2);
  }
  .history {
    flex: none;
  }
  @media (max-width: 1100px) {
    .foot {
      flex-wrap: wrap;
      gap: var(--sp-1) var(--sp-3);
    }
    .hint {
      flex-basis: 100%;
    }
    .keys {
      margin-left: auto;
    }
    .body {
      grid-template-columns: 200px minmax(0, 1fr) 300px;
    }
    .body.wide {
      grid-template-columns: 200px minmax(0, 1fr);
    }
    .power .long {
      display: none;
    }
    .power .short {
      display: inline;
    }
  }
  .pausechip {
    flex: none;
    height: 26px;
    padding: 0 10px;
    border-radius: var(--r-full);
    border: 1px solid var(--warning);
    background: var(--warning-soft);
    color: var(--text-1);
    font: inherit;
    font-size: var(--fs-12);
    cursor: pointer;
  }
  .pausechip:hover {
    border-color: var(--text-3);
  }
  .dot.idle {
    background: var(--text-3);
  }
  .dtext {
    flex: 1;
    min-width: 0;
    display: grid;
  }
  .dtext small {
    font-size: var(--fs-11);
    color: var(--text-3);
  }
  .battery {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--sp-1);
  }
  .battery meter {
    width: 30px;
    height: 12px;
  }
  .dtext .battery.low {
    color: var(--danger);
  }
  .setup { justify-self: start; color: var(--accent-text); padding: 2px 0; border: 0; background: transparent; font: inherit; font-size: var(--fs-12); cursor: pointer; }
  .setup:hover { text-decoration: underline; }
  .setup.warning { font-weight: var(--fw-semibold); }
  .pinbtn {
    flex: none;
    width: 24px;
    height: 24px;
    display: grid;
    place-items: center;
    border: 0;
    border-radius: var(--r-sm);
    background: transparent;
    color: var(--text-3);
    cursor: pointer;
    opacity: 0;
  }
  .dev:hover .pinbtn,
  .pinbtn:focus-visible,
  .pinbtn.pinned {
    opacity: 1;
  }
  .pinbtn.pinned {
    color: var(--accent-text);
    background: var(--accent-soft);
  }
  .pinbtn:hover {
    color: var(--text-1);
  }
  .dev.gone {
    opacity: 0.7;
  }
  .dev .link {
    border: 0;
    background: transparent;
    color: var(--accent-text);
    font: inherit;
    font-size: var(--fs-12);
    cursor: pointer;
  }
  .sline {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    border: 0;
    padding: 0;
    background: transparent;
    color: var(--text-1);
    font: inherit;
    font-size: var(--fs-12);
    text-align: left;
    cursor: pointer;
  }
  .stext {
    flex: 1;
    min-width: 0;
  }
  .chev {
    color: var(--text-3);
    font-size: 10px;
  }
  .steps {
    font-weight: var(--fw-medium);
    color: var(--text-1);
  }
  .cards {
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--sp-2);
    width: 100%;
  }
  .card {
    display: grid;
    gap: 4px;
    align-content: start;
    text-align: left;
    padding: var(--sp-3);
    border-radius: var(--r-md);
    border: 1px solid var(--border-strong);
    background: var(--surface-1);
    color: var(--text-1);
    font: inherit;
    cursor: pointer;
  }
  .card small {
    font-size: var(--fs-12);
    color: var(--text-3);
    line-height: var(--lh-normal);
  }
  .card:hover {
    border-color: var(--accent);
  }
  .card.primary {
    border-color: var(--accent);
    background: var(--accent-soft);
  }
  @media (max-width: 620px) {
    .cards {
      grid-template-columns: 1fr;
    }
  }
  .elevbar {
    display: flex;
    align-items: center;
    gap: var(--sp-3);
    padding: 8px var(--sp-4);
    background: var(--warning-soft);
    border-bottom: 1px solid var(--warning);
    font-size: var(--fs-13);
    color: var(--text-1);
  }
  .ewarn {
    width: 20px;
    height: 20px;
    flex: none;
    display: grid;
    place-items: center;
    border-radius: 50%;
    background: var(--warning);
    color: #1a1305;
    font-weight: var(--fw-semibold);
    font-size: 12px;
  }
  .etext {
    flex: 1 1 0;
    min-width: 0;
  }
  .ehide {
    border: 0;
    background: transparent;
    color: var(--text-2);
    font: inherit;
    font-size: var(--fs-12);
    cursor: pointer;
  }
  .dev {
    width: 100%;
  }
  .dname {
    min-width: 0;
    overflow: hidden;
    overflow-wrap: anywhere;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
    line-height: 1.3;
  }
  .steamhint {
    min-width: 0;
    overflow-wrap: anywhere;
    margin: 6px 4px 0;
    padding: 6px 10px;
    border-radius: var(--r-md);
    background: var(--warning-soft);
    border: 1px solid color-mix(in srgb, var(--warning) 40%, transparent);
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: 6px;
    font-size: var(--fs-12);
    color: var(--text-2);
    line-height: var(--lh-normal);
  }
  .sactions {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 8px;
  }
  .sactions .link {
    border: 0;
    background: transparent;
    color: var(--accent-text);
    font: inherit;
    font-size: var(--fs-12);
    cursor: pointer;
  }
  .history {
    display: flex;
    gap: 2px;
  }
  .icon {
    width: 32px;
    height: 32px;
    border: 1px solid transparent;
    border-radius: var(--r-sm);
    background: transparent;
    color: var(--text-2);
    font-size: 17px;
    cursor: pointer;
  }
  .icon:hover:not(:disabled) {
    background: var(--surface-2);
    color: var(--text-1);
  }
  .icon:disabled {
    opacity: 0.35;
    cursor: default;
  }
  .keys {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    white-space: nowrap;
    border: 0;
    background: transparent;
    color: var(--text-3);
    font: inherit;
    font-size: var(--fs-12);
    cursor: pointer;
  }
  .keys:hover {
    color: var(--accent-text);
  }
  .keysbg {
    z-index: 70;
  }
  .keysdialog {
    width: min(460px, calc(100% - 32px));
    display: grid;
    gap: var(--sp-3);
    padding: var(--sp-5);
    border-radius: var(--r-lg);
    background: var(--surface-1);
    border: 1px solid var(--border);
    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.35);
  }
  .keysdialog h3 {
    margin: 0;
    font-size: var(--fs-16);
  }
  .keysdialog h4 {
    margin: var(--sp-1) 0 0;
    font-size: var(--fs-12);
    font-weight: var(--fw-medium);
    color: var(--text-3);
  }
  .keysdialog dl {
    margin: 0;
    display: grid;
    grid-template-columns: 96px 1fr;
    gap: 8px 16px;
    font-size: var(--fs-13);
  }
  .keysdialog dt {
    font-family: var(--font-mono);
    color: var(--text-1);
  }
  .keysdialog dd {
    margin: 0;
    color: var(--text-2);
  }
  .keysdialog .btn {
    justify-self: end;
  }
  .welcome {
    flex: 1;
    display: grid;
    place-items: center;
    padding: var(--sp-6);
  }
  .hero {
    max-width: 520px;
    display: grid;
    gap: var(--sp-4);
    text-align: center;
    justify-items: center;
  }
  .hero h1 {
    margin: 0;
    font-size: var(--fs-24);
    font-weight: var(--fw-semibold);
  }
  .hero p {
    margin: 0;
    color: var(--text-2);
    line-height: var(--lh-normal);
  }
  .hero .status {
    font-size: var(--fs-12);
    color: var(--text-3);
  }
</style>
