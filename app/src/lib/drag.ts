import { tr } from './i18n'
import type { ProfileView } from './tauri'

interface Options {
  profile: ProfileView
  layer: number
  transfer: (source: ProfileView, layer: number, from: string, to: string, copy: boolean) => void
}

export function dragBindings(root: HTMLElement, options: Options) {
  let drag: { pointer: number; source: Element; x: number; y: number; from: string; tag?: HTMLDivElement; target?: Element } | undefined
  let suppress = false
  const stop = new AbortController()
  const handlers = { signal: stop.signal }

  function find(el: EventTarget | null) {
    if (!(el instanceof Element)) return
    const part = el.closest('[data-callout], [data-pad]')
    if (part && root.contains(part)) return part
  }

  function id(el?: Element) {
    return el?.getAttribute('data-callout') ?? el?.getAttribute('data-pad') ?? ''
  }

  function cancel() {
    if (!drag) return
    drag.source.removeAttribute('data-moving')
    drag.target?.removeAttribute('data-receiving')
    drag.tag?.remove()
    if (root.hasPointerCapture(drag.pointer)) root.releasePointerCapture(drag.pointer)
    drag = undefined
  }

  function move(e: PointerEvent) {
    if (!drag || drag.pointer !== e.pointerId) return
    if (!drag.tag) {
      if (Math.hypot(e.clientX - drag.x, e.clientY - drag.y) < 6) return
      root.setPointerCapture(e.pointerId)
      drag.source.setAttribute('data-moving', '')
      drag.tag = document.createElement('div')
      drag.tag.className = 'drag-label'
      root.appendChild(drag.tag)
    }
    const grid = root.querySelector('.grid')
    if (grid) {
      const rect = grid.getBoundingClientRect()
      if (e.clientY < rect.top + 16) grid.scrollTop -= 14
      if (e.clientY > rect.bottom - 16) grid.scrollTop += 14
    }
    const target = find(document.elementFromPoint(e.clientX, e.clientY))
    drag.target?.removeAttribute('data-receiving')
    drag.target = id(target) !== drag.from ? target : undefined
    drag.target?.setAttribute('data-receiving', '')
    const tag = drag.tag
    tag.textContent = e.ctrlKey ? tr`Belegung kopieren` : tr`Verschieben oder tauschen`
    tag.style.left = Math.max(4, Math.min(e.clientX + 12, window.innerWidth - tag.offsetWidth - 4)) + 'px'
    tag.style.top = Math.max(4, e.clientY - 38) + 'px'
  }

  root.addEventListener('pointerdown', (e) => {
    if (drag || !e.isPrimary || e.button !== 0 || e.pointerType === 'touch') return
    const source = find(e.target)
    if (!source || id(source) === 'gyro') return
    drag = { from: id(source), pointer: e.pointerId, source, x: e.clientX, y: e.clientY }
  }, handlers)
  window.addEventListener('pointermove', move, handlers)
  window.addEventListener('pointerup', (e) => {
    if (!drag || drag.pointer !== e.pointerId) return
    const from = drag.from
    const to = id(find(document.elementFromPoint(e.clientX, e.clientY)))
    suppress = !!drag.tag
    cancel()
    if (!suppress) return
    window.setTimeout(() => { suppress = false }, 0)
    if (to && from !== to) options.transfer(options.profile, options.layer, from, to, e.ctrlKey)
  }, handlers)
  root.addEventListener('click', (e) => {
    if (suppress) {
      e.stopImmediatePropagation()
      e.preventDefault()
    }
  }, { ...handlers, capture: true })
  window.addEventListener('pointercancel', cancel, handlers)
  window.addEventListener('blur', cancel, handlers)
  window.addEventListener('keydown', (e) => { if (e.key === 'Escape') cancel() }, handlers)

  return {
    update(next: Options) {
      if (options.profile !== next.profile || options.layer !== next.layer) cancel()
      options = next
    },
    destroy() {
      cancel()
      stop.abort()
    },
  }
}
