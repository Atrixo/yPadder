import { api } from './api'
import { confirm } from './confirm.svelte'
import { tr } from './i18n'
import type { Activator } from './labels'
import type { Backup, BindingInput, Change, ComparisonSource, GyroConfig, MacroInput, TouchpadConfig, ProfileInfo, ProfileRef, ProfileView, StickConfig, StickSide } from './tauri'
import { input as toInput } from './triggers.svelte'
import { fail, toast } from './toasts.svelte'

export async function guard<T>(f: () => Promise<T>): Promise<T | undefined> {
  try {
    return await f()
  } catch (e) {
    fail(e)
  }
}

function ref({ id, revision }: ProfileView): ProfileRef {
  return { id, revision }
}

interface Clipboard {
  name: string
  controls: string[]
  indexed: boolean
  items: BindingInput[]
}

export function createEditor(nameOf: (id: string) => string) {
  let profiles = $state.raw<ProfileInfo[]>([])
  let profile = $state.raw<ProfileView | null>(null)
  let selected = $state('button.south')
  let layer = $state(0)
  let clip = $state.raw<Clipboard | null>(null)
  let session = $state(0)
  let revision = -1
  let request = 0

  async function refresh() {
    const sequence = ++request
    const list = await guard(api.listProfiles)
    if (list && sequence === request) profiles = list
  }

  function accept(next: ProfileView, opened: boolean) {
    if (next.revision <= revision) return profile?.revision === next.revision && profile.id === next.id
    const switched = opened || profile?.id !== next.id
    if (clip?.indexed && (switched || profile?.macros.length !== next.macros.length || profile?.layers.length !== next.layers.length)) clip = null
    if (switched) {
      session = next.revision
      layer = 0
    } else layer = Math.min(layer, next.layers.length - 1)
    if (switched || profile?.name !== next.name) void refresh()
    revision = next.revision
    profile = next
    return true
  }

  async function load() {
    const p = await guard(api.currentProfile)
    if (p) accept(p, true)
    else await refresh()
  }

  function changed(p: ProfileView) {
    accept(p, true)
  }

  async function open(id: string, lock = false) {
    const p = await guard(() => api.openProfile(id, lock))
    return !!p && p.id === id && accept(p, true)
  }

  async function create(name: string) {
    const p = await guard(() => api.createProfile(name))
    if (p && accept(p, true)) return p
  }

  async function createTemplate(id: string, name: string) {
    const p = await api.createTemplateProfile(id, name)
    if (!accept(p, true)) throw new Error(tr`Das Profil hat sich geändert. Bitte versuche es erneut.`)
    return p
  }

  async function createDesktop() {
    const p = await api.createDesktopProfile()
    if (!accept(p, true)) throw new Error(tr`Das Profil hat sich geändert. Bitte versuche es erneut.`)
    return p.id
  }

  async function restore(b: Backup, original: ProfileView | null) {
    const restored = await api.restoreBackup(b.id, b.stamp, original ? ref(original) : null)
    if (!accept(restored, true)) throw new Error(tr`Das Profil hat sich geändert. Bitte versuche es erneut.`)
    return restored
  }

  async function importProfile(bytes: number[], name: string, set: number) {
    const p = await api.importXpadderProfile(bytes, name, set)
    if (!accept(p, true)) throw new Error(tr`Das Profil hat sich geändert. Bitte versuche es erneut.`)
    return p
  }

  async function duplicate() {
    if (!profile) return
    const expected = ref(profile)
    const p = await guard(() => api.duplicateProfile(expected, ''))
    if (p && accept(p, true)) toast(tr`Kopie „${p.name}“ angelegt`)
  }

  async function edit(apply: (expected: ProfileRef) => Promise<ProfileView>, source = profile) {
    if (!source || profile !== source) throw new Error(tr`Das Profil hat sich geändert. Bitte versuche es erneut.`)
    const p = await apply(ref(source))
    if (p.id !== source.id || !accept(p, false)) throw new Error(tr`Das Profil hat sich geändert. Bitte versuche es erneut.`)
    return p
  }

  async function compare(target: ProfileView, source: ComparisonSource, fingerprint: string, changes: Change[]) {
    const saved = await edit((expected) => api.applyComparison(expected, source, fingerprint, changes), target)
    toast(tr`Änderungen übernommen`, 'info', { label: tr`Rückgängig`, run: () => void guard(() => edit(api.undo, saved)) })
  }

  async function rename(name: string, source: ProfileView) {
    await guard(() => edit((expected) => api.renameProfile(expected, name), source))
  }

  async function remove(p: ProfileView) {
    const rules = (await guard(api.getSettings))?.rules.filter((r) => r.profile === p.id).length ?? 0
    const extra = rules === 1 ? tr` Außerdem wird 1 Auto-Profil-Regel entfernt.` : rules ? tr` Außerdem werden ${rules} Auto-Profil-Regeln entfernt.` : ''
    if (!(await confirm(tr`Profil löschen?`, tr`„${p.name}“ wird mit allen Belegungen, Ebenen und Makros gelöscht.${extra}`))) return
    const list = await guard(() => api.deleteProfile(ref(p), p.id))
    if (list) {
      if (profile === p) {
        profile = null
        if (clip?.indexed) clip = null
        request++
        profiles = list
      } else void refresh()
      toast(tr`Profil „${p.name}“ gelöscht`)
    }
  }

  const DIRS = ['up', 'right', 'down', 'left']

  function controlsOf(id: string) {
    if (id === 'gyro') return []
    if (id === 'touchpad') return ['button.touchpad']
    return id.startsWith('stick.') ? DIRS.map((d) => `${id}.${d}`) : [id]
  }

  function sensorOnly() {
    if (selected !== 'gyro') return false
    toast(tr`Gyro-Einstellungen gelten fürs ganze Profil – nichts zu kopieren oder zu leeren`)
    return true
  }

  function copy() {
    if (!profile || sensorOnly()) return
    const controls = controlsOf(selected)
    if (!controls.length) return
    const items = profile.bindings
      .filter((b) => b.layer === layer && controls.includes(b.control))
      .map((b) => toInput(b))
    if (!items.length) {
      toast(tr`Diese Taste ist nicht belegt – nichts zu kopieren`)
      return
    }
    const indexed = items.some((b) => b.outputs.some((o) => o.startsWith('macro:') || o.startsWith('layer:')))
    clip = { controls, indexed, name: nameOf(selected), items }
    toast(`${clip.name} kopiert`)
  }

  async function paste() {
    if (!profile || !clip || sensorOnly()) return
    const { controls, name, items } = clip
    const targets = controlsOf(selected)
    if (targets.length !== controls.length) {
      toast(controls.length > 1 ? tr`Stick-Belegungen lassen sich nur auf einen Stick einfügen` : tr`Tasten-Belegungen lassen sich nicht auf einen Stick einfügen`, 'error')
      return
    }
    const bindings = items.map((b) => ({ ...b, control: targets[controls.indexOf(b.control)], layer }))
    const p = await guard(() => edit((expected) => api.replaceBindings(expected, targets, layer, bindings)))
    if (p) toast(tr`Belegung von ${name} eingefügt`)
  }

  async function transfer(source: ProfileView, at: number, from: string, to: string, copyOnly: boolean) {
    const start = controlsOf(from)
    const end = controlsOf(to)
    if (profile !== source || layer !== at || start.every((id, i) => end[i] === id)) return
    if (!start.length || start.length !== end.length) {
      toast(tr`Verschiebe Tasten auf Tasten und Stickrichtungen auf einen anderen Stick.`, 'error')
      return
    }
    const relocate = (a: string[], b: string[]) => source.bindings
      .filter((item) => item.layer === at && a.includes(item.control))
      .map((item) => toInput(item, { control: b[a.indexOf(item.control)] }))
    const forward = relocate(start, end)
    const back = relocate(end, start)
    if (!forward.length) {
      toast(tr`Auf dieser Ebene gibt es hier keine eigene Belegung.`)
      return
    }
    if (copyOnly && back.length && !(await confirm(tr`Belegung ersetzen?`, tr`Die bisherigen Belegungen von ${nameOf(to)} auf dieser Ebene werden ersetzt.`, tr`Ersetzen`))) return
    const bindings = copyOnly ? forward : [...forward, ...back]
    if (bindings.some((b) => b.chord === b.control)) {
      toast(tr`Die Zusatztaste darf nicht das Ziel sein.`, 'error')
      return
    }
    if (profile !== source || layer !== at) return
    const targets = copyOnly ? end : [...start, ...end]
    const p = await guard(() => edit((expected) => api.replaceBindings(expected, targets, at, bindings), source))
    if (p) {
      selected = to
      toast(copyOnly ? tr`Belegung kopiert` : back.length ? tr`Belegungen getauscht` : tr`Belegung verschoben`, 'info', {
        label: tr`Rückgängig`, run: () => void guard(() => edit(api.undo, p)),
      })
    }
  }

  async function clearSelected() {
    if (!profile || sensorOnly()) return
    const controls = controlsOf(selected)
    if (!profile.bindings.some((b) => b.layer === layer && controls.includes(b.control))) return
    const name = nameOf(selected)
    const p = await guard(() => edit((expected) => api.replaceBindings(expected, controls, layer, [])))
    if (p) toast(`${name} geleert`, 'info', { label: tr`Rückgängig`, run: () => void guard(() => edit(api.undo, p)) })
  }

  async function replace(controls: string[], bindings: BindingInput[], source: ProfileView) {
    await guard(() => edit((expected) => api.replaceBindings(expected, controls, bindings[0]?.layer ?? layer, bindings), source))
  }

  async function change(binding: BindingInput, source: ProfileView) {
    await edit((expected) => api.setBinding(expected, binding), source)
  }

  function pressInput(control: string, onLayer: number): BindingInput {
    const b = profile?.bindings.find((x) => x.control === control && x.layer === onLayer && x.trigger === 'press' && !x.chord)
    return b ? toInput(b) : { control, layer: onLayer, trigger: 'press', holdMs: null, toggle: false, turboHz: null, turboDuty: null, outputs: [] }
  }

  async function activate(index: number, control: string, mode: string) {
    if (!profile) return
    const id = `layer:${index}:${mode}`
    const base = pressInput(control, 0)
    base.outputs = [...base.outputs.filter((o) => !o.startsWith(`layer:${index}:`)), id]
    const target = profile.layers[index]
    const needsBack = mode === 'switch' || (mode === 'toggle' && !target.transparent)
    const onTarget = profile.bindings.some((b) => b.control === control && b.layer === index && b.outputs.length)
    const back = needsBack && !onTarget ? pressInput(control, index) : null
    if (back) back.outputs = [mode === 'switch' ? 'layer:0:switch' : id]
    const p = await guard(() => edit((expected) => api.setBinding(expected, base, back)))
    if (!p) return
    const how = { hold: tr`solange gehalten`, toggle: tr`zum Umschalten`, switch: tr`zum Wechseln` }[mode] ?? mode
    toast(tr`${nameOf(control)} aktiviert „${target.name}“ ${how}${back ? tr` – zurück mit derselben Taste` : ''}`)
  }

  async function deactivate(a: Activator, index: number) {
    const b = profile?.bindings.find((x) => x.control === a.control && x.layer === a.layer && x.trigger === a.trigger && (x.options?.slot ?? 0) === a.slot && (x.chord ?? null) === (a.chord ?? null))
    if (!b) return
    const next = toInput(b)
    next.outputs = next.outputs.filter((o) => o !== `layer:${index}:${a.mode}`)
    await guard(() => edit((expected) => api.setBinding(expected, next)))
  }

  async function undo() {
    if (profile?.canUndo) await guard(() => edit(api.undo))
  }

  async function redo() {
    if (profile?.canRedo) await guard(() => edit(api.redo))
  }

  async function saveMacro(index: number | null, input: MacroInput) {
    return edit((expected) => api.saveMacro(expected, index, input))
  }

  async function deleteMacro(index: number) {
    const source = profile
    const name = source?.macros[index]?.name ?? tr`Makro`
    if (!(await confirm(tr`Makro löschen?`, tr`„${name}“ wird gelöscht und von allen Tasten entfernt.`))) return false
    await edit((expected) => api.deleteMacro(expected, index), source)
    toast(tr`Makro „${name}“ gelöscht`)
    return true
  }

  async function addLayer() {
    const p = await guard(() => edit((expected) => api.addLayer(expected, '')))
    if (p) layer = p.layers.length - 1
  }

  async function updateLayer(index: number, name: string, transparent: boolean) {
    await guard(() => edit((expected) => api.updateLayer(expected, index, name, transparent)))
  }

  async function deleteLayer(index: number) {
    const source = profile
    const name = source?.layers[index]?.name ?? tr`Ebene`
    if (!(await confirm(tr`Ebene löschen?`, tr`„${name}“ wird mit allen Belegungen gelöscht. Tasten, die auf diese Ebene wechseln, verlieren diese Funktion.`))) return
    await guard(() => edit((expected) => api.deleteLayer(expected, index), source))
  }

  async function changeAccess(windowMs: number | null, source: ProfileView) {
    await edit((expected) => api.setOneHanded(expected, windowMs), source)
  }

  async function changeGyro(g: GyroConfig) {
    await guard(() => edit((expected) => api.setGyro(expected, g)))
  }

  async function changeTouchpad(t: TouchpadConfig) {
    await guard(() => edit((expected) => api.setTouchpad(expected, t)))
  }

  async function changeRadial(menus: import('./radial').RadialConfig[], source: ProfileView) {
    await edit((expected) => api.setRadial(expected, menus), source)
  }

  async function changeStick(side: StickSide, stick: StickConfig) {
    await edit((expected) => api.setStick(expected, side, stick))
  }

  return {
    get profiles() { return profiles },
    get profile() { return profile },
    get revision() { return revision },
    get session() { return session },
    get canPaste() { return !!clip },
    get selected() { return selected },
    set selected(id: string) { selected = id },
    get layer() { return layer },
    set layer(index: number) { layer = index },
    load, changed, open, refresh, create, createDesktop, createTemplate, restore, importProfile, duplicate, rename, remove,
    copy, paste, transfer, compare, clearSelected, replace, change, undo, redo,
    activate, deactivate, addLayer, updateLayer, deleteLayer,
    saveMacro, deleteMacro, changeAccess, changeGyro, changeTouchpad, changeStick, changeRadial,
  }
}
