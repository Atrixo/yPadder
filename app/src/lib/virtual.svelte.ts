import { invoke } from '@tauri-apps/api/core'
import { tr } from './i18n'
import { api } from './api'
import { inTauri, type DeviceView, type Status } from './tauri'
import { toast } from './toasts.svelte'

export const padButtons = [
  'south', 'east', 'west', 'north', 'left_shoulder', 'right_shoulder', 'back', 'start',
  'left_stick', 'right_stick', 'dpad_up', 'dpad_down', 'dpad_left', 'dpad_right',
].map((id) => `button.${id}`)

export interface VirtualGroup {
  keys: string[]
  buttons: Record<string, string>
  swapSticks: boolean
  invertLeftY: boolean
  invertRightY: boolean
  swapTriggers: boolean
  rumble: boolean
}

export interface VirtualConfig {
  groups: VirtualGroup[]
}

interface VirtualStatus {
  session: number | null
  active: boolean
  busy: boolean
  driver: boolean
  hidhide: boolean
  slots: number[]
  error: string | null
  config: VirtualConfig | null
}

const key = 'ypadder.virtual.v1'
export const newGroup = (): VirtualGroup => ({
  keys: [], buttons: {}, swapSticks: false, invertLeftY: false, invertRightY: false, swapTriggers: false, rumble: false,
})

export function loadGroups(): VirtualGroup[] {
  try {
    const raw = JSON.parse(localStorage.getItem(key) ?? 'null') as VirtualConfig | null
    if (!raw || !Array.isArray(raw.groups) || ![1, 2].includes(raw.groups.length)) return [newGroup()]
    const used = new Set<string>()
    return raw.groups.map((g) => {
      if (!Array.isArray(g.keys) || !g.buttons || typeof g.buttons !== 'object') throw new Error()
      const row = newGroup()
      for (const id of g.keys) {
        if (typeof id !== 'string' || !id || used.has(id)) throw new Error()
        used.add(id)
        row.keys.push(id)
      }
      for (const id of padButtons) {
        const output = g.buttons[id]
        if (output && output !== id && padButtons.includes(output)) row.buttons[id] = output
      }
      row.swapSticks = g.swapSticks === true
      row.swapTriggers = g.swapTriggers === true
      row.invertLeftY = g.invertLeftY === true
      row.invertRightY = g.invertRightY === true
      row.rumble = g.rumble === true
      return row
    })
  } catch {
    return [newGroup()]
  }
}

export function storeGroups(groups: VirtualGroup[]) {
  try {
    localStorage.setItem(key, JSON.stringify({ groups }))
    return true
  } catch {
    return false
  }
}

export function eligible(device: DeviceView) {
  return !!device.key && !device.setup?.choices.length && !device.setup?.needsSetup
}

export const padBus = $state<{
  status: VirtualStatus | null
  operation: 'start' | 'stop' | null
  error: string
  offline: boolean
}>({ status: null, operation: null, error: '', offline: false })

export function waitingForPads() {
  const status = padBus.status
  return !!padBus.operation || !!status?.busy || !!(status?.active &&
    (padBus.offline || status.session == null || !status.config || !status.slots.length || status.config.groups.length !== status.slots.length))
}

let request = 0
let checking = false

export async function refreshPads() {
  if (!inTauri) return
  const serial = ++request
  checking = true
  try {
    const status = await invoke<VirtualStatus>('virtual_status')
    if (serial !== request) return
    if ((padBus.status?.active || padBus.status?.busy) && !status.active && !status.busy && status.error) toast(status.error, 'error')
    padBus.status = status
    padBus.offline = false
  } catch {
    if (serial === request) padBus.offline = true
  } finally {
    if (serial === request) checking = false
  }
}

export function watchPads() {
  if (!inTauri) return
  void refreshPads()
  const timer = setInterval(() => {
    if (!checking && !padBus.operation && (padBus.status?.active || padBus.status?.busy || padBus.offline)) void refreshPads()
  }, 1000)
  const focus = () => { if (!padBus.operation) void refreshPads() }
  window.addEventListener('focus', focus)
  return () => {
    clearInterval(timer)
    window.removeEventListener('focus', focus)
  }
}

export async function setOutputEnabled(enabled: boolean): Promise<Status> {
  const status = padBus.status
  if (waitingForPads()) throw new Error(tr`Verbindung wird geändert …`)
  if (!status?.active) return api.setEnabled(enabled)
  const session = status.session
  if (session == null) throw new Error(tr`Status unbekannt`)
  let response: Status
  try {
    response = await invoke<Status>('set_virtual_enabled', { session, enabled })
  } finally {
    await refreshPads()
  }
  if (!padBus.status?.active || padBus.status.session !== session || waitingForPads()) {
    throw new Error(tr`Die virtuelle Verbindung hat gewechselt. Prüfe die Spielerplätze.`)
  }
  return response
}

export async function connectPads(groups: VirtualGroup[]) {
  if (padBus.operation || padBus.status?.busy || padBus.status?.active || !padBus.status?.driver || padBus.offline) return
  const config: VirtualConfig = { groups: $state.snapshot(groups) }
  padBus.operation = 'start'
  padBus.error = ''
  ++request
  try {
    await invoke('start_virtual', { config })
  } catch (e) {
    padBus.error = String(e)
  } finally {
    await refreshPads()
    padBus.operation = null
  }
}

export async function disconnectPads() {
  if (padBus.operation) return
  padBus.operation = 'stop'
  padBus.error = ''
  ++request
  try {
    await invoke('stop_virtual')
  } catch (e) {
    padBus.error = String(e)
    toast(tr`Trennen fehlgeschlagen · ${padBus.error}`, 'error')
  } finally {
    await refreshPads()
    padBus.operation = null
  }
}
