export type ToastKind = 'info' | 'error'

export interface ToastAction {
  label: string
  run: () => void
}

export interface Toast {
  id: number
  kind: ToastKind
  text: string
  action?: ToastAction
}

let next = 0

export const toasts = $state<Toast[]>([])

export function toast(text: string, kind: ToastKind = 'info', action?: ToastAction) {
  if (kind === 'error' && !action && toasts.some((t) => t.kind === kind && !t.action && t.text === text)) return
  const id = ++next
  toasts.push({ id, kind, text, action })
}

export function autoDismiss(node: HTMLElement, t: Toast) {
  if (t.kind === 'error') return
  let remaining = t.action ? 15000 : 2500
  let started = Date.now()
  let timer: ReturnType<typeof setTimeout> | undefined

  function resume() {
    if (timer !== undefined || node.matches(':focus-within, :hover')) return
    started = Date.now()
    timer = setTimeout(() => dismiss(t.id), remaining)
  }

  function pause() {
    if (timer === undefined) return
    clearTimeout(timer)
    timer = undefined
    remaining = Math.max(0, remaining - (Date.now() - started))
  }

  node.addEventListener('focusin', pause)
  node.addEventListener('focusout', resume)
  node.addEventListener('pointerenter', pause)
  node.addEventListener('pointerleave', resume)
  resume()
  return {
    destroy() {
      clearTimeout(timer)
      node.removeEventListener('focusin', pause)
      node.removeEventListener('focusout', resume)
      node.removeEventListener('pointerenter', pause)
      node.removeEventListener('pointerleave', resume)
    },
  }
}

export function dismiss(id: number) {
  const i = toasts.findIndex((t) => t.id === id)
  if (i >= 0) toasts.splice(i, 1)
}

export function fail(e: unknown) {
  toast(String(e).replace(/^Error: /, ''), 'error')
}
