import { en } from './i18n.en'

export type Lang = 'de' | 'en'
export type LangSetting = 'system' | Lang

const KEY = 'ypadder.lang'

export function langSetting(): LangSetting {
  try {
    const v = localStorage.getItem(KEY)
    return v === 'de' || v === 'system' ? v : 'en'
  } catch {
    return 'en'
  }
}

export function resolveLang(setting: LangSetting): Lang {
  if (setting !== 'system') return setting
  return navigator.language.toLowerCase().startsWith('de') ? 'de' : 'en'
}

export const lang: Lang = resolveLang(langSetting())

document.documentElement.lang = lang
if (location.hash === '#osk' || location.hash === '#overlay') {
  window.addEventListener('storage', (event) => {
    if (event.key === KEY && resolveLang(langSetting()) !== lang) location.reload()
  })
}

export function storeLang(setting: LangSetting) {
  try {
    localStorage.setItem(KEY, setting)
  } catch {
    return
  }
}

const fill = (pattern: string, values: unknown[]) => pattern.replace(/\{(\d+)\}/g, (_, i) => String(values[Number(i)]))

export function tr(strings: TemplateStringsArray, ...values: unknown[]): string {
  const key = strings.reduce((a, s, i) => `${a}{${i - 1}}${s}`)
  return fill((lang === 'en' ? en[key] : undefined) ?? key, values)
}

export function trLabel(text: string): string {
  return (lang === 'en' ? en[text] : undefined) ?? text
}
