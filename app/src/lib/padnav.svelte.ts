import { live } from './live.svelte'

export const nav = $state({ on: false, zone: 1, capture: false })

type FocusTarget = HTMLElement | SVGElement

export interface PadNavOptions {
  active: () => boolean
  screen: () => 'welcome' | 'settings' | 'editor'
  zones: () => (HTMLElement | null)[]
  pad: number
  onback: () => boolean
  ontoggle: () => void
}

const TICK = 30
const DELAY = 350
const REPEAT = 120
export const HOLD_BACK = 600
const FOCUSABLE = 'button:not([disabled]), input:not([disabled]):not([type="hidden"]), select:not([disabled]), [tabindex]:not([tabindex="-1"]), [data-callout], .it, .gt.fold'

function visible(el: FocusTarget) {
  const r = el.getBoundingClientRect()
  return r.width > 0 && r.height > 0 && !el.closest('[hidden], [inert]')
}

function focusables(root: HTMLElement) {
  return [...root.querySelectorAll<FocusTarget>(FOCUSABLE)].filter(visible)
}

export function direction(): string | null {
  const b = (x: string) => live.buttons.includes(x)
  const [x, y] = live.leftStick
  if (b('DPadUp') || (y > 0.6 && Math.abs(y) >= Math.abs(x))) return 'up'
  if (b('DPadDown') || (y < -0.6 && Math.abs(y) >= Math.abs(x))) return 'down'
  if (b('DPadLeft') || x < -0.6) return 'left'
  if (b('DPadRight') || x > 0.6) return 'right'
  return null
}

export function spatial(from: Element | null, list: FocusTarget[], dir: string): FocusTarget | null {
  if (!from || !list.some((el) => el === from)) return list[0] ?? null
  const a = from.getBoundingClientRect()
  const ax = a.left + a.width / 2
  const ay = a.top + a.height / 2
  let best: FocusTarget | null = null
  let score = Infinity
  for (const el of list) {
    if (el === from) continue
    const r = el.getBoundingClientRect()
    const dx = r.left + r.width / 2 - ax
    const dy = r.top + r.height / 2 - ay
    const [main, side] = dir === 'up' ? [-dy, dx] : dir === 'down' ? [dy, dx] : dir === 'left' ? [-dx, dy] : [dx, dy]
    if (main <= 1) continue
    const s = main + Math.abs(side) * 2.5
    if (s < score) {
      score = s
      best = el
    }
  }
  return best
}

function adjust(el: Element, dir: string): boolean {
  if (dir !== 'left' && dir !== 'right') return false
  const up = dir === 'right'
  if (el instanceof HTMLInputElement && el.type === 'range') {
    if (up) el.stepUp()
    else el.stepDown()
    el.dispatchEvent(new Event('input', { bubbles: true }))
    el.dispatchEvent(new Event('change', { bubbles: true }))
    return true
  }
  if (el instanceof HTMLSelectElement) {
    const i = Math.max(0, Math.min(el.options.length - 1, el.selectedIndex + (up ? 1 : -1)))
    if (i !== el.selectedIndex) {
      el.selectedIndex = i
      el.dispatchEvent(new Event('change', { bubbles: true }))
    }
    return true
  }
  return false
}

export function show(el: FocusTarget | null) {
  if (!el) return
  el.focus({ preventScroll: true })
  el.scrollIntoView({ block: 'nearest', inline: 'nearest' })
}

export function startPadNav(o: PadNavOptions): () => void {
  let prev = new Set<string>()
  let dir: string | null = null
  let nextRepeat = 0
  let backSince = 0
  let backUsed = false
  let screen: ReturnType<PadNavOptions['screen']> | undefined
  const remembered = new Map<number, FocusTarget>()

  function overlay(): HTMLElement | null {
    return document.querySelector<HTMLElement>('[role="dialog"], [role="alertdialog"], .pop')
  }

  function scope(): HTMLElement | null {
    return overlay() ?? o.zones()[nav.zone] ?? null
  }

  function enterZone(i: number, step = 1) {
    const zones = o.zones()
    const count = zones.length
    for (let k = 0; k < count; k++) {
      const z = (((i + k * step) % count) + count) % count
      if (zones[z]) {
        nav.zone = z
        break
      }
    }
    nav.capture = nav.zone === o.pad && screen === 'editor'
    const root = zones[nav.zone]
    if (!root) return
    const keep = remembered.get(nav.zone)
    if (nav.capture) {
      show(root.querySelector<FocusTarget>('[data-callout][tabindex="0"]'))
    } else if (keep && root.contains(keep) && visible(keep)) {
      show(keep)
    } else {
      show(root.querySelector<HTMLElement>('[role="tab"][aria-selected="true"]') ?? focusables(root)[0] ?? null)
    }
  }

  function back() {
    const el = document.activeElement
    const open = overlay()
    if (open) {
      ;(el && open.contains(el) ? el : open).dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true, cancelable: true }))
      return
    }
    if (o.onback()) return
    if (nav.zone !== o.pad) enterZone(o.pad)
  }

  const timer = setInterval(() => {
    const now = Date.now()
    const held = new Set(live.buttons)
    const pressed = (b: string) => held.has(b) && !prev.has(b)
    if (!o.active()) {
      nav.on = false
      nav.capture = false
      screen = undefined
      document.documentElement.classList.remove('padnav')
      prev = held
      dir = null
      return
    }
    if (!nav.on) {
      nav.on = true
      document.documentElement.classList.add('padnav')
    }

    if (!overlay() && (screen !== o.screen() || (!nav.capture && !o.zones()[nav.zone]))) {
      screen = o.screen()
      dir = null
      enterZone(o.pad)
    }

    if (screen === 'editor' && held.has('Start') && pressed('South')) {
      o.ontoggle()
      prev = held
      return
    }

    const tester = screen === 'settings' && !overlay() ? document.querySelector<HTMLButtonElement>('[data-input-test="live"]') : null
    if (held.has('East')) {
      if (!prev.has('East')) {
        backSince = now
        backUsed = false
      } else if (!backUsed && (nav.capture || tester) && !overlay() && now - backSince >= HOLD_BACK) {
        backUsed = true
        if (tester) {
          tester.click()
          show(tester)
        } else {
          nav.capture = false
          show(o.zones()[o.pad]?.querySelector<FocusTarget>('[data-callout][tabindex="0"]') ?? null)
        }
      }
    }

    if (tester || (nav.capture && !overlay())) {
      prev = held
      return
    }

    const d = direction()
    let move: string | null = null
    if (d !== dir) {
      dir = d
      if (d) {
        move = d
        nextRepeat = now + DELAY
      }
    } else if (d && now >= nextRepeat) {
      move = d
      nextRepeat = now + REPEAT
    }

    const root = scope()
    if (root?.classList.contains('toasts') && document.activeElement === document.body) {
      show(focusables(root)[0] ?? null)
    }
    const current = document.activeElement
    if (move && root) {
      if (!(current && root.contains(current) && adjust(current, move))) {
        const next = spatial(current && root.contains(current) ? current : null, focusables(root), move)
        if (next) {
          show(next)
          if (!overlay()) remembered.set(nav.zone, next)
        }
      }
    }

    if (pressed('South') && current && root?.contains(current)) {
      if (current instanceof HTMLSelectElement) adjust(current, 'right')
      else if (current instanceof SVGElement || current.hasAttribute('data-callout')) {
        current.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }))
      } else if (current instanceof HTMLElement) current.click()
    }
    if (!held.has('East') && prev.has('East') && !backUsed) back()
    if (!overlay()) {
      if (pressed('LeftShoulder')) enterZone(nav.zone - 1, -1)
      if (pressed('RightShoulder')) enterZone(nav.zone + 1)
    }
    prev = held
  }, TICK)

  return () => {
    clearInterval(timer)
    nav.on = false
    nav.capture = false
    document.documentElement.classList.remove('padnav')
  }
}
