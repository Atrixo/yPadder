import { invoke } from '@tauri-apps/api/core'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { getCurrentWindow } from '@tauri-apps/api/window'

export const inTauri = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window

export interface OutputView {
  id: string
  label: string
}

export type TriggerId = 'press' | 'tap' | 'hold' | 'double_tap' | 'release' | 'triple_tap' | 'sequence' | 'duration' | 'axis'

export interface TriggerOptions {
  slot?: number
  min?: number
  max?: number
  prefix?: string[]
  gap?: number
  cycle?: boolean
  delay?: number
}

export type RepeatId = 'once' | 'while_held' | 'toggle'

export interface StepView {
  id: string
  label: string
}

export interface MacroView {
  name: string
  repeat: RepeatId
  durationMs: number
  steps: StepView[]
}

export interface MacroInput {
  name: string
  repeat: RepeatId
  steps: string[]
}

export interface LayerView {
  name: string
  transparent: boolean
}

export interface BindingView {
  snippet?: string
  actionName?: string
  note?: string
  control: string
  layer: number
  chord?: string | null
  trigger: TriggerId
  options?: TriggerOptions
  holdMs: number | null
  toggle: boolean
  turboHz: number | null
  turboDuty: number | null
  outputs: OutputView[]
}

export interface BindingInput {
  snippet?: string
  actionName?: string
  note?: string
  control: string
  layer: number
  chord?: string | null
  trigger: TriggerId
  options?: TriggerOptions
  holdMs: number | null
  toggle: boolean
  turboHz: number | null
  turboDuty: number | null
  outputs: string[]
}

export interface MouseConfig {
  speed: number
  accel_ms: number
  precision_button?: string | null
  precision_scale: number
  spring?: boolean
  spring_range?: number
  spring_window?: boolean
}

export interface StickConfig {
  inner_deadzone: number
  outer_deadzone: number
  anti_deadzone: number
  shape: 'radial' | 'axial'
  diagonal_overlap: number
  curve: number
  curve_points?: [number, number][] | null
  mouse?: MouseConfig | null
}

export type StickSide = 'left' | 'right'

export interface AimConfig {
  turn: number
  ads_turn: number
  calibrated: boolean
  flick: boolean
  menu: string
}

export interface GyroConfig {
  aim?: AimConfig
  enabled: boolean
  speed: number
  deadzone: number
  activation: string
  horizontal: 'yaw' | 'roll'
  invert_x: boolean
  invert_y: boolean
}

export interface TouchpadConfig {
  gestures?: boolean
  enabled: boolean
  speed: number
  tap_click: boolean
  scroll: boolean
}

export interface ProfileRef {
  id: string
  revision: number
}

export interface ProfileView extends ProfileRef {
  selection?: { source: 'opened' | 'restored' | 'rule' | 'steam' | 'default'; number?: number }
  radial?: import('./radial').RadialConfig[]
  name: string
  layers: LayerView[]
  macros: MacroView[]
  bindings: BindingView[]
  oneHandedMs?: number | null
  timing?: [number, number, number]
  thresholds?: [number, number]
  sticks: [StickConfig, StickConfig]
  gyro: GyroConfig
  touchpad: TouchpadConfig
  notes: string[]
  canUndo: boolean
  canRedo: boolean
}

export type ComparisonSource = { kind: 'profile'; id: string }
  | { kind: 'backup'; id: string; stamp: number }
  | { kind: 'catalog'; id: string; revision: number }

export type Change = { kind: 'binding'; before: number | null; after: number | null }
  | { kind: 'layer' | 'macro' | 'stick'; index: number }
  | { kind: 'step'; index: number; step: number }
  | { kind: 'gyro' | 'touchpad' | 'radial' | 'timing' | 'thresholds' | 'access' }

export interface Comparison {
  profile: ProfileView
  fingerprint: string
}

export const previewComparison = (source: ComparisonSource) => invoke<Comparison>('preview_comparison', { source })
export const applyComparison = (expected: ProfileRef, source: ComparisonSource, fingerprint: string, changes: Change[]) =>
  invoke<ProfileView>('apply_comparison', { expected, source, fingerprint, changes })

export interface Backup {
  id: string
  name: string | null
  stamp: number
  bindings: number
  layers: number
  macros: number
}

export interface SteamGame {
  appId: number
  name: string
  profile: string | null
  cover: boolean
  icon: boolean
}

export interface SteamLibrary {
  games: SteamGame[]
  warnings: string[]
  automatic: boolean
  multiplayer: boolean
}

export const steamGames = () => invoke<SteamLibrary>('steam_games')
export const assignSteam = (appId: number, profile: string | null) => invoke<void>('assign_steam', { appId, profile })
export const startSteam = (appId: number) => invoke<void>('start_steam', { appId })
export async function steamImage(appId: number, kind: 'cover' | 'icon'): Promise<string | null> {
  const data = await invoke<ArrayBuffer>('steam_image', { appId, kind })
  if (!data.byteLength) return null
  const head = new Uint8Array(data)[0]
  const type = head === 0xff ? 'image/jpeg' : head === 0x89 ? 'image/png' : head === 0x52 ? 'image/webp' : 'image/x-icon'
  return new Promise((resolve) => {
    const reader = new FileReader()
    reader.onload = () => resolve(String(reader.result))
    reader.onerror = () => resolve(null)
    reader.readAsDataURL(new Blob([data], { type }))
  })
}

export interface SwitchEntry {
  steamAppId?: number | null
  stamp: number
  exe: string
  target: string | null
  rule: number | null
  reason: 'ignored' | 'locked' | 'unmatched' | 'current' | 'pending' | 'waiting' | 'switched' | 'failed' | 'cancelled' | 'unavailable'
}

export const switchHistory = () => invoke<SwitchEntry[]>('switch_history')
export const clearSwitchHistory = () => invoke<void>('clear_switch_history')
export const listBackups = () => invoke<Backup[]>('list_backups')
export const restoreBackup = (id: string, stamp: number, expected: ProfileRef | null) =>
  invoke<ProfileView>('restore_backup', { id, stamp, expected })

export const organizeProfile = (id: string, changes: { folder?: string; favorite?: boolean }) =>
  invoke<void>('organize_profile', { id, ...changes })

export interface ProfileInfo {
  folder?: string
  favorite?: boolean
  id: string
  name: string
}

export interface Status {
  enabled: boolean
  hasMapping: boolean
  locked: boolean
  elevated: boolean
}

export interface AutoSwitch {
  revision: number
  from: string | null
  fromName: string | null
  toName: string
  exe: string
}

export interface ControllerChoice {
  key: string
  name: string
  icon: string
  number: number
}

export interface ControllerCapture {
  buttons: boolean[]
  axes: number[]
  hats: number[]
}

export interface DeviceView {
  dualsense?: {
    link: 'usb' | 'bluetooth'
    active: boolean
    armed: boolean
    failed: boolean
    resetPending: boolean
  } | null
  setup?: {
    needsSetup: boolean
    choices: ControllerChoice[]
    pressed: boolean
    extras: string[]
    capture: ControllerCapture | null
  }
  player?: { id: string; profile: string; layer: number; running: boolean } | null
  instance?: number
  preferred?: boolean
  identity?: 'serial' | 'path' | 'slot'
  vendorId?: number | null
  productId?: number | null
  connection?: 'wired' | 'wireless' | 'bluetooth' | 'unknown'
  rumble?: boolean
  battery?: {
    windowsReported?: boolean
    status: 'unknown' | 'wired' | 'battery' | 'charging' | 'charged'
    percent: number | null
    level: 'empty' | 'low' | 'medium' | 'full' | null
  }
  key: string
  name: string
  family: string
  active: boolean
}

export interface LivePayload {
  layerOrder?: number[]
  multiplayer?: boolean
  turnMeter?: [number, number] | null
  mappingName?: string | null
  layerName?: string | null
  resolvedNow?: boolean
  delivery?: { submitted: number; accepted: number; cursorAttempts: number; cursorMoves: number }
  lastDelivery?: LivePayload['delivery'] | null
  configuring?: boolean
  calibrating?: boolean
  calibration?: import('./calibration').CalibrationStatus | null
  backend: string
  resolvedActions: { control: string; outputs: string[]; layer?: number | null; chord?: string | null; overridesBase?: boolean }[]
  outputError: string | null
  device: string | null
  family?: string | null
  buttons: string[]
  leftStick: [number, number]
  rightStick: [number, number]
  leftTrigger: number
  rightTrigger: number
  enabled: boolean
  layer: number
  tickRate: number
  devices: DeviceView[]
  pinned: boolean
  steam: boolean
  osk?: boolean
  gyro: [number, number, number]
  touch: [number, number, number][]
  hasGyro: boolean
  hasTouchpad: boolean
  dualLink?: boolean
}

export interface Rule {
  exe: string
  titleContains: string
  windowClass?: string
  excludeClass?: string
  excludeTitle?: string
  profile: string
  enabled: boolean
}

export interface RuleWindow {
  path: string
  title: string
  class: string
  steamProfile: string | null
}

export const ruleWindows = () => invoke<RuleWindow[]>('rule_windows')
export const previewRules = (rules: Rule[], target: RuleWindow) => invoke<number[]>('preview_rules', { rules, target })

export interface PanicSettings {
  enabled: boolean
  buttons: string[]
  holdMs: number
  hotkey: string | null
}

export interface PlayerAssignment {
  key: string
  name: string
  profile: string
  layerRumble: boolean
}

export interface Settings {
  multiplayer: boolean
  players: PlayerAssignment[]
  portable?: boolean
  closeToTray: boolean
  enableOnStart: boolean
  autostart: boolean
  lastProfile: string | null
  autoProfiles: boolean
  defaultProfile: string | null
  rules: Rule[]
  panic: PanicSettings
  switchDelayMs: number
  waitForIdle: boolean
  ignoreApps: string[]
  autostartElevated: boolean
  preferredDevice: string | null
  steamHintDismissed: boolean
  controllerNav: boolean
  overlayPosition: 'off' | 'topLeft' | 'topRight' | 'bottomLeft' | 'bottomRight'
  layerRumble: boolean
}

export const getSettings = () => invoke<Settings>('get_settings')
export const saveSettings = (settings: Settings) => invoke<Settings>('save_settings', { new: settings })
export const recentApps = () => invoke<string[]>('recent_apps')
export const currentProfile = () => invoke<ProfileView | null>('current_profile')
export const getStatus = () => invoke<Status>('status')

export const onProfileChanged = (cb: (p: ProfileView) => void) =>
  listen<ProfileView>('profile-changed', (e) => cb(e.payload))
export interface OskInput {
  kind: string
  dir: string | null
}

export const oskText = (text: string) => invoke<void>('osk_text', { text })
export const oskKey = (code: string, shift: boolean, ctrl: boolean) => invoke<void>('osk_key', { code, shift, ctrl })
export const oskToggle = () => invoke<void>('osk_toggle')
export const onOskInput = (cb: (i: OskInput) => void) => listen<OskInput>('osk-input', (e) => cb(e.payload))
export const saveCatalogProfile = (id: string, revision: number, name: string) =>
  invoke<string>('save_catalog_profile', { id, revision, name })

export const createTemplateProfile = (id: string, name: string) => invoke<ProfileView>('create_template_profile', { id, name })
export const createDesktopProfile = () => invoke<ProfileView>('create_desktop_profile')
export const setPreferredDevice = (key: string | null) => invoke<void>('set_preferred_device', { key })
export const openSteamControllerSettings = () => invoke<void>('open_steam_controller_settings')
export const restartElevated = () => invoke<void>('restart_elevated')
export const onElevationNeeded = (cb: (exe: string | null) => void) =>
  listen<{ exe: string | null }>('elevation-needed', (e) => cb(e.payload.exe))
export const setProfileLock = (locked: boolean) => invoke<Status>('set_profile_lock', { locked })
export const onAutoSwitched = (cb: (s: AutoSwitch) => void) => listen<AutoSwitch>('auto-switched', (e) => cb(e.payload))
export const onSwitchPending = (cb: (name: string | null) => void) =>
  listen<{ name: string | null }>('switch-pending', (e) => cb(e.payload.name))
export const onStatus = (cb: (s: Status) => void) => listen<Status>('status', (e) => cb(e.payload))

export const listProfiles = () => invoke<ProfileInfo[]>('list_profiles')
export const openProfile = (id: string, lock = false) => invoke<ProfileView>('open_profile', { id, lock })
export const createProfile = (name: string) => invoke<ProfileView>('create_profile', { name })
export const duplicateProfile = (expected: ProfileRef, name: string) =>
  invoke<ProfileView>('duplicate_profile', { expected, name })
export const openProfilesFolder = () => invoke<void>('open_profiles_folder')
export const undo = (expected: ProfileRef) => invoke<ProfileView>('undo', { expected })
export const redo = (expected: ProfileRef) => invoke<ProfileView>('redo', { expected })
export const replaceBindings = (expected: ProfileRef, controls: string[], layer: number, bindings: BindingInput[]) =>
  invoke<ProfileView>('replace_bindings', { expected, controls, layer, bindings })
export const renameProfile = (expected: ProfileRef, name: string) => invoke<ProfileView>('rename_profile', { expected, name })
export const deleteProfile = (expected: ProfileRef, id: string) => invoke<ProfileInfo[]>('delete_profile', { expected, id })
export const setLanguage = (english: boolean) => invoke<void>('set_language', { english })
export const setBinding = (expected: ProfileRef, binding: BindingInput, back: BindingInput | null = null) =>
  invoke<ProfileView>('set_binding', { expected, binding, back })
export const setOneHanded = (expected: ProfileRef, windowMs: number | null) =>
  invoke<ProfileView>('set_one_handed', { expected, windowMs })
export const setGyro = (expected: ProfileRef, gyro: GyroConfig) => invoke<ProfileView>('set_gyro', { expected, gyro })
export const setRadial = (expected: ProfileRef, menus: import('./radial').RadialConfig[]) =>
  invoke<ProfileView>('set_radial', { expected, menus })
export const setTouchpad = (expected: ProfileRef, touchpad: TouchpadConfig) =>
  invoke<ProfileView>('set_touchpad', { expected, touchpad })
export const setStick = (expected: ProfileRef, side: StickSide, stick: StickConfig) =>
  invoke<ProfileView>('set_stick', { expected, side, stick })
export const saveMacro = (expected: ProfileRef, index: number | null, input: MacroInput) =>
  invoke<ProfileView>('save_macro', { expected, index, input })
export const deleteMacro = (expected: ProfileRef, index: number) => invoke<ProfileView>('delete_macro', { expected, index })
export const addLayer = (expected: ProfileRef, name: string) => invoke<ProfileView>('add_layer', { expected, name })
export const updateLayer = (expected: ProfileRef, index: number, name: string, transparent: boolean) =>
  invoke<ProfileView>('update_layer', { expected, index, name, transparent })
export const deleteLayer = (expected: ProfileRef, index: number) => invoke<ProfileView>('delete_layer', { expected, index })
export const setEnabled = (enabled: boolean) => invoke<Status>('set_enabled', { enabled })

export interface XpadderSummary {
  sets: { number: number; name: string; count: number; entries: string[] }[]
  notes: string[]
  original: boolean
}

export const previewXpadderProfile = (bytes: number[], set: number) =>
  invoke<XpadderSummary>('preview_xpadder_profile', { bytes, set })

export const previewXpadderExport = (expected: ProfileRef) =>
  invoke<XpadderSummary>('preview_xpadder_export', { expected })

export const exportXpadderProfile = (expected: ProfileRef, original: boolean) =>
  invoke<boolean>('export_xpadder_profile', { expected, original })

export async function importXpadderProfile(bytes: number[], name: string, set = 1): Promise<ProfileView> {
  return invoke<ProfileView>('import_xpadder_profile', { bytes, name, set })
}

export function onLive(cb: (p: LivePayload) => void): Promise<UnlistenFn> {
  return listen<LivePayload>('live', (e) => cb(e.payload))
}

export function snake(button: string): string {
  return button
    .replace('DPad', 'Dpad')
    .replace(/([a-z])([A-Z])/g, '$1_$2')
    .toLowerCase()
}

export const windowControls = {
  minimize: () => (inTauri ? getCurrentWindow().minimize() : Promise.resolve()),
  toggleMaximize: () => (inTauri ? getCurrentWindow().toggleMaximize() : Promise.resolve()),
  close: () => (inTauri ? getCurrentWindow().close() : Promise.resolve()),
}
