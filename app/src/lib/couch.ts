import { invoke } from '@tauri-apps/api/core'
import { live } from './live.svelte'
import { direction, show, spatial } from './padnav.svelte'
import { inTauri } from './tauri'

let browserFullscreen = false

export async function setCouch(active: boolean) {
  if (inTauri) return invoke<void>('set_couch', { active })
  if (active && !document.fullscreenElement && document.fullscreenEnabled) {
    await document.documentElement.requestFullscreen().catch(() => {})
    browserFullscreen = !!document.fullscreenElement
  } else if (!active && browserFullscreen) {
    browserFullscreen = false
    if (document.fullscreenElement) await document.exitFullscreen()
  }
}

export function startCouchNavigation(root: HTMLElement, back: () => void, section: (step: number) => void, favorite: () => void) {
  function pageHidden() {
    if (inTauri) void setCouch(false).catch(() => {})
  }
  let prev = new Set(live.buttons)
  let moving: string | null = null
  let next = 0
  let releasing = false

  function move(dir: string) {
    const buttons = Array.from(root.querySelectorAll<HTMLButtonElement>('button:not(:disabled)'))
      .filter((button) => button.getClientRects().length > 0)
    const current = document.activeElement
    const target = spatial(current, buttons, dir)
    if (target) show(target)
  }

  function key(e: KeyboardEvent) {
    if (e.altKey || e.ctrlKey || e.metaKey) return
    if (e.key.startsWith('Arrow')) move(e.key.slice(5).toLowerCase())
    else if (e.key === 'PageDown') section(1)
    else if (e.key === 'PageUp') section(-1)
    else if (e.key === 'Escape' || e.key === 'Backspace') {
      if (!e.repeat) back()
    } else if (e.key === 'Enter' || e.key === ' ') {
      if (!e.repeat && root.contains(document.activeElement)) (document.activeElement as HTMLElement).click()
    } else if (e.key.toLowerCase() === 'f') {
      if (!e.repeat) favorite()
    } else return
    e.preventDefault()
    e.stopPropagation()
  }

  const timer = setInterval(() => {
    const held = new Set(live.buttons)
    const pressed = (b: string) => held.has(b) && !prev.has(b)
    if (!inTauri || !live.device || live.calibrating || live.osk || !document.hasFocus()) {
      prev = held
      releasing = false
      moving = null
      return
    }
    const now = performance.now()
    const dir = direction()
    if (dir && (dir !== moving || now >= next)) {
      move(dir)
      next = now + (dir === moving ? 140 : 360)
    }
    moving = dir
    if (pressed('East')) releasing = true
    if (releasing && !held.has('East')) {
      releasing = false
      back()
    } else if (pressed('LeftShoulder')) section(-1)
    else if (pressed('RightShoulder')) section(1)
    else if (pressed('North')) favorite()
    else if (pressed('South')) {
      if (root.contains(document.activeElement)) (document.activeElement as HTMLElement).click()
      else show(root.querySelector('button:not(:disabled)'))
    }
    prev = held
  }, 30)

  window.addEventListener('keydown', key, true)
  window.addEventListener('pagehide', pageHidden)
  return () => {
    clearInterval(timer)
    window.removeEventListener('keydown', key, true)
    window.removeEventListener('pagehide', pageHidden)
  }
}
