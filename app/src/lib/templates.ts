import catalog from './templates.json'
import games from '../../../library/games.json'
import { lang, tr } from './i18n'
import { backendLabel, controlName } from './labels'
import type { ProfileInfo } from './tauri'

export interface TemplateOptions {
  library?: boolean
  appId?: number
  onsubmitProfile?: () => void
  oncompare?: (id: string) => void
  suggestedName?: string
  oncreated?: (id: string) => void
}

export const sections = [
  { id: 'desktop', title: tr`Desktop` },
  { id: 'genre', title: tr`Genres` },
  { id: 'game', title: tr`Spiele` },
]

export function templates() {
  return localize([...catalog, ...games.profiles.filter((p) => p.featured)])
}

export type GameCatalog = typeof games

export function localize(items: typeof catalog) {
  return items.map(({ id, section, title, summary, mouse, bindings }) => ({
    id, section, title: title[lang], summary: summary[lang],
    mouse: mouse && { ...mouse, action: mouse.action[lang] },
    bindings: bindings.map(({ control, outputs, action }) => ({ control, outputs: [...outputs], action: action[lang] })),
  }))
}

export type ProfileTemplate = ReturnType<typeof templates>[number]

export function recommend(items: ProfileTemplate[], game?: string) {
  const title = game?.trim().toLowerCase()
  if (!title) return items[0]
  return items.find((item) => item.title.toLowerCase() === title)
    ?? items.find((item) => item.section === 'game' && title.startsWith(item.title.toLowerCase() + ' '))
    ?? items.find((item) => item.section === 'genre')
    ?? items[0]
}

export function suggestName(name: string, profiles: ProfileInfo[]): string {
  const shorten = (value: string, length: number) => value.slice(0, length).replace(/[\ud800-\udbff]$/, '').trimEnd()
  const base = shorten(name.trim(), 60)
  const used = new Set(profiles.map((p) => p.name.trim().toLowerCase()))
  let next = base
  for (let i = 2; used.has(next.toLowerCase()); i++) {
    const suffix = ` (${i})`
    next = shorten(base, 60 - suffix.length) + suffix
  }
  return next
}

const arrows: Record<string, string> = { up: '↑', down: '↓', left: '←', right: '→' }
const named: Record<string, string> = {
  'key:ControlLeft': 'Strg links',
  'key:ShiftLeft': 'Shift links',
  'key:MetaLeft': 'Win links',
  'key:Escape': 'Esc',
  'key:Space': 'Leertaste',
  'key:ContextMenu': 'Menü',
  'key:BrowserBack': 'Browser zurück',
  'key:BrowserForward': 'Browser vor',
  'key:MediaPlayPause': 'Play/Pause',
  'key:MediaTrackPrevious': 'Titel zurück',
  'key:MediaTrackNext': 'Titel vor',
  'key:AudioVolumeUp': 'Lauter',
  'key:AudioVolumeDown': 'Leiser',
  'key:AudioVolumeMute': 'Lautlos',
  'mouse:left': 'Linke Maustaste',
  'mouse:right': 'Rechte Maustaste',
  'mouse:middle': 'Mittlere Maustaste',
  'action:keyboard': 'Bildschirmtastatur',
}

export function outputName(id: string) {
  if (named[id]) return backendLabel(named[id])
  if (id.startsWith('wheel:')) return backendLabel('Mausrad ' + arrows[id.slice(6)])
  if (id.startsWith('key:Arrow')) return backendLabel('Pfeil ' + arrows[id.slice(9).toLowerCase()])
  return id.replace(/^key:(Key|Digit)?/, '')
}

export function controlLabel(id: string, family: string | null) {
  const [kind, side, dir] = id.split('.')
  return kind === 'stick' && dir
    ? controlName('stick.' + side, family) + ' ' + arrows[dir]
    : controlName(id, family)
}

export function actions(template: ProfileTemplate, family: string | null) {
  const rows: { control: string; action: string; output: string }[] = []
  const mouse = template.mouse
  if (mouse) {
    rows.push({ control: controlName('stick.' + mouse.side, family), action: mouse.action, output: tr`Maus` + ' · ' + mouse.speed + ' px/s' })
    if (mouse.precision_button) rows.push({ control: controlName(mouse.precision_button, family), action: tr`Präzise zielen`, output: '35 %' })
  }
  for (const b of template.bindings) {
    const control = controlLabel(b.control, family)
    rows.push({ control, action: b.action, output: b.outputs.map(outputName).join(' + ') })
  }
  return rows
}
