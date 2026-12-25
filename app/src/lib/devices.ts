import { tr } from './i18n'
import type { DeviceView } from './tauri'

export function deviceLabel(d: DeviceView, devices: DeviceView[]) {
  const matches = devices.filter((x) => x.name === d.name)
  if (matches.length < 2) return d.name
  const rank = matches.filter((x) => x.key < d.key).length + 1
  return `${d.name} · ${rank}`
}

export function powerLabel(d: DeviceView) {
  const b = d.battery
  if (!b || b.status === 'unknown') return tr`Akku unbekannt`
  if (b.status === 'wired') return tr`Kabelbetrieb`
  const percent = b.percent != null && b.percent >= 0 && b.percent <= 100 ? `${b.percent} %` : ''
  if (b.status === 'charging') return [tr`Lädt`, percent].filter(Boolean).join(' · ')
  if (b.status === 'charged') return [tr`Geladen`, percent].filter(Boolean).join(' · ')
  if (percent) return percent
  switch (b.level) {
    case 'empty': return tr`Akku leer`
    case 'low': return tr`Akku niedrig`
    case 'medium': return tr`Akku mittel`
    case 'full': return tr`Akku voll`
    default: return tr`Akkubetrieb`
  }
}

export function connectionLabel(d: DeviceView) {
  if (d.dualsense) return d.dualsense.link === 'usb' ? 'USB' : 'Bluetooth'
  switch (d.connection) {
    case 'wired': return tr`Kabel`
    case 'wireless': return tr`Funk`
    case 'bluetooth': return 'Bluetooth'
    default: return tr`Nicht gemeldet`
  }
}
