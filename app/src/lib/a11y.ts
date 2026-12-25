const FOCUSABLE = 'button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])'

export function focusables(node: HTMLElement): HTMLElement[] {
  return [...node.querySelectorAll<HTMLElement>(FOCUSABLE)].filter((el) => el.offsetParent !== null)
}

export function trap(node: HTMLElement) {
  const previous = document.activeElement as HTMLElement | null
  queueMicrotask(() => {
    const target = node.querySelector<HTMLElement>('[data-autofocus]') ?? focusables(node)[0]
    target?.focus()
  })
  const onKey = (e: KeyboardEvent) => {
    if (e.key !== 'Tab') return
    const list = focusables(node)
    if (!list.length) return
    const first = list[0]
    const last = list[list.length - 1]
    if (e.shiftKey && document.activeElement === first) {
      e.preventDefault()
      last.focus()
    } else if (!e.shiftKey && document.activeElement === last) {
      e.preventDefault()
      first.focus()
    }
  }
  node.addEventListener('keydown', onKey)
  return {
    destroy() {
      node.removeEventListener('keydown', onKey)
      if (previous && document.contains(previous)) previous.focus()
    },
  }
}
