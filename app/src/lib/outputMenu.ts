import { tr } from './i18n'
import { formatDuration } from './macro'
import type { ProfileView } from './tauri'

const SPECIAL: [string, string][] = [
  ['key:Escape', 'Esc'],
  ['key:Tab', 'Tab'],
  ['key:MetaLeft', tr`Windows-Taste`],
  ['key:ContextMenu', tr`Kontextmenü-Taste`],
  ['key:PrintScreen', tr`Druck`],
  ['key:CapsLock', tr`Feststelltaste`],
  ['key:AudioVolumeUp', tr`Lauter`],
  ['key:AudioVolumeDown', tr`Leiser`],
  ['key:AudioVolumeMute', tr`Ton aus`],
  ['key:MediaPlayPause', 'Wiedergabe/Pause'],
  ['key:MediaTrackNext', tr`Nächster Titel`],
  ['key:MediaTrackPrevious', tr`Vorheriger Titel`],
]
const FKEYS: [string, string][] = Array.from({ length: 12 }, (_, i) => [`key:F${i + 13}`, `F${i + 13}`])

function mouseOptions(dir: string, isStick: boolean): [string, string][] {
  return [
    ['mouse:left', tr`Linke Maustaste`],
    ['mouse:right', tr`Rechte Maustaste`],
    ['mouse:middle', tr`Mittlere Maustaste`],
    ['mouse:x1', tr`Maustaste 4`],
    ['mouse:x2', tr`Maustaste 5`],
    ['wheel:up', tr`Mausrad hoch`],
    ['wheel:down', tr`Mausrad runter`],
    ...(isStick
      ? ([[`move:${dir}:1200`, tr`Maus in Stickrichtung bewegen`]] as [string, string][])
      : ([
          ['move:up:1200', tr`Maus nach oben bewegen`],
          ['move:down:1200', tr`Maus nach unten bewegen`],
          ['move:left:1200', tr`Maus nach links bewegen`],
          ['move:right:1200', tr`Maus nach rechts bewegen`],
        ] as [string, string][])),
  ]
}

export function layerLabel(profile: ProfileView, id: string): string | null {
  const [kind, l, mode] = id.split(':')
  if (kind === 'macro') return profile?.macros[Number(l)]?.name ?? tr`Makro ${Number(l) + 1}`
  if (kind !== 'layer') return null
  const name = profile.layers[Number(l)]?.name ?? tr`Ebene ${Number(l) + 1}`
  if (mode === 'hold') return tr`${name} halten`
  if (mode === 'toggle') return tr`${name} umschalten`
  return Number(l) === 0 ? tr`Zurück zu ${name}` : tr`Zu ${name} wechseln`
}

function layerOptions(profile: ProfileView, layer: number): [string, string][] {
  const opts: [string, string][] = []
  profile.layers.forEach((_, i) => {
    if (i === layer) return
    if (i === 0) {
      opts.push(['layer:0:switch', layerLabel(profile, 'layer:0:switch')!])
      return
    }
    for (const m of ['hold', 'toggle', 'switch']) opts.push([`layer:${i}:${m}`, layerLabel(profile, `layer:${i}:${m}`)!])
  })
  return opts
}

export function menuGroups(profile: ProfileView, layer: number, dir: string, isStick: boolean) {
  return [
    { title: tr`Maus`, items: mouseOptions(dir, isStick) },
    {
      title: tr`Makro`,
      items: [
        ...profile.macros.map((m, i) => [`macro:${i}`, `${m.name} · ${formatDuration(m.durationMs)}`] as [string, string]),
        ['new', tr`+ Neues Makro …`] as [string, string],
      ],
    },
    { title: tr`Ebene wechseln`, items: profile.layers.length > 1 ? layerOptions(profile, layer) : [] },
    { title: tr`Aktionen`, items: [['action:keyboard', tr`Bildschirmtastatur ein/aus`], ['action:rumble:40:180', tr`Vibration`]] as [string, string][] },
    { title: tr`Sondertasten`, items: SPECIAL, collapsed: true },
    { title: tr`F13 bis F24`, items: FKEYS, collapsed: true },
  ]
}
