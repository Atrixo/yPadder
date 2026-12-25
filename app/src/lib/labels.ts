import { lang, tr } from './i18n'
import { family, live } from './live.svelte'
import type { BindingView, OutputView, ProfileView } from './tauri'

export const CONTROL_NAMES: Record<string, string> = {
  'button.south': tr`Taste A`,
  'button.east': tr`Taste B`,
  'button.west': tr`Taste X`,
  'button.north': tr`Taste Y`,
  'button.left_shoulder': tr`Schulter LB`,
  'button.right_shoulder': tr`Schulter RB`,
  'button.back': tr`Ansicht`,
  'button.start': tr`Menü`,
  'button.left_stick': tr`Linker Stick (Klick)`,
  'button.right_stick': tr`Rechter Stick (Klick)`,
  'button.dpad_up': tr`Steuerkreuz hoch`,
  'button.dpad_down': tr`Steuerkreuz runter`,
  'button.dpad_left': tr`Steuerkreuz links`,
  'button.dpad_right': tr`Steuerkreuz rechts`,
  'trigger.left': tr`Trigger LT`,
  'trigger.right': tr`Trigger RT`,
  'stick.left': tr`Linker Stick`,
  'stick.right': tr`Rechter Stick`,
  gyro: tr`Gyro (Bewegungssensor)`,
  touchpad: 'Touchpad',
  'button.touchpad': tr`Touchpad-Klick`,
  'touch.tap.left': tr`Links tippen`,
  'touch.tap.center': tr`Mittig tippen`,
  'touch.tap.right': tr`Rechts tippen`,
  'touch.swipe.up': tr`Nach oben wischen`,
  'touch.swipe.down': tr`Nach unten wischen`,
  'touch.swipe.left': tr`Nach links wischen`,
  'touch.swipe.right': tr`Nach rechts wischen`,
}

const SHORT_DEFAULT: Record<string, string> = {
  'button.south': 'A',
  'button.east': 'B',
  'button.west': 'X',
  'button.north': 'Y',
  'button.back': tr`Ansicht`,
  'button.start': tr`Menü`,
  'button.left_shoulder': 'LB',
  'button.right_shoulder': 'RB',
  'trigger.left': 'LT',
  'trigger.right': 'RT',
}

const SHORT_BY: Record<string, Record<string, string>> = {
  playstation: {
    'button.south': '✕',
    'button.east': '○',
    'button.west': '□',
    'button.north': '△',
    'button.back': 'Create',
    'button.start': 'Options',
    'button.left_shoulder': 'L1',
    'button.right_shoulder': 'R1',
    'trigger.left': 'L2',
    'trigger.right': 'R2',
  },
  nintendo: {
    'button.south': 'B',
    'button.east': 'A',
    'button.west': 'Y',
    'button.north': 'X',
    'button.back': '−',
    'button.start': '+',
    'button.left_shoulder': 'L',
    'button.right_shoulder': 'R',
    'trigger.left': 'ZL',
    'trigger.right': 'ZR',
  },
}

export function shortName(id: string, family: string | null | undefined): string | null {
  return SHORT_BY[family ?? '']?.[id] ?? SHORT_DEFAULT[id] ?? null
}

export function controlName(id: string, family: string | null | undefined): string {
  const s = SHORT_BY[family ?? '']?.[id]
  if (!s) return CONTROL_NAMES[id] ?? id
  if (id.startsWith('trigger.')) return `Trigger ${s}`
  if (id.endsWith('_shoulder')) return tr`Schulter ${s}`
  return tr`Taste ${s}`
}

const BADGE: Record<string, string> = {
  'button.back': '⧉',
  'button.start': '☰',
  'button.left_stick': 'L3',
  'button.right_stick': 'R3',
  'button.dpad_up': '↑',
  'button.dpad_down': '↓',
  'button.dpad_left': '←',
  'button.dpad_right': '→',
  'stick.left': 'LS',
  'stick.right': 'RS',
  gyro: 'G',
  touchpad: 'TP',
  'button.touchpad': 'TP',
}

export function badgeName(id: string, family: string | null | undefined): string {
  if (id.startsWith('touch.')) return 'TP'
  return SHORT_BY[family ?? '']?.[id] ?? BADGE[id] ?? SHORT_DEFAULT[id] ?? '?'
}

export function buttonName(id: string, family: string | null | undefined): string {
  if (id === 'button.left_stick') return 'L3'
  if (id === 'button.right_stick') return 'R3'
  if (id === 'button.touchpad') return 'Touchpad'
  return shortName(id, family) ?? controlName(id, family)
}

export const FAMILY_LABEL: Record<string, string> = {
  xbox: 'Xbox',
  playstation: 'PS',
  nintendo: 'Switch',
  steam: 'Steam',
}

export const PRESS_IDS = Object.keys(CONTROL_NAMES).filter((id) => id.startsWith('button.') || id.startsWith('trigger.'))

export const EXTRA_IDS: string[] = []
for (const [prefix, count, start] of [['left_paddle', 2, 1], ['right_paddle', 2, 1], ['misc', 6, 1], ['extra', 22, 11]] as const) {
  for (let i = start; i < count + start; i++) {
    const id = 'button.' + prefix + i
    EXTRA_IDS.push(id)
    CONTROL_NAMES[id] = prefix === 'left_paddle' ? tr`Rücktaste links ${i}` : prefix === 'right_paddle' ? tr`Rücktaste rechts ${i}` : prefix === 'misc' ? tr`Zusatztaste ${i}` : tr`Xpadder-Taste ${i}`
    BADGE[id] = ({ left_paddle: 'L', right_paddle: 'R', misc: 'M', extra: 'X' })[prefix] + i
  }
}
CONTROL_NAMES['button.guide'] = 'Guide'
BADGE['button.guide'] = 'G'

export function extraIds(profile?: ProfileView | null) {
  const available = live.devices.find((d) => d.active)?.setup?.extras ?? []
  return EXTRA_IDS.filter((id) => available.includes(id) || profile?.bindings.some((b) => b.control === id))
}

export function pressIds(profile?: ProfileView | null) {
  return [...PRESS_IDS, ...extraIds(profile)]
}

const KEY_SHORT: Record<string, string> = {
  'Pfeil ↑': '↑',
  'Pfeil ↓': '↓',
  'Pfeil ←': '←',
  'Pfeil →': '→',
  ArrowUp: '↑',
  ArrowDown: '↓',
  ArrowLeft: '←',
  ArrowRight: '→',
}

const LABEL_EN: Record<string, string> = {
  Textbaustein: 'Text snippet',
  Rücktaste: 'Backspace',
  'Strg links': 'Left Ctrl',
  'Strg rechts': 'Right Ctrl',
  'Shift links': 'Left Shift',
  'Shift rechts': 'Right Shift',
  Leertaste: 'Space',
  Feststell: 'Caps Lock',
  Rollen: 'Scroll Lock',
  'Num ,': 'Num .',
  Druck: 'Print Screen',
  Pos1: 'Home',
  Ende: 'End',
  'Bild ↑': 'Page Up',
  'Bild ↓': 'Page Down',
  Einfg: 'Insert',
  Entf: 'Delete',
  'Pfeil ↑': 'Arrow ↑',
  'Pfeil ↓': 'Arrow ↓',
  'Pfeil ←': 'Arrow ←',
  'Pfeil →': 'Arrow →',
  'Win links': 'Left Win',
  'Win rechts': 'Right Win',
  Menü: 'Menu',
  Lautlos: 'Mute',
  Leiser: 'Volume down',
  Lauter: 'Volume up',
  Stopp: 'Stop',
  'Titel zurück': 'Previous track',
  'Titel vor': 'Next track',
  'Browser zurück': 'Browser back',
  'Browser vor': 'Browser forward',
  'Neu laden': 'Refresh',
  Startseite: 'Browser home',
  'Linke Maustaste': 'Left mouse button',
  'Rechte Maustaste': 'Right mouse button',
  'Mittlere Maustaste': 'Middle mouse button',
  'Maustaste 4': 'Mouse button 4',
  'Maustaste 5': 'Mouse button 5',
  Bildschirmtastatur: 'On-screen keyboard',
}

export function backendLabel(label: string): string {
  if (lang !== 'en') return label
  return LABEL_EN[label] ?? label.replace(/^Mausrad /, 'Wheel ').replace(/^Maus /, 'Mouse ')
}

export function rumbleLabel(id: string): string | null {
  if (!id.startsWith('action:rumble:')) return null
  const [, , strength, ms] = id.split(':')
  return tr`Vibration ${strength} % · ${ms} ms`
}

export function outputText(profile: ProfileView | null, o: OutputView): string {
  const rumble = rumbleLabel(o.id)
  if (rumble) return rumble
  const [kind, a, b] = o.id.split(':')
  if (kind === 'macro') return `▶ ${profile?.macros[Number(a)]?.name ?? `Makro ${Number(a) + 1}`}`
  if (kind === 'action' && a === 'keyboard') return tr`⌨ Bildschirmtastatur`
  if (kind === 'layer') {
    const name = profile?.layers[Number(a)]?.name ?? `Ebene ${Number(a) + 1}`
    if (b === 'hold') return tr`${name} halten`
    if (b === 'toggle') return tr`${name} umschalten`
    return Number(a) === 0 ? tr`Zurück zu ${name}` : tr`Zu ${name} wechseln`
  }
  return backendLabel(o.label)
}

function shortText(profile: ProfileView | null, o: OutputView): string {
  if (o.id.startsWith('move:')) return tr`Maus`
  return KEY_SHORT[o.label] ?? outputText(profile, o)
}

const TRIGGER_ORDER = ['press', 'tap', 'hold', 'double_tap', 'triple_tap', 'release', 'duration', 'sequence', 'axis']

function bindingsOf(profile: ProfileView, control: string, layer: number): BindingView[] {
  return profile.bindings
    .filter((b) => b.control === control && b.layer === layer && b.outputs.length)
    .sort((a, b) => Number(!!a.chord) - Number(!!b.chord) || TRIGGER_ORDER.indexOf(a.trigger) - TRIGGER_ORDER.indexOf(b.trigger))
}

export interface Summary {
  text: string
  inherited: boolean
  muted?: boolean
}

export function gyroRole(profile: ProfileView, control: string): 'hold' | 'unless' | null {
  if (!profile.gyro.enabled) return null
  const [mode, button] = profile.gyro.activation.split(':')
  return button === control && (mode === 'hold' || mode === 'unless') ? mode : null
}

export function summary(profile: ProfileView | null, control: string, layer: number): Summary | null {
  if (!profile) return null
  if (control === 'gyro') {
    if (profile.gyro.aim?.flick && !profile.gyro.enabled) return { text: 'Flick Stick', inherited: false }
    if (!profile.gyro.enabled) return { text: tr`aus`, inherited: false, muted: true }
    const mode = profile.gyro.activation.split(':')[0]
    return { text: mode === 'hold' ? tr`Maus (halten)` : mode === 'unless' ? tr`Maus (mit Pause)` : tr`Maus`, inherited: false }
  }
  if (control === 'touchpad') {
    const click = layerSummary(profile, 'button.touchpad', layer)
    const parts = [profile.touchpad.gestures ? tr`Gesten` : profile.touchpad.enabled ? tr`Trackpad` : null, click ? `Klick: ${click}` : null].filter(Boolean)
    return parts.length ? { text: parts.join(' · '), inherited: false } : { text: tr`aus`, inherited: false, muted: true }
  }
  const role = gyroRole(profile, control)
  const tag = role === 'hold' ? tr`Gyro (halten)` : role === 'unless' ? tr`Gyro-Pause` : null
  const own = layerSummary(profile, control, layer)
  if (own) return { text: tag ? tr`${own} · Gyro` : own, inherited: false }
  if (layer > 0 && profile.layers[layer]?.transparent) {
    const base = layerSummary(profile, control, 0)
    if (base) return { text: tag ? tr`${base} · Gyro` : base, inherited: true }
  }
  return tag ? { text: tag, inherited: false } : null
}

export function hasOwn(profile: ProfileView, control: string, layer: number): boolean {
  const controls = control.startsWith('stick.') ? ['up', 'right', 'down', 'left'].map((d) => `${control}.${d}`) : [control]
  return profile.bindings.some((b) => b.layer === layer && controls.includes(b.control) && b.outputs.length)
}

const TRIGGER_TEXT: Record<string, string> = {
  press: tr`Solange gedrückt`,
  tap: tr`Kurz tippen`,
  double_tap: tr`Doppelt tippen`,
  triple_tap: tr`Dreifachtipp`,
  release: tr`Loslassen`,
}

export function behaviour(profile: ProfileView, control: string, layer: number): string[] {
  const list = bindingsOf(profile, control, layer)
  const lines = list.map((b) => {
    let when = b.trigger === 'hold' ? tr`Ab ${b.holdMs ?? 400} ms halten` : TRIGGER_TEXT[b.trigger]
    if (b.trigger === 'duration') when = tr`Druckdauer ${b.options?.min}–${b.options?.max} ms`
    if (b.trigger === 'axis') when = tr`Triggerbereich ${b.options?.min}–${b.options?.max} %`
    if (b.trigger === 'sequence') when = [...(b.options?.prefix ?? []), b.control].map((id) => buttonName(id, family())).join(' → ')
    const text = b.outputs.map((o) => outputText(profile, o)).join(b.options?.cycle ? ' → ' : ' + ')
    return b.chord ? tr`Mit ${buttonName(b.chord, family())} gehalten: ${text} (statt der normalen Belegung)` : `${when}: ${text}`
  })
  const has = (t: string) => list.some((b) => b.trigger === t && !b.chord)
  if (has('press') && has('hold')) lines.push(tr`Bei langem Druck wirken „Drücken“ und „Halten“ zusammen.`)
  if (has('triple_tap') && (has('tap') || has('double_tap'))) lines.push(tr`Einzel- und Doppeltipp warten kurz auf einen weiteren Tipp.`)
  else if (has('tap') && has('double_tap')) lines.push(tr`„Tippen“ wartet kurz, ob ein zweiter Tipp folgt.`)
  return lines
}

export interface Activator {
  control: string
  chord?: string | null
  trigger: string
  slot: number
  layer: number
  mode: string
  label: string
}

export function activators(profile: ProfileView, target: number, family: string | null = null): Activator[] {
  const modes: Record<string, string> = { hold: tr`halten`, toggle: tr`umschalten`, switch: tr`wechseln` }
  const out: Activator[] = []
  for (const b of profile.bindings) {
    for (const o of b.outputs) {
      const [kind, l, mode] = o.id.split(':')
      if (kind !== 'layer' || Number(l) !== target) continue
      const on = profile.layers[b.layer]?.name ?? ''
      out.push({
        control: b.control,
        chord: b.chord ?? null,
        trigger: b.trigger,
        slot: b.options?.slot ?? 0,
        layer: b.layer,
        mode,
        label: `${b.chord ? `${buttonName(b.chord, family)} + ` : ''}${controlName(b.control, family)} ${modes[mode] ?? mode}${b.layer ? ` (auf ${on})` : ''}`,
      })
    }
  }
  return out
}

export function layerSummary(profile: ProfileView, control: string, layer: number): string | null {
  if (control.startsWith('stick.')) {
    const side = control === 'stick.right' ? 1 : 0
    if (profile.sticks[side].mouse) return profile.sticks[side].mouse?.spring ? tr`Maus (Spring)` : tr`Maus`
    const dirs = ['up', 'left', 'down', 'right'].map((d) => {
      const b = bindingsOf(profile, `${control}.${d}`, layer)[0]
      return b ? shortText(profile, b.outputs[0]) : null
    })
    if (dirs.every((d) => d === null)) return null
    const keys = dirs.map((d) => d ?? '·')
    if (keys.join('') === 'WASD') return 'WASD'
    if (keys.join('') === '↑←↓→') return tr`Pfeiltasten`
    if (keys.every((k) => k === tr`Maus`)) return tr`Maus`
    return keys.join(' ')
  }
  const list = bindingsOf(profile, control, layer)
  if (!list.length) return null
  const first = list[0]
  const keys = first.actionName || first.outputs.map((o) => shortText(profile, o)).join(first.options?.cycle ? ' → ' : ' + ')
  const text = first.chord ? `${buttonName(first.chord, family())}+: ${keys}` : keys
  const more = list.length - 1
  return more > 0 ? `${text}  +${more}` : text
}
