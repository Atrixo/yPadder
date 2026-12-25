import type { Rule } from './tauri'

const folded = (s?: string) => s?.trim().toLowerCase() ?? ''
const ascii = (s?: string) => s?.trim().replace(/[A-Z]/g, (c) => c.toLowerCase()) ?? ''

export function impossible(r: Rule) {
  return !!((r.excludeClass?.trim() && ascii(r.excludeClass) === ascii(r.windowClass))
    || (r.excludeTitle?.trim() && folded(r.titleContains).includes(folded(r.excludeTitle))))
}

export function shadows(first: Rule, next: Rule) {
  if (!first.enabled || !next.enabled || !first.exe.trim() || !next.exe.trim() || impossible(first) || impossible(next)) return false
  const path = ascii(next.exe)
  if (ascii(first.exe) !== path && ascii(first.exe) !== path.split(/[\\/]/).pop()) return false
  if (ascii(first.windowClass) && ascii(first.windowClass) !== ascii(next.windowClass)) return false
  if (ascii(first.excludeClass) && ascii(first.excludeClass) !== ascii(next.excludeClass)
    && (!ascii(next.windowClass) || ascii(first.excludeClass) === ascii(next.windowClass))) return false
  if (folded(first.excludeTitle) && (!folded(next.excludeTitle) || !folded(first.excludeTitle).includes(folded(next.excludeTitle)))) return false
  return folded(next.titleContains).includes(folded(first.titleContains))
}

export function shadowed(rules: Rule[]) {
  return rules.map((r, i) => rules.findIndex((other, j) => j < i && shadows(other, r)))
}
