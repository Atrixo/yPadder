import { tr } from './i18n'
import { controlLabel } from './templates'
import type { BindingView, ProfileView } from './tauri'

export interface Finding {
  fact: string
  advice: string
  bindings?: BindingView[]
  layer?: number
}

export function bindingConflicts(profile: ProfileView, family: string | null): Finding[] {
  const found: Finding[] = []
  const assignments = new Map<string, BindingView[]>()
  const byOutput = profile.layers.map(() => new Map<string, Map<string, BindingView[]>>())
  const base: BindingView[] = []
  const title = (layer: number) => profile.layers[layer]?.name ?? tr`Ebene ${layer + 1}`
  const name = (id: string) => controlLabel(id, family)
  function register(group: Map<string, BindingView[]>, source: string, binding: BindingView) {
    const list = group.get(source) ?? []
    list.push(binding)
    group.set(source, list)
  }
  for (const binding of profile.bindings) {
    if (!binding.outputs.length) continue
    const { control, layer, chord, outputs } = binding
    const source = chord ? `${name(chord)} + ${name(control)}` : name(control)
    const label = `${title(layer)} · ${source}`
    if (control.startsWith('stick.') && profile.sticks[control.startsWith('stick.left.') ? 0 : 1].mouse) {
      found.push({ bindings: [binding], layer, fact: tr`${label} ist im Mausmodus belegt.`, advice: tr`Im Mausmodus bleiben Richtungsbelegungen inaktiv. Wähle im Stick-Editor den Tastenmodus, um sie zu verwenden.` })
      continue
    }
    if (layer === 0) base.push(binding)
    const key = `${layer}:${control}:${chord ?? ''}`
    const group = assignments.get(key) ?? []
    group.push(binding)
    assignments.set(key, group)
    const ids = new Set(outputs.map((o) => o.id))
    if (ids.size < outputs.length) {
      found.push({ bindings: [binding], layer, fact: tr`${label} enthält dieselbe Ausgabe mehrfach.`, advice: tr`Entferne die doppelte Ausgabe und teste die Belegung erneut.` })
    }
    for (const id of ids) {
      const controls = byOutput[layer]?.get(id) ?? new Map<string, BindingView[]>()
      register(controls, source, binding)
      byOutput[layer]?.set(id, controls)
    }
  }
  for (const group of assignments.values()) {
    if (group.length < 2) continue
    const { layer, control, chord } = group[0]
    const label = `${title(layer)} · ${chord ? name(chord) + ' + ' : ''}${name(control)}`
    const triggers = new Set(group.map((b) => b.trigger))
    const variants = new Set(group.map((b) => [b.trigger, b.options?.min, b.options?.max, b.options?.prefix?.join('>')].join(':')))
    if (variants.size < group.length) {
      found.push({ bindings: group, layer, fact: tr`${label} hat denselben Auslöser mehrfach.`, advice: tr`Prüfe die Auslöser in dieser Ebene und entferne unerwünschte Einträge.` })
    }
    for (const trigger of ['duration', 'axis']) {
      const ranges = group.filter((b) => b.trigger === trigger)
      const overlap = ranges.filter((b) => ranges.some((other) => b !== other
        && (b.options?.min ?? 0) < (other.options?.max ?? 0)
        && (other.options?.min ?? 0) < (b.options?.max ?? 0)))
      if (overlap.length && variants.size === group.length) {
        found.push({ bindings: overlap, layer, fact: tr`${label} hat überlappende Bereiche.`, advice: tr`Prüfe die Unter- und Obergrenzen der Auslöser.` })
      }
    }
    if (triggers.has('press') && triggers.has('hold')) {
      found.push({ bindings: group, layer, fact: tr`${label} nutzt Drücken und Halten.`, advice: tr`Bei langem Druck wirken beide Belegungen. Verwende Tippen und Halten für getrennte Aktionen.` })
    }
  }
  for (const [layer, outputs] of byOutput.entries()) {
    if (layer > 0 && profile.layers[layer].transparent) {
      for (const binding of base) {
        const { control, chord, outputs: inherited } = binding
        if (assignments.has(`${layer}:${control}:`) || assignments.has(`${layer}:${control}:${chord ?? ''}`)) continue
        const source = chord ? `${name(chord)} + ${name(control)}` : name(control)
        for (const { id } of inherited) {
          const group = outputs.get(id)
          if (group) register(group, source, binding)
        }
      }
    }
    for (const [id, controls] of outputs) {
      if (controls.size < 2) continue
      found.push({
        bindings: [...controls.values()].flat(),
        layer,
        fact: `${title(layer)} · ${[...controls.keys()].join(' / ')} → ${id}`,
        advice: tr`Mehrere Eingaben führen zur gleichen Ausgabe. Falls das unbeabsichtigt ist, ändere eine der Belegungen.`,
      })
    }
  }
  return found
}
