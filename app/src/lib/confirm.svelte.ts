import { tr } from './i18n'
export interface ConfirmRequest {
  title: string
  text: string
  action: string
  cancel: string
  danger: boolean
  resolve: (ok: boolean) => void
}

export const pending = $state<{ current: ConfirmRequest | null }>({ current: null })

export function confirm(title: string, text: string, action = tr`Löschen`, cancel = tr`Abbrechen`, danger = true): Promise<boolean> {
  pending.current?.resolve(false)
  return new Promise((resolve) => {
    pending.current = { title, text, action, cancel, danger, resolve }
  })
}

export function answer(ok: boolean) {
  const req = pending.current
  pending.current = null
  req?.resolve(ok)
}
