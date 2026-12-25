import { tr } from './i18n'
import { localize, templates } from './templates'
import games from '../../../library/games.json'
import { removeRadialMacro, type RadialConfig } from './radial'
import { durationMs, stepLabel } from './macro'
import * as real from './tauri'
import type { AutoSwitch, Status, GyroConfig, TouchpadConfig, BindingInput, MacroInput, ProfileInfo, ProfileRef, ProfileView, Settings, StickConfig, StickSide } from './tauri'

function label(id: string): string {
  const [kind, a, b] = id.split(':')
  if (id === 'key:Space') return tr`Leertaste`
  if (kind === 'key') return a.replace(/^Key|^Digit/, '')
  if (kind === 'mouse') return { left: tr`Linke Maustaste`, right: tr`Rechte Maustaste`, middle: tr`Mittlere Maustaste`, x1: tr`Maustaste 4`, x2: tr`Maustaste 5` }[a] ?? a
  const arrow: Record<string, string> = { up: '↑', right: '→', down: '↓', left: '←' }
  if (kind === 'move') return tr`Maus ${arrow[a]} ${b} px/s`
  if (kind === 'wheel') return tr`Mausrad ${arrow[a]}`
  if (kind === 'layer') return tr`Ebene ${Number(a) + 1} ${b}`
  if (kind === 'macro') return tr`Makro ${Number(a) + 1}`
  if (id === 'action:text') return tr`Textbaustein`
  if (kind === 'action') return tr`Bildschirmtastatur`
  return id
}

const stick = (): StickConfig => ({
  inner_deadzone: 0.25,
  outer_deadzone: 0.98,
  anti_deadzone: 0,
  shape: 'radial',
  diagonal_overlap: 45,
  curve: 2,
  curve_points: null,
  mouse: null,
})

const gyro = (): GyroConfig => ({ enabled: false, speed: 12, deadzone: 1, activation: 'always', horizontal: 'yaw', invert_x: false, invert_y: false })
const touchpad = (): TouchpadConfig => ({ enabled: false, speed: 1600, tap_click: true, scroll: true })

const profiles = new Map<string, ProfileView>([
  ['demo', { id: 'demo', revision: 0, name: tr`Demo-Profil`, notes: [], canUndo: false, canRedo: false, bindings: [
        { control: 'button.south', layer: 0, trigger: 'press', holdMs: null, toggle: false, turboHz: null, turboDuty: null, outputs: [{ id: 'key:Space', label: tr`Leertaste` }] },
        { control: 'button.south', layer: 0, trigger: 'hold', holdMs: 400, toggle: false, turboHz: 10, turboDuty: 50, outputs: [{ id: 'key:KeyE', label: 'E' }] },
      ],
      layers: [{ name: tr`Basis`, transparent: false }],
      macros: [
        {
          name: tr`Doppelschlag`,
          repeat: 'once',
          durationMs: 140,
          steps: ['tap:key:KeyF', 'wait:80', 'tap:key:KeyF'].map((id) => ({ id, label: stepLabel(id) })),
        },
      ],
      gyro: gyro(),
      touchpad: touchpad(),
      sticks: [stick(), { ...stick(), mouse: { speed: 1200, accel_ms: 150, precision_button: null, precision_scale: 0.35 } }] }],
])

let current: ProfileView | null = null
let nextId = 1
let revision = 0
let mockLocked = false
const snapshots = new Map<string, { stamp: number; view: ProfileView }[]>()

function backup(view: ProfileView) {
  const versions = snapshots.get(view.id) ?? []
  const stamp = Math.max(Date.now(), (versions[0]?.stamp ?? 0) + 1)
  snapshots.set(view.id, [{ stamp, view }, ...versions.slice(0, 29)])
}

const undoStack: ProfileView[] = []
const redoStack: ProfileView[] = []

function publish(p: ProfileView) {
  current = { ...p, revision: ++revision, canUndo: undoStack.length > 0, canRedo: redoStack.length > 0 }
  profiles.set(current.id, current)
  settings.lastProfile = current.id
  return structuredClone(current)
}

function activate(p: ProfileView) {
  undoStack.length = 0
  redoStack.length = 0
  return publish(p)
}

function checked(expected: ProfileRef) {
  if (!current || current.id !== expected.id || current.revision !== expected.revision)
    throw new Error(tr`Das Profil hat sich geändert. Bitte versuche es erneut.`)
  return current
}

function tracked<A extends unknown[]>(edit: (p: ProfileView, ...args: A) => void) {
  return async (expected: ProfileRef, ...args: A) => {
    const before = checked(expected)
    const draft = structuredClone(before)
    edit(draft, ...args)
    if (JSON.stringify(draft) === JSON.stringify(before)) return structuredClone(before)
    backup(before)
    undoStack.push(before)
    if (undoStack.length > 100) undoStack.shift()
    redoStack.length = 0
    return publish(draft)
  }
}

function step(expected: ProfileRef, from: ProfileView[], to: ProfileView[]) {
  const before = checked(expected)
  const prev = from.pop()
  if (!prev) throw new Error(tr`Es gibt nichts rückgängig zu machen`)
  backup(before)
  to.push(before)
  return publish(prev)
}

function writeBinding(p: ProfileView, b: BindingInput) {
  if (!p.layers[b.layer] || b.control === b.chord) throw new Error(tr`Ungültige Belegung`)
  const { min = -1, max = -1, gap = 0, prefix = [], slot = 0, delay = 0 } = b.options ?? {}
  if (b.outputs.length && (b.snippet || b.outputs.includes('action:text'))
      && (!b.snippet?.trim() || b.snippet.length > 200 || b.outputs.length !== 1 || b.outputs[0] !== 'action:text'
        || !b.control.startsWith('button.') || b.trigger !== 'press' || b.toggle || b.options?.cycle || b.turboHz || delay)) {
    throw new Error(tr`Ungültige Belegung`)
  }
  if (slot < 0 || slot > 15 || delay < 0 || delay > 10000
    || (b.trigger === 'axis' && (!b.control.startsWith('trigger.') || min < 0 || max <= min || max > 100))
    || (b.trigger === 'duration' && (min < 0 || max <= min || max > 30000))
    || (b.trigger === 'sequence' && (!b.control.startsWith('button.') || !prefix.length || prefix.length > 3 || gap < 50 || gap > 5000)))
    throw new Error(tr`Ungültige Belegung`)
  for (const output of b.outputs) {
    const [kind, index] = output.split(':')
    if ((kind === 'macro' && !p.macros[Number(index)]) || (kind === 'layer' && !p.layers[Number(index)]))
      throw new Error(tr`Ungültige Belegung`)
  }
  p.bindings = p.bindings.filter((x) => !(x.control === b.control && x.layer === b.layer && x.trigger === b.trigger && (x.options?.slot ?? 0) === slot && (x.chord ?? null) === (b.chord ?? null)))
  if (b.outputs.length)
    p.bindings.push({
      ...b,
      holdMs: b.trigger === 'hold' ? (b.holdMs ?? 400) : null,
      turboDuty: b.turboHz ? (b.turboDuty ?? 50) : null,
      outputs: b.outputs.map((id) => ({ id, label: label(id) })),
    })
}

function emptyProfile(name: string): ProfileView {
  return {
    id: `p${nextId++}`, revision: 0, name: name.trim() || tr`Neues Profil`,
    layers: [{ name: tr`Basis`, transparent: false }], macros: [], bindings: [], gyro: gyro(), touchpad: touchpad(),
    sticks: [stick(), stick()], notes: [], canUndo: false, canRedo: false,
  }
}

function templateProfile(id: string, name: string, items = templates()) {
  const template = items.find((item) => item.id === id)
  if (!template) throw new Error(tr`Ungültige Profilvorlage`)
  if (!name.trim() || name.trim().length > 60 || /[\x00-\x1f\x7f]/.test(name.trim())) {
    throw new Error(tr`Wähle einen Profilnamen mit 1 bis 60 Zeichen.`)
  }
  const p = emptyProfile(name)
  if (template.mouse) {
    const { side, speed, accel_ms, curve, precision_button } = template.mouse
    p.sticks[side === 'left' ? 0 : 1] = {
      ...stick(), inner_deadzone: 0.15, curve,
      mouse: { speed, accel_ms, precision_button, precision_scale: 0.35 },
    }
  }
  for (const { control, outputs } of template.bindings) {
    writeBinding(p, { control, outputs, layer: 0, trigger: 'press', holdMs: null, toggle: false, turboHz: null, turboDuty: null })
  }
  return p
}

const catalog = new Map<string, { folder?: string; favorite?: boolean }>()
async function xpadderDesktop(): Promise<never> {
  throw new Error(tr`Xpadder-Profile lassen sich in der Desktop-App importieren und exportieren.`)
}

const demoGames: real.SteamGame[] = [
  { appId: 101, name: 'Moonlight Rally', profile: null, cover: false, icon: false },
  { appId: 202, name: 'Neon Summit', profile: null, cover: false, icon: false },
]

function comparisonSource(source: real.ComparisonSource): real.Comparison {
  let profile: ProfileView | undefined
  if (source.kind === 'catalog') {
    if (source.revision !== games.revision) throw new Error(tr`Ungültiger Profilkatalog.`)
    profile = templateProfile(source.id, source.id, localize(games.profiles))
    profile.id = source.id
  } else if (source.kind === 'backup') profile = snapshots.get(source.id)?.find((b) => b.stamp === source.stamp)?.view
  else profile = profiles.get(source.id)
  if (!profile) throw new Error(tr`Profil nicht gefunden`)
  return { profile: structuredClone(profile), fingerprint: JSON.stringify(profile) }
}

function mergeComparison(draft: ProfileView, source: real.ComparisonSource, fingerprint: string, changes: real.Change[]) {
  const other = comparisonSource(source)
  if (fingerprint !== other.fingerprint) throw new Error(tr`Das Profil hat sich geändert. Bitte versuche es erneut.`)
  const incoming = other.profile
  const invalid = () => { throw new Error(tr`Auswahl unvollständig. Prüfe die zugehörigen Ebenen, Makros und Belegungen.`) }
  const removed = new Set<number>()
  const inserted = []
  const deletedLayers: number[] = []
  const deletedMacros: number[] = []
  for (const change of changes) {
    switch (change.kind) {
      case 'binding':
        if (change.before != null) removed.add(change.before)
        if (change.after != null) inserted.push(incoming.bindings[change.after])
        break
      case 'layer': {
        const { index } = change
        if (!incoming.layers[index]) deletedLayers.push(index)
        else if (index > draft.layers.length) invalid()
        else draft.layers[index] = incoming.layers[index]
        break
      }
      case 'macro': {
        const { index } = change
        if (!incoming.macros[index]) deletedMacros.push(index)
        else if (index > draft.macros.length) invalid()
        else if (!draft.macros[index]) draft.macros[index] = incoming.macros[index]
        else {
          draft.macros[index].name = incoming.macros[index].name
          draft.macros[index].repeat = incoming.macros[index].repeat
        }
        break
      }
      case 'step': {
        const { index, step } = change
        const local = draft.macros[index].steps
        const value = incoming.macros[index].steps[step]
        if (value) local[Math.min(step, local.length)] = value
        else delete local[step]
        break
      }
      case 'stick': draft.sticks[change.index] = incoming.sticks[change.index]; break
      case 'radial': draft.radial = incoming.radial; break
      case 'gyro': draft.gyro = incoming.gyro; break
      case 'touchpad': draft.touchpad = incoming.touchpad; break
      case 'timing': draft.timing = incoming.timing; break
      case 'access': draft.oneHandedMs = incoming.oneHandedMs; break
      case 'thresholds': draft.thresholds = incoming.thresholds; break
    }
  }
  for (const [items, indices] of [[draft.layers, deletedLayers], [draft.macros, deletedMacros]] as const) {
    for (const i of indices.reverse()) {
      if (items.length !== i + 1) invalid()
      items.pop()
    }
  }
  for (const m of draft.macros) {
    m.steps = m.steps.filter(Boolean)
    m.durationMs = durationMs(m.steps.map((s) => s.id))
  }
  draft.bindings = [...draft.bindings.filter((_, i) => !removed.has(i)), ...inserted]
  for (const b of draft.bindings) {
    if (!draft.layers[b.layer]) invalid()
    for (const o of b.outputs) {
      const [kind, index] = o.id.split(':')
      if ((kind === 'macro' && !draft.macros[Number(index)]) || (kind === 'layer' && !draft.layers[Number(index)])) invalid()
    }
  }
}

const mock = {
  previewComparison: async (source: real.ComparisonSource) => comparisonSource(source),
  applyComparison: tracked(mergeComparison),
  steamGames: async (): Promise<real.SteamLibrary> => ({
    games: structuredClone(demoGames), warnings: [], automatic: settings.autoProfiles, multiplayer: settings.multiplayer,
  }),
  steamImage: async (_appId: number, _kind: 'cover' | 'icon'): Promise<string | null> => null,
  assignSteam: async (appId: number, profile: string | null) => {
    const game = demoGames.find((g) => g.appId === appId)
    if (game) game.profile = profile
  },
  startSteam: async (_appId: number) => { throw new Error(tr`Im Browser nicht verfügbar`) },
  organizeProfile: async (id: string, changes: { folder?: string; favorite?: boolean }) => {
    catalog.set(id, { ...catalog.get(id), ...changes })
  },
  switchHistory: async (): Promise<real.SwitchEntry[]> => [],
  clearSwitchHistory: async () => {},
  listBackups: async (): Promise<real.Backup[]> => [...snapshots.values()].flatMap((versions) =>
    versions.map(({ stamp, view }) => ({
      id: view.id, name: view.name, stamp, bindings: view.bindings.length, layers: view.layers.length, macros: view.macros.length,
    }))).sort((a, b) => b.stamp - a.stamp),
  restoreBackup: async (id: string, stamp: number, expected: ProfileRef | null) => {
    const view = snapshots.get(id)?.find((b) => b.stamp === stamp)?.view
    if (!view || (expected && id !== expected.id)) throw new Error(tr`Sicherung nicht gefunden`)
    if (!expected) return activate({ ...structuredClone(view), id: `p${nextId++}`, name: tr`${view.name} (Sicherung)` })
    return tracked((draft) => Object.assign(draft, structuredClone(view), {
      revision: draft.revision, canUndo: draft.canUndo, canRedo: draft.canRedo,
    }))(expected)
  },
  listProfiles: async (): Promise<ProfileInfo[]> => [...profiles.values()].map(({ id, name }) => ({ id, name, ...catalog.get(id) })),
  currentProfile: async () => structuredClone(current),
  openProfile: async (id: string, lock = false) => {
    const p = profiles.get(id)
    if (!p) throw new Error(tr`Profil nicht gefunden`)
    if (lock) mockLocked = true
    return activate(p)
  },
  createProfile: async (name: string) => activate(emptyProfile(name)),
  createDesktopProfile: async () => activate(templateProfile('desktop', 'Desktop')),
  saveCatalogProfile: async (id: string, revision: number, name: string) => {
    if (revision !== games.revision) throw new Error(tr`Ungültiger Profilkatalog.`)
    const p = templateProfile(id, name, localize(games.profiles))
    profiles.set(p.id, p)
    return p.id
  },
  createTemplateProfile: async (id: string, name: string) => activate(templateProfile(id, name)),
  duplicateProfile: async (expected: ProfileRef, name: string) => {
    const src = checked(expected)
    return activate({ ...structuredClone(src), id: `p${nextId++}`, name: name || `${src.name} (Kopie)` })
  },
  openProfilesFolder: async () => {},
  undo: async (expected: ProfileRef) => step(expected, undoStack, redoStack),
  redo: async (expected: ProfileRef) => step(expected, redoStack, undoStack),
  renameProfile: tracked((p, name: string) => {
    p.name = name.trim().slice(0, 60)
  }),
  deleteProfile: async (expected: ProfileRef, id: string) => {
    if (checked(expected).id !== id) throw new Error(tr`Das Profil hat sich geändert. Bitte versuche es erneut.`)
    backup(checked(expected))
    profiles.delete(id)
    current = null
    undoStack.length = 0
    redoStack.length = 0
    if (settings.lastProfile === id) settings.lastProfile = null
    if (settings.defaultProfile === id) settings.defaultProfile = null
    settings.rules = settings.rules.filter((rule) => rule.profile !== id)
    return mock.listProfiles()
  },
  importXpadderProfile: xpadderDesktop,
  previewXpadderProfile: xpadderDesktop,
  previewXpadderExport: xpadderDesktop,
  exportXpadderProfile: xpadderDesktop,
  setBinding: tracked((p, binding: BindingInput, back: BindingInput | null = null) => {
    writeBinding(p, binding)
    if (back) writeBinding(p, back)
  }),
  replaceBindings: tracked((p, controls: string[], layer: number, bindings: BindingInput[]) => {
    p.bindings = p.bindings.filter((b) => !(b.layer === layer && controls.includes(b.control)))
    for (const b of bindings) {
      if (!controls.includes(b.control)) throw new Error(tr`Ungültige Belegung`)
      writeBinding(p, { ...b, layer })
    }
  }),
  saveMacro: tracked((p, index: number | null, input: MacroInput) => {
    const m = {
      name: input.name.trim() || `Makro ${(index ?? p.macros.length) + 1}`,
      repeat: input.repeat,
      durationMs: durationMs(input.steps),
      steps: input.steps.map((id) => ({ id, label: stepLabel(id) })),
    }
    if (index === null) p.macros.push(m)
    else p.macros[index] = m
  }),
  setRadial: tracked((p, menus: RadialConfig[]) => {
    p.radial = structuredClone(menus)
  }),
  deleteMacro: tracked((p, index: number) => {
    removeRadialMacro(p.radial ?? [], index)
    p.macros.splice(index, 1)
    p.bindings = p.bindings
      .map((b) => ({
        ...b,
        outputs: b.outputs
          .filter((o) => o.id !== `macro:${index}`)
          .map((o) => {
            const [k, n] = o.id.split(':')
            if (k !== 'macro' || Number(n) < index) return o
            const id = `macro:${Number(n) - 1}`
            return { id, label: label(id) }
          }),
      }))
      .filter((b) => b.outputs.length)
  }),
  addLayer: tracked((p, name: string) => {
    p.layers.push({ name: name.trim() || `Ebene ${p.layers.length + 1}`, transparent: true })
  }),
  updateLayer: tracked((p, index: number, name: string, transparent: boolean) => {
    p.layers[index] = { name: name.trim() || `Ebene ${index + 1}`, transparent: index > 0 && transparent }
  }),
  deleteLayer: tracked((p, index: number) => {
    if (index <= 0) throw new Error(tr`Diese Ebene kann nicht gelöscht werden`)
    p.layers.splice(index, 1)
    p.bindings = p.bindings
      .filter((b) => b.layer !== index)
      .map((b) => ({
        ...b,
        layer: b.layer > index ? b.layer - 1 : b.layer,
        outputs: b.outputs
          .filter((o) => !o.id.startsWith(`layer:${index}:`))
          .map((o) => {
            const [k, l, m] = o.id.split(':')
            if (k !== 'layer' || Number(l) < index) return o
            const id = `layer:${Number(l) - 1}:${m}`
            return { id, label: label(id) }
          }),
      }))
      .filter((b) => b.outputs.length)
  }),
  setOneHanded: tracked((p, windowMs: number | null) => {
    p.oneHandedMs = windowMs
  }),
  setGyro: tracked((p, g: GyroConfig) => {
    p.gyro = structuredClone(g)
  }),
  setTouchpad: tracked((p, t: TouchpadConfig) => {
    p.touchpad = structuredClone(t)
  }),
  setStick: tracked((p, side: StickSide, s: StickConfig) => {
    p.sticks[side === 'left' ? 0 : 1] = structuredClone(s)
  }),
  setEnabled: async (enabled: boolean) => ({ enabled, hasMapping: true, locked: mockLocked, elevated: false }),
  setPreferredDevice: async (key: string | null) => {
    settings.preferredDevice = key
  },
  openSteamControllerSettings: async () => {},
  setLanguage: async (_english: boolean) => {},
  oskToggle: async () => {
    window.open('/#osk', 'osk', 'width=940,height=330')
  },
  restartElevated: async () => {
    throw new Error(tr`Im Browser nicht verfügbar`)
  },
  onElevationNeeded: async (cb: (exe: string | null) => void) => {
    const t = setTimeout(() => cb('taskmgr.exe'), 1500)
    return () => clearTimeout(t)
  },
  setProfileLock: async (locked: boolean) => {
    mockLocked = locked
    return { enabled: false, hasMapping: true, locked, elevated: false }
  },
  onAutoSwitched: async (_cb: (s: AutoSwitch) => void) => () => {},
  getSettings: async () => structuredClone(settings),
  saveSettings: async (s: Settings) => {
    settings = { ...structuredClone(s), lastProfile: settings.lastProfile }
    return structuredClone(settings)
  },
  ruleWindows: async (): Promise<real.RuleWindow[]> => [
    { path: 'C:\\Games\\eldenring.exe', title: 'ELDEN RING', class: 'Game', steamProfile: null },
    { path: 'C:\\Games\\eldenring.exe', title: 'ELDEN RING Launcher', class: 'Launcher', steamProfile: null },
  ],
  previewRules: async (rules: real.Rule[], target: real.RuleWindow) => rules.flatMap((rule, i) => {
    const exe = rule.exe.trim().toLowerCase()
    const path = target.path.toLowerCase()
    const cls = target.class.toLowerCase()
    const title = target.title.toLowerCase()
    return rule.enabled && exe && (exe === path || exe === path.split(/[\\/]/).pop())
      && (!rule.windowClass?.trim() || rule.windowClass.trim().toLowerCase() === cls)
      && (!rule.excludeClass?.trim() || rule.excludeClass.trim().toLowerCase() !== cls)
      && title.includes(rule.titleContains.trim().toLowerCase())
      && (!rule.excludeTitle?.trim() || !title.includes(rule.excludeTitle.trim().toLowerCase())) ? [i] : []
  }),
  recentApps: async () => ['eldenring.exe', 'firefox.exe', 'vlc.exe'],
  getStatus: async () => ({ enabled: false, hasMapping: current !== null, locked: mockLocked, elevated: false }),
  onProfileChanged: async (_cb: (p: ProfileView) => void) => () => {},
  onStatus: async (_cb: (s: Status) => void) => () => {},
  onSwitchPending: async (_cb: (name: string | null) => void) => () => {},
}

let settings: Settings = {
  multiplayer: false,
  players: [],
  closeToTray: true,
  enableOnStart: true,
  autostart: false,
  lastProfile: null,
  autoProfiles: true,
  defaultProfile: null,
  rules: [{ exe: 'eldenring.exe', titleContains: '', profile: 'demo', enabled: true }],
  panic: { enabled: true, buttons: ['button.back', 'button.start'], holdMs: 1000, hotkey: 'Ctrl+Alt+Pause' },
  switchDelayMs: 700,
  waitForIdle: true,
  ignoreApps: [],
  autostartElevated: false,
  preferredDevice: null,
  steamHintDismissed: false,
  controllerNav: true,
  overlayPosition: 'off',
  layerRumble: false,
}

export const api = real.inTauri ? real : mock
