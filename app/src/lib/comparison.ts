import { tr } from './i18n'
import { outputText } from './labels'
import { REPEATS, stepLabel } from './macro'
import { controlLabel } from './templates'
import { key, triggerName } from './triggers.svelte'
import type { BindingView, Change, LayerView, MacroView, ProfileView } from './tauri'

export interface Diff {
  change: Change
  label: string
  before: string
  after: string
}

export function sourceLabel(b: BindingView, family: string | null) {
  const name = (id: string) => controlLabel(id, family)
  return [b.chord, b.control].filter((v): v is string => !!v).map(name).join(' + ')
}

export function bindingLabel(profile: ProfileView, b: BindingView, family: string | null) {
  const options = b.options
  return [
    b.actionName,
    b.outputs.map((o) => outputText(profile, o)).join(options?.cycle ? ' → ' : ' + '),
    b.holdMs && `${b.holdMs} ms`,
    options?.min != null && `${options.min}–${options.max} ${b.trigger === 'axis' ? '%' : 'ms'}`,
    options?.prefix?.map((id) => controlLabel(id, family)).join(' → '),
    options?.gap && `${options.gap} ms`,
    options?.delay && tr`Verzögerung ${options.delay} ms`,
    b.toggle && tr`Einrasten`,
    b.turboHz && `${b.turboHz} Hz · ${b.turboDuty ?? 50} %`,
    options?.cycle && tr`Reihum`,
    b.note,
  ].filter(Boolean).join(' · ')
}

function bindingSignature(b: BindingView) {
  const o = b.options
  return JSON.stringify([b.snippet ?? '', b.actionName ?? '', b.note ?? '', b.outputs.map((output) => output.id),
    b.holdMs, !!b.toggle, b.turboHz, b.turboDuty, o?.min, o?.max, o?.prefix, o?.gap, o?.delay, !!o?.cycle])
}

function layerName(l?: LayerView) {
  return l ? [l.name, l.transparent && tr`Übernimmt von der Basis`].filter(Boolean).join(' · ') : ''
}

function macroName(m?: MacroView) {
  return m ? m.name + ' · ' + REPEATS.find(([id]) => id === m.repeat)?.[1] : ''
}

const indices = (a: unknown[], b: unknown[]) => Array.from({ length: Math.max(a.length, b.length) }, (_, i) => i)

export function differences(current: ProfileView, other: ProfileView, family: string | null) {
  const groups: { title: string; rows: Diff[] }[] = []
  const add = (title: string, rows: Diff[]) => { if (rows.length) groups.push({ title, rows }) }
  const slots = (p: ProfileView) => new Map(p.bindings.map((b, i) => [key(b), i]))
  const left = slots(current)
  const right = slots(other)
  const all = new Set([...left.keys(), ...right.keys()])
  for (const index of indices(current.layers, other.layers)) {
    const rows: Diff[] = []
    const before = layerName(current.layers[index])
    const after = layerName(other.layers[index])
    const title = tr`Ebene ${index + 1}` + ' · ' + (current.layers[index]?.name ?? other.layers[index].name)
    if (before !== after) rows.push({ change: { kind: 'layer', index }, label: tr`Ebene`, before, after })
    for (const slot of all) {
      const i = left.get(slot)
      const j = right.get(slot)
      const a = i == null ? undefined : current.bindings[i]
      const b = j == null ? undefined : other.bindings[j]
      const item = a ?? b
      if (!item || item.layer !== index) continue
      if (a && b && bindingSignature(a) === bindingSignature(b)) continue
      let one = a ? bindingLabel(current, a, family) : ''
      let two = b ? bindingLabel(other, b, family) : ''
      if (a?.snippet) one += ' · ' + a.snippet
      if (b?.snippet) two += ' · ' + b.snippet
      if (one === two && a && b) {
        one += ' · ' + a.outputs.map((o) => o.id).join(' + ')
        two += ' · ' + b.outputs.map((o) => o.id).join(' + ')
      }
      const label = sourceLabel(item, family) + ' · ' + triggerName(item.trigger) + (item.options?.slot ? ' #' + (item.options.slot + 1) : '')
      rows.push({ change: { kind: 'binding', before: i ?? null, after: j ?? null }, label, before: one, after: two })
    }
    add(title, rows)
  }
  for (const index of indices(current.macros, other.macros)) {
    const a = current.macros[index]
    const b = other.macros[index]
    const rows: Diff[] = []
    const title = tr`Makro ${index + 1}` + ' · ' + (a?.name ?? b.name)
    if (!a || !b) {
      const details = (m?: MacroView) => m ? [macroName(m), ...m.steps.map((s, i) => `${i + 1}. ${stepLabel(s.id)}`)].join('\n') : ''
      rows.push({ change: { kind: 'macro', index }, label: tr`Makro`, before: details(a), after: details(b) })
    } else {
      if (macroName(a) !== macroName(b)) rows.push({ change: { kind: 'macro', index }, label: tr`Makro`, before: macroName(a), after: macroName(b) })
      for (const step of indices(a.steps, b.steps)) {
        const one = a.steps[step]?.id
        const two = b.steps[step]?.id
        if (one !== two) rows.push({ change: { kind: 'step', index, step }, label: tr`Schritt ${step + 1}`, before: one ? stepLabel(one) : '', after: two ? stepLabel(two) : '' })
      }
    }
    add(title, rows)
  }
  const rows: Diff[] = []
  function compare(change: Change, label: string, a: unknown, b: unknown) {
    if (JSON.stringify(a) === JSON.stringify(b)) return
    const render = (v: unknown) => Array.isArray(v)
      ? v.map((item) => typeof item === 'object' ? JSON.stringify(item) : String(item)).join(' · ')
      : Object.entries(v as object).filter(([k]) => JSON.stringify((a as Record<string, unknown>)[k]) !== JSON.stringify((b as Record<string, unknown>)[k]))
        .map(([k, value]) => k.replaceAll('_', ' ') + ' · ' + JSON.stringify(value)).join('\n')
    rows.push({ change, label, before: render(a), after: render(b) })
  }
  for (const index of [0, 1]) compare({ kind: 'stick', index }, controlLabel(index ? 'stick.right' : 'stick.left', family), current.sticks[index], other.sticks[index])
  compare({ kind: 'radial' }, tr`Radialmenüs`, current.radial ?? [], other.radial ?? [])
  compare({ kind: 'gyro' }, tr`Gyro (Bewegungssensor)`, current.gyro, other.gyro)
  compare({ kind: 'touchpad' }, 'Touchpad', current.touchpad, other.touchpad)
  if ((current.oneHandedMs ?? null) !== (other.oneHandedMs ?? null)) {
    const status = (p: ProfileView) => p.oneHandedMs ? p.oneHandedMs + ' ms' : tr`Aus`
    rows.push({ change: { kind: 'access' }, label: tr`Einhandmodus`, before: status(current), after: status(other) })
  }
  compare({ kind: 'thresholds' }, tr`Trigger links / rechts`, current.thresholds ?? [], other.thresholds ?? [])
  compare({ kind: 'timing' }, tr`Tippen / Doppeltipp / Impuls (ms)`, current.timing ?? [], other.timing ?? [])
  add(tr`Einstellungen`, rows)
  return groups
}
