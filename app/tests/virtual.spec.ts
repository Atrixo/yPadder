import { expect, test, type Page } from './german'
import type { DeviceView } from '../src/lib/tauri'
import type { VirtualConfig } from '../src/lib/virtual.svelte'
import { mockTauri } from './tauri'

const pads: DeviceView[] = [
  { key: 'id-1', name: 'Atlas', family: 'xbox', active: true, connection: 'wired', rumble: true },
  { key: 'id-2', name: 'Nero', family: 'playstation', active: false, connection: 'bluetooth', rumble: false },
  { key: 'id-3', name: 'Nova', family: 'nintendo', active: false, identity: 'slot' },
  { key: 'id-4', name: 'Unknown', family: 'generic', active: false, setup: { needsSetup: true, choices: [], capture: null, extras: [], pressed: false } },
]

type Driver = {
  session: number | null
  active: boolean
  busy: boolean
  driver: boolean
  hidhide: boolean
  slots: number[]
  config: VirtualConfig | null
  error: string | null
}

declare global {
  interface Window {
    testBus: Driver
    rejectConnection: boolean
    delayConnection: boolean
  }
}

async function setup(page: Page, initial: Partial<Driver> = {}, enabled = false) {
  await page.setViewportSize({ width: 960, height: 620 })
  await mockTauri(page)
  await page.addInitScript(({ initial, enabled }) => {
    const bridge = (window as any).__TAURI_INTERNALS__
    const invoke = bridge.invoke
    let nextSession = 101
    window.testBus = { session: null, active: false, busy: false, driver: true, hidhide: true, slots: [], error: null, config: null, ...initial }
    bridge.invoke = async (cmd: string, args: any) => {
      const bus = window.testBus
      switch (cmd) {
        case 'virtual_status': return structuredClone(bus)
        case 'status': return { enabled, locked: false, elevated: false }
        case 'start_virtual':
          window.calls.push({ cmd, args })
          if (window.rejectConnection) throw new Error('Verbindung abgelehnt')
          bus.config = args.config
          if (window.delayConnection) {
            bus.busy = true
            return
          }
          bus.active = true
          bus.session = nextSession++
          bus.slots = [2, 4].slice(0, args.config.groups.length)
          return
        case 'set_enabled':
        case 'set_virtual_enabled':
          window.calls.push({ cmd, args })
          if (cmd === 'set_virtual_enabled' && (!bus.active || bus.busy || bus.session == null || args.session !== bus.session)) {
            throw new Error('Veraltete virtuelle Sitzung')
          }
          enabled = args.enabled
          window.sendLive({ enabled })
          return { enabled, locked: false, elevated: false, hasMapping: true }
        case 'stop_virtual':
          window.calls.push({ cmd, args })
          bus.active = false
          bus.session = null
          enabled = false
          bus.slots = []
          bus.config = null
          window.sendLive({ enabled: false })
          return
        case 'open_hidhide':
          window.calls.push({ cmd, args })
          return
        default: return invoke(cmd, args)
      }
    }
  }, { initial, enabled })
  await page.goto('/')
  await show(page, enabled)
}

async function show(page: Page, enabled = false) {
  await expect(page.locator('.welcome')).toBeVisible()
  await page.evaluate(({ devices, enabled }) => window.sendLive({ devices, enabled }), { devices: pads, enabled })
  await page.locator('.side .settings').click()
  await page.getByRole('tab', { name: /Virtuelle Pads|Virtual pads/ }).click()
}

const slot = (page: Page, i: number) => page.getByRole('group', { name: `Spieler ${i}`, exact: true })
const connect = (page: Page) => page.getByRole('button', { name: 'Pads verbinden' })
const calls = (page: Page) => page.evaluate(() => window.calls.filter(({ cmd }) => ['set_enabled', 'set_virtual_enabled', 'start_virtual', 'stop_virtual', 'open_hidhide'].includes(cmd)))

test('Gemeinsame Steuerung, getrennte Plätze und explizite Weiterleitung mit sichtbarem Trennen', async ({ page }) => {
  await setup(page, {}, true)
  const one = slot(page, 1)
  await expect(one.getByLabel(/Unknown/)).toBeDisabled()
  await expect(one.getByLabel(/Vibration/)).not.toBeChecked()
  await one.getByLabel(/Atlas/).check()
  await one.getByLabel(/Nero/).check()
  await one.getByLabel('Vibration vom Spiel weiterleiten').check()
  await expect(one).toContainText('keine Vibrationsunterstützung')
  await one.getByLabel('Sticks tauschen').check()
  await one.getByLabel('Rechte Y-Achse umkehren').check()
  await one.getByText(/Tasten umbelegen/).click()
  await expect(one.getByRole('combobox')).toHaveCount(14)
  await one.getByLabel('Ziel für Taste A').selectOption('button.east')
  await page.getByRole('button', { name: 'Zweiten Platz hinzufügen' }).click()
  const two = slot(page, 2)
  await expect(two.getByLabel(/Atlas/)).toBeDisabled()
  await two.getByLabel(/Nova/).check()
  await two.getByLabel('Trigger tauschen').check()
  await two.getByLabel('Linke Y-Achse umkehren').check()
  await expect(connect(page)).toBeDisabled()
  expect(await calls(page)).toEqual([])
  await page.getByRole('button', { name: 'Mapping ausschalten' }).click()
  await connect(page).click()
  const bar = page.locator('.virtual-bar')
  await expect(bar).toContainText('P1 → XInput 2')
  await expect(bar).toContainText('P2 → XInput 4')
  await expect(bar).toContainText('Weiterleitung pausiert')
  await expect(one.getByLabel(/Atlas/)).toBeDisabled()
  const log = await calls(page)
  expect(log).toEqual([
    { cmd: 'set_enabled', args: { enabled: false } },
    { cmd: 'start_virtual', args: { config: { groups: [
      { keys: ['id-1', 'id-2'], buttons: { 'button.south': 'button.east' }, swapSticks: true, swapTriggers: false, invertLeftY: false, invertRightY: true, rumble: true },
      { keys: ['id-3'], buttons: {}, swapSticks: false, swapTriggers: true, invertLeftY: true, invertRightY: false, rumble: false },
    ] } } },
  ])
  await bar.getByRole('button', { name: 'Weiterleitung einschalten' }).click()
  await expect(bar).toContainText('Nur Gamepad-Ausgabe')
  await page.locator('.side .settings').click()
  await expect(bar.getByRole('button', { name: 'Trennen' })).toBeInViewport()
  await bar.getByRole('button', { name: 'Trennen' }).click()
  await expect(bar).toHaveCount(0)
  expect((await calls(page)).slice(2)).toEqual([
    { cmd: 'set_virtual_enabled', args: { session: 101, enabled: true } },
    { cmd: 'stop_virtual', args: {} },
  ])
})

test('Gespeicherte Wahl startet nie selbst und verlangt wieder verbundene SDL-Geräte', async ({ page }) => {
  await setup(page)
  const one = slot(page, 1)
  await one.getByLabel(/Atlas/).check()
  await one.getByLabel('Sticks tauschen').check()
  await page.reload()
  await show(page)
  await expect(one.getByLabel(/Atlas/)).toBeChecked()
  await expect(one.getByLabel('Sticks tauschen')).toBeChecked()
  expect(await calls(page)).toEqual([])
  await page.evaluate((devices) => window.sendLive({ devices }), pads.slice(1))
  await expect(connect(page)).toBeDisabled()
  await expect(one).not.toContainText('id-1')
  await expect(one.getByLabel(/Nero/)).not.toBeChecked()
  await page.evaluate((devices) => window.sendLive({ devices }), [...pads].reverse())
  await expect(one.getByLabel(/Atlas/)).toBeChecked()
  await expect(connect(page)).toBeEnabled()
  await page.evaluate(() => window.sendLive({ backend: 'XInput' }))
  await expect(connect(page)).toBeDisabled()
  await expect(page.getByText(/benötigt das SDL3/)).toBeVisible()
  expect(await calls(page)).toEqual([])
})

test('Ohne Bus oder HidHide keine Installation, keine versteckten Aktionen und keine überbreite Ansicht', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('ypadder.lang', 'en'))
  await setup(page, { driver: false, hidhide: false })
  await expect(page.getByText(/no longer maintained/)).toBeVisible()
  await expect(page.getByRole('button', { name: 'Open HidHide' })).toHaveCount(0)
  await page.getByRole('checkbox', { name: /Atlas/ }).check()
  await expect(page.getByRole('button', { name: 'Connect pads' })).toBeDisabled()
  await page.getByRole('button', { name: 'Add second slot' }).click()
  await page.getByText(/Remap buttons/).first().click()
  expect(await page.locator('.virtual').evaluate((el) => el.scrollWidth <= el.clientWidth + 1)).toBe(true)
  expect(await calls(page)).toEqual([])
})

test('HidHide nur ausdrücklich öffnen, Freigabe und Rückweg erklären', async ({ page }) => {
  await setup(page)
  await expect(page.getByText(/Liste der erlaubten Anwendungen/)).toBeVisible()
  await expect(page.getByText(/deaktiviere das Verbergen/)).toBeVisible()
  expect(await calls(page)).toEqual([])
  await page.getByRole('button', { name: 'HidHide öffnen' }).click()
  expect((await calls(page)).map((c) => c.cmd)).toEqual(['open_hidhide'])
})

test('Verbindungsfehler und externes Not-Aus lassen die Sitzung getrennt', async ({ page }) => {
  await setup(page)
  await slot(page, 1).getByLabel(/Atlas/).check()
  await page.evaluate(() => (window.rejectConnection = true))
  await connect(page).click()
  await expect(page.getByRole('alert')).toContainText('Verbindung abgelehnt')
  await expect(page.locator('.virtual-bar')).toHaveCount(0)
  await page.evaluate(() => (window.rejectConnection = false))
  await connect(page).click()
  await expect(page.locator('.virtual-bar')).toBeVisible()
  await page.evaluate(() => {
    Object.assign(window.testBus, { session: null, active: false, slots: [], config: null })
    window.sendLive({ enabled: false })
  })
  await expect(page.locator('.virtual-bar')).toHaveCount(0)
  await expect(connect(page)).toBeEnabled()
  expect((await calls(page)).map((c) => c.cmd)).toEqual(['start_virtual', 'start_virtual'])
})

test('Während des Verbindens bleibt die Weiterleitung bis zur Rückmeldung der Plätze gesperrt', async ({ page }) => {
  await setup(page)
  await slot(page, 1).getByLabel(/Atlas/).check()
  await page.evaluate(() => {
    window.events.profile({})
    window.delayConnection = true
  })
  await connect(page).click()
  const bar = page.locator('.virtual-bar')
  await expect(bar).toContainText('Verbindung wird geändert')
  await expect(bar.getByRole('button', { name: 'Weiterleitung einschalten' })).toHaveCount(0)
  await page.locator('.side .settings').click()
  await expect(page.getByRole('switch', { name: 'Mapping' })).toBeDisabled()
  await page.keyboard.press('Control+m')
  expect((await calls(page)).map((c) => c.cmd)).toEqual(['start_virtual'])
  await page.evaluate(() => Object.assign(window.testBus, { session: 102, busy: false, active: true, slots: [3] }))
  await expect(bar).toContainText('P1 → XInput 3')
  await expect(bar.getByRole('button', { name: 'Weiterleitung einschalten' })).toBeEnabled()
  await expect(page.getByRole('switch', { name: 'Mapping' })).toBeEnabled()
  expect((await calls(page)).map((c) => c.cmd)).toEqual(['start_virtual'])
})

test('Ein veralteter Schalter startet weder eine neue Sitzung noch die Tastaturausgabe', async ({ page }) => {
  await page.clock.install({ time: 0 })
  await page.clock.pauseAt(1000)
  await setup(page)
  await slot(page, 1).getByLabel(/Atlas/).check()
  await connect(page).click()
  const bar = page.locator('.virtual-bar')
  const enable = bar.getByRole('button', { name: 'Weiterleitung einschalten' })
  await expect(enable).toBeEnabled()
  await page.evaluate(() => Object.assign(window.testBus, { session: 202, slots: [3] }))
  await enable.click()
  await expect(page.getByText('Veraltete virtuelle Sitzung')).toBeVisible()
  await expect(bar).toContainText('P1 → XInput 3')
  await expect(bar).toContainText('Weiterleitung pausiert')
  expect((await calls(page)).slice(1)).toEqual([
    { cmd: 'set_virtual_enabled', args: { session: 101, enabled: true } },
  ])
  await enable.click()
  await expect(bar).toContainText('Nur Gamepad-Ausgabe')
  await bar.getByRole('button', { name: 'Weiterleitung pausieren' }).click()
  await expect(enable).toBeEnabled()
  await page.evaluate(() => Object.assign(window.testBus, { session: null, active: false, slots: [], config: null }))
  await enable.click()
  await expect(bar).toHaveCount(0)
  expect((await calls(page)).slice(2)).toEqual([
    { cmd: 'set_virtual_enabled', args: { session: 202, enabled: true } },
    { cmd: 'set_virtual_enabled', args: { session: 202, enabled: false } },
    { cmd: 'set_virtual_enabled', args: { session: 202, enabled: true } },
  ])
})
