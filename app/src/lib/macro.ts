import { lang, tr } from './i18n'
import type { RepeatId } from './tauri'

export const TAP_MS = 30

export const REPEATS: [RepeatId, string, string][] = [
  ['once', tr`Einmal`, tr`Läuft einmal pro Druck ab`],
  ['while_held', tr`Solange gehalten`, tr`Wiederholt sich, bis die Taste losgelassen wird`],
  ['toggle', tr`Ein/Aus`, tr`Startet beim ersten Druck, stoppt beim nächsten`],
]

const KEY_NAMES: Record<string, string> = {
  Space: tr`Leertaste`,
  Enter: 'Enter',
  Escape: 'Esc',
  Backspace: tr`Rücktaste`,
  Tab: 'Tab',
  ShiftLeft: tr`Shift links`,
  ShiftRight: tr`Shift rechts`,
  ControlLeft: tr`Strg links`,
  ControlRight: tr`Strg rechts`,
  AltLeft: 'Alt',
  AltRight: tr`Alt Gr`,
  ArrowUp: '↑',
  ArrowDown: '↓',
  ArrowLeft: '←',
  ArrowRight: '→',
}

const MOUSE_NAMES: Record<string, string> = {
  left: tr`Linke Maustaste`,
  right: tr`Rechte Maustaste`,
  middle: tr`Mittlere Maustaste`,
  x1: tr`Maustaste 4`,
  x2: tr`Maustaste 5`,
}

const ARROWS: Record<string, string> = { up: '↑', right: '→', down: '↓', left: '←' }

export function keyLabel(id: string): string {
  const [kind, name] = id.split(':')
  if (kind === 'mouse') return MOUSE_NAMES[name] ?? name
  if (kind === 'key') return KEY_NAMES[name] ?? name.replace(/^Key|^Digit|^Numpad/, (m) => (m === 'Numpad' ? 'Num ' : ''))
  return id
}

export function stepLabel(id: string): string {
  const [kind, ...rest] = id.split(':')
  const arg = rest.join(':')
  if (kind === 'down') return tr`${keyLabel(arg)} drücken`
  if (kind === 'up') return tr`${keyLabel(arg)} loslassen`
  if (kind === 'tap') return tr`${keyLabel(arg)} tippen`
  if (kind === 'wait') return tr`${arg} ms warten`
  if (kind === 'move') return tr`Maus um ${rest[0]}, ${rest[1]} bewegen`
  if (kind === 'wheel') return tr`Mausrad ${ARROWS[arg] ?? arg}`
  return id
}

export function durationMs(steps: string[]): number {
  return steps.reduce((sum, id) => {
    const [kind, v] = id.split(':')
    if (kind === 'wait') return sum + Number(v)
    if (kind === 'tap') return sum + TAP_MS
    return sum
  }, 0)
}

export function formatDuration(ms: number): string {
  return ms < 1000 ? `${ms} ms` : `${(ms / 1000).toLocaleString(lang, { minimumFractionDigits: 2, maximumFractionDigits: 2, useGrouping: false })} s`
}
