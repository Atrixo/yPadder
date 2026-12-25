import { invoke } from '@tauri-apps/api/core'
import { confirm } from './confirm.svelte'
import { tr } from './i18n'
import { inTauri } from './tauri'
import { toast } from './toasts.svelte'

interface Offer {
  version: string
  notes?: string | null
  size: number
  portable: boolean
}

function preference(key: string) {
  try {
    return localStorage.getItem(key) === '1'
  } catch {
    return false
  }
}

export const updater = $state({
  auto: preference('ypadder.autoUpdates'),
  auth: preference('ypadder.githubCli'),
  busy: false, installing: false, installed: false, checked: false, error: '',
  offer: null as Offer | null,
})

export function changeChecks(auto: boolean, auth: boolean) {
  if (updater.busy) return
  const enable = auto && !updater.auto
  try {
    if (auto !== updater.auto) localStorage.setItem('ypadder.autoUpdates', auto ? '1' : '0')
    if (auth !== updater.auth) localStorage.setItem('ypadder.githubCli', auth ? '1' : '0')
  } catch {
    updater.error = tr`Die Update-Einstellungen konnten nicht gespeichert werden.`
    return
  }
  updater.auto = auto
  updater.auth = auth
  updater.checked = false
  updater.offer = null
  updater.error = ''
  if (enable) void checkNow(false)
}

export async function checkNow(quiet: boolean) {
  if (!inTauri || updater.busy || updater.installed) return
  updater.busy = true
  updater.error = ''
  try {
    const offer = await invoke<Offer | null>('check_update', { auth: updater.auth })
    updater.offer = offer
    updater.checked = true
    if (quiet && offer) toast(tr`Version ${offer.version} verfügbar`, 'info', { label: tr`Update installieren`, run: () => void install() })
  } catch (e) {
    updater.offer = null
    updater.error = String(e)
  } finally {
    updater.busy = false
  }
}

export function startUpdates() {
  const check = () => { if (updater.auto) void checkNow(true) }
  check()
  const timer = setInterval(check, 86_400_000)
  return () => clearInterval(timer)
}

export async function install() {
  const offer = updater.offer
  if (!offer || updater.busy || updater.installed) return
  const detail = offer.portable
    ? tr`Die portable Anwendung wird ersetzt. Deine Daten bleiben erhalten. Starte die App danach neu.`
    : tr`yPadder wird beendet und das Windows-Setup gestartet.`
  if (!(await confirm(tr`Version ${offer.version} installieren?`, detail + ' ' + tr`Schalte das Mapping aus. Das Paket wird anhand der SHA-256-Prüfsumme von GitHub geprüft und kann unsigniert sein.`, tr`Update installieren`, tr`Abbrechen`, false))) return
  if (updater.offer !== offer || updater.busy) return
  updater.installing = true
  updater.busy = true
  updater.error = ''
  try {
    await invoke('install_update', { version: offer.version, auth: updater.auth })
    updater.installed = true
    if (offer.portable) toast(tr`Update installiert. Beende yPadder und starte es erneut.`)
  } catch (e) {
    updater.error = String(e)
    toast(updater.error, 'error')
  } finally {
    updater.installing = false
    updater.busy = false
  }
}
