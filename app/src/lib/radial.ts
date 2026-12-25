import { tr } from './i18n'
import { keyLabel } from './macro'
import type { ProfileView } from './tauri'

export interface RadialConfig {
  name: string
  activation: string
  stick: 'left' | 'right'
  sectors: { label: string; outputs: string[] }[]
}

export interface MenuView {
  name: string
  labels: string[]
  selected: number | null
}

export function radialLabel(id: string, profile: ProfileView) {
  if (id.startsWith('macro:')) return profile.macros[Number(id.split(':')[1])]?.name ?? tr`Makro`
  if (id === 'action:keyboard') return tr`Bildschirmtastatur`
  if (id.startsWith('wheel:')) return { up: tr`Mausrad hoch`, down: tr`Mausrad runter`, left: '←', right: '→' }[id.slice(6)] ?? id
  return keyLabel(id)
}

export function removeRadialMacro(menus: RadialConfig[], index: number) {
  for (const menu of menus) {
    for (const sector of menu.sectors) {
      sector.outputs = sector.outputs.filter((id) => id !== `macro:${index}`).map((id) => {
        const [kind, n] = id.split(':')
        return kind === 'macro' && Number(n) > index ? `macro:${Number(n) - 1}` : id
      })
    }
  }
}
