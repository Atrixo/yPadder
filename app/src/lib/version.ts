import metadata from '../../package.json'

export const appVersion = metadata.version

export function recordUpgrade(hasPreviousProfile: boolean): boolean {
  const key = 'ypadder.lastVersion'
  try {
    const previous = localStorage.getItem(key)
    if (previous && /^\d+\.\d+\.\d+$/.test(previous)) {
      if (appVersion.localeCompare(previous, 'en', { numeric: true }) <= 0) return false
      localStorage.setItem(key, appVersion)
      return true
    }
    localStorage.setItem(key, appVersion)
    return previous === null && hasPreviousProfile
  } catch {
    return false
  }
}
