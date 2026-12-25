import type { BindingView } from './tauri'
import { key } from './triggers.svelte'

export function createKeyCapture(context: () => unknown, add: (b: BindingView, id: string) => void) {
  let capturing = $state<string | null>(null)
  let stopCapture: (() => void) | null = null

  function capture(b: BindingView) {
    stopCapture?.()
    capturing = key(b)
    const stop = () => {
      window.removeEventListener('keydown', onKey, true)
      window.removeEventListener('pointerdown', onPointer, true)
      capturing = null
      stopCapture = null
    }
    const onKey = (e: KeyboardEvent) => {
      e.preventDefault()
      e.stopPropagation()
      if (!e.code) return
      stop()
      add(b, `key:${e.code}`)
    }
    const onPointer = () => stop()
    window.addEventListener('keydown', onKey, true)
    window.addEventListener('pointerdown', onPointer, true)
    stopCapture = stop
  }

  $effect(() => {
    context()
    return () => stopCapture?.()
  })

  return { capture, stop: () => stopCapture?.(), get active() { return capturing } }
}
