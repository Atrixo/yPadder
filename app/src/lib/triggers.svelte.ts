import { tr } from './i18n'
import { confirm } from './confirm.svelte'
import type { BindingInput, BindingView, ProfileView, TriggerId, TriggerOptions } from './tauri'

const TRIGGERS: [TriggerId, string, string][] = [
  ['press', tr`Drücken`, tr`solange gedrückt`],
  ['tap', tr`Tippen`, tr`kurz antippen`],
  ['hold', tr`Halten`, tr`nach Haltezeit`],
  ['double_tap', tr`Doppeltipp`, tr`zweimal schnell`],
  ['triple_tap', tr`Dreifachtipp`, tr`dreimal schnell`],
  ['release', tr`Loslassen`, tr`beim Loslassen`],
  ['duration', tr`Druckdauer`, tr`beim Loslassen`],
  ['sequence', tr`Tastenfolge`, tr`nacheinander`],
  ['axis', tr`Triggerbereich`, tr`im Bereich`],
]
const ORDER = TRIGGERS.map(([t]) => t)
const multiple = (t: TriggerId) => t === 'duration' || t === 'axis' || t === 'sequence'

export function key(b: BindingView) {
  return `${b.layer}|${b.control}|${b.chord ?? ''}|${b.trigger}|${b.options?.slot ?? 0}`
}

export function input(b: BindingView, patch: Partial<BindingInput> = {}): BindingInput {
  return {
    snippet: b.snippet,
    actionName: b.actionName,
    note: b.note,
    control: b.control,
    layer: b.layer,
    chord: b.chord ?? null,
    trigger: b.trigger,
    holdMs: b.holdMs,
    options: { ...b.options, prefix: b.options?.prefix ? [...b.options.prefix] : undefined },
    toggle: b.toggle,
    turboHz: b.turboHz,
    turboDuty: b.turboDuty,
    outputs: b.outputs.map((o) => o.id),
    ...patch,
  }
}

export function triggerName(t: TriggerId) {
  return TRIGGERS.find(([x]) => x === t)?.[1] ?? t
}

export function triggerHint(t: TriggerId) {
  return TRIGGERS.find(([x]) => x === t)?.[2] ?? ''
}

export function createTriggers(
  getProfile: () => ProfileView | null,
  getLayer: () => number,
  update: (binding: BindingInput) => Promise<void>,
  onreplace: (controls: string[], bindings: BindingInput[], source: ProfileView) => Promise<void>,
) {
  const profile = $derived(getProfile())
  const layer = $derived(getLayer())
  let drafts = $state<Record<string, BindingView>>({})

  let holdDraft = $state<Record<string, number>>({})

  function empty(control: string, trigger: TriggerId, chord: string | null = null): BindingView {
    const holdMs = trigger === 'hold' ? (holdDraft[`${layer}|${control}`] ?? 400) : null
    return { control, layer, chord, trigger, holdMs, toggle: false, turboHz: null, turboDuty: null, outputs: [] }
  }

  function setHold(b: BindingView, v: number) {
    if (v < 100 || v > 5000) return
    holdDraft[`${b.layer}|${b.control}`] = v
    if (b.outputs.length) void update(input(b, { holdMs: v }))
  }

  function cardsOf(control: string): BindingView[] {
    const cards = profile?.bindings.filter((b) => b.control === control && b.layer === layer) ?? []
    const used = new Set(cards.map(key))
    for (const draft of [empty(control, 'press'), ...Object.values(drafts)]) {
      if (draft.control !== control || draft.layer !== layer || used.has(key(draft))) continue
      cards.push(draft)
      used.add(key(draft))
    }
    return cards.sort((a, b) => Number(!!a.chord) - Number(!!b.chord) || (a.chord ?? '').localeCompare(b.chord ?? '') || ORDER.indexOf(a.trigger) - ORDER.indexOf(b.trigger) || (a.options?.slot ?? 0) - (b.options?.slot ?? 0))
  }

  function setOptions(b: BindingView, patch: TriggerOptions) {
    const options = { ...b.options, ...patch }
    if (!b.outputs.length) {
      drafts[key(b)] = { ...b, options }
      return
    }
    void update(input({ ...b, options }))
  }

  async function addCard(control: string, id: string) {
    const chord = id.startsWith('chord:') ? id.slice(6) : null
    const t = chord ? 'press' : id as TriggerId
    const draft = empty(control, t, chord)
    if (multiple(t)) {
      const existing = cardsOf(control).filter((b) => b.trigger === t && !b.chord)
      const slot = Array.from({ length: 16 }, (_, i) => i).find((i) => !existing.some((b) => (b.options?.slot ?? 0) === i))
      if (slot === undefined) return
      if (t === 'sequence') {
        draft.options = { slot, prefix: [control === 'button.south' ? 'button.east' : 'button.south'], gap: 350 }
      } else {
        const step = t === 'axis' ? 50 : 250
        const end = t === 'axis' ? 100 : 30_000
        const last = Math.max(0, ...existing.map((b) => b.options?.max ?? 0))
        const min = last >= end ? 0 : last
        draft.options = { slot, min, max: Math.min(min + step, end) }
      }
    }
    drafts[key(draft)] = draft
    if (!profile || !['hold', 'double_tap', 'triple_tap'].includes(t)) return
    const mine = profile.bindings.filter((b) => b.control === control && b.layer === layer)
    const press = mine.find((b) => !b.chord && b.trigger === 'press' && b.outputs.length)
    if (!press || mine.some((b) => !b.chord && b.trigger === 'tap')) return
    const source = profile
    const ok = await confirm(
      tr`„Drücken“ in „Tippen“ umwandeln?`,
      tr`„Drücken“ reagiert sofort bei jedem Druck. „Tippen“ wartet auf einen kurzen Einzeldruck und lässt sich so von „${triggerName(t)}“ unterscheiden.`,
      tr`Umwandeln`,
      tr`Beide behalten`,
      false,
    )
    if (!ok) return
    const items = mine.filter((b) => b.outputs.length).map((b) => (b === press ? input(b, { trigger: 'tap' }) : input(b)))
    await onreplace([control], items, source)
  }

  function dropTrigger(b: BindingView) {
    delete drafts[key(b)]
    if (b.outputs.length) void update(input(b, { outputs: [] }))
  }

  function freeTriggers(control: string): [TriggerId, string, string][] {
    const cards = cardsOf(control).filter((b) => !b.chord)
    return TRIGGERS.filter(([t]) => {
      if (control.startsWith('touch.') && (t === 'hold' || t === 'duration')) return false
      if (t === 'axis' && !control.startsWith('trigger.')) return false
      if (t === 'sequence' && !control.startsWith('button.')) return false
      return cards.filter((b) => b.trigger === t).length < (multiple(t) ? 16 : 1)
    })
  }

  return { cardsOf, setHold, setOptions, addCard, dropTrigger, freeTriggers }
}
