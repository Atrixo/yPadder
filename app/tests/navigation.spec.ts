import { expect, test, type Page } from './german'
import type { LivePayload } from '../src/lib/tauri'
import { mockTauri } from './tauri'

async function connect(page: Page) {
  await page.clock.install({ time: 0 })
  await page.clock.pauseAt(1000)
  await mockTauri(page)
  await page.goto('/')
  await expect(page.locator('.welcome')).toBeVisible()
  await emit(page, {})
}

async function emit(page: Page, patch: Partial<LivePayload>, duration = 90) {
  await page.evaluate((p) => window.sendLive(p), patch)
  await page.clock.runFor(duration)
}

async function press(page: Page, button: string, duration = 90) {
  await emit(page, { buttons: [button] }, duration)
  await emit(page, { buttons: [] })
}

async function desktop(page: Page) {
  await press(page, 'DPadRight')
  await expect(page.locator('.card').nth(1)).toBeFocused()
  await press(page, 'South')
  await expect(page.locator('.hint')).toContainText('B 600 ms')
}

test('Willkommen und Einstellungen lassen sich komplett per Controller bedienen', async ({ page }) => {
  await connect(page)
  await expect(page.locator('.card').first()).toBeFocused()
  await press(page, 'LeftShoulder')
  for (let i = 0; i < 6 && !await page.locator('.side .settings:focus').count(); i++) {
    await press(page, 'DPadDown')
  }
  await expect(page.locator('.side .settings')).toBeFocused()
  await press(page, 'South')
  await expect(page.getByRole('tab', { name: 'Allgemein' })).toBeFocused()
  await press(page, 'DPadRight')
  await press(page, 'South')
  await expect(page.getByRole('tab', { name: 'Auto-Profile' })).toHaveAttribute('aria-selected', 'true')
  await press(page, 'East')
  await expect(page.locator('.card').first()).toBeFocused()
  await desktop(page)
})

for (const [width, height, tag] of [[1240, 800, 'g'], [960, 620, 'button']] as const) {
  test(`Enter und Controller-A wählen fokussierte Felder bei ${width} × ${height}`, async ({ page }) => {
    await page.setViewportSize({ width, height })
    const errors: Error[] = []
    page.on('pageerror', (error) => errors.push(error))
    await connect(page)
    await desktop(page)
    const hint = page.locator('.hint')
    await expect(hint).toBeInViewport({ ratio: 1 })
    expect(await hint.evaluate((el) => el.scrollWidth <= el.clientWidth && el.scrollHeight <= el.clientHeight)).toBe(true)
    await press(page, 'East', 690)
    await expect(hint).toContainText('LB/RB')
    await press(page, 'DPadDown')
    const a = page.locator(`${tag}[data-callout="button.south"]`)
    await expect(a).toBeFocused()
    await expect(a).toHaveAttribute('aria-pressed', 'false')
    await press(page, 'South')
    await expect(a).toHaveAttribute('aria-pressed', 'true')
    await press(page, 'DPadDown')
    const x = page.locator(`${tag}[data-callout="button.west"]`)
    await expect(x).toBeFocused()
    await page.keyboard.press('Enter')
    await expect(x).toHaveAttribute('aria-pressed', 'true')
    expect(errors).toEqual([])
  })
}

test('Aktionsmeldung pausiert im Fokus und läuft danach weiter', async ({ page }) => {
  await connect(page)
  await desktop(page)
  await press(page, 'East', 690)
  await press(page, 'RightShoulder')
  await press(page, 'RightShoulder')
  const action = page.locator('.toast .act')
  await expect(action).toBeFocused()
  await page.clock.fastForward(20000)
  await expect(action).toBeVisible()
  await press(page, 'RightShoulder')
  await page.clock.fastForward(16000)
  await expect(action).toHaveCount(0)
})

test('Ausgabefehler bleibt bis zur Quittierung per Controller stehen', async ({ page }) => {
  await connect(page)
  await emit(page, { outputError: 'KeyUp' })
  await emit(page, { outputError: 'KeyUp' })
  await page.clock.fastForward(60000)
  await expect(page.getByRole('alert')).toHaveText(/Ausgabefehler: KeyUp/)
  await press(page, 'RightShoulder')
  await expect(page.getByRole('button', { name: 'Meldung schließen' })).toBeFocused()
  await press(page, 'South')
  await expect(page.getByRole('alert')).toHaveCount(0)
  await expect(page.locator('.card').first()).toBeFocused()
})

test('Diagnose trennt Rohwerte, Ebene, Aktionen und Ausgabefehler', async ({ page }) => {
  await connect(page)
  await desktop(page)
  await page.locator('.side .settings').click()
  await page.getByRole('tab', { name: 'Diagnose' }).click()
  await emit(page, {
    backend: 'XInput', layer: 1, enabled: true, buttons: ['West'], rightStick: [-0.25, 0.5], leftTrigger: 0.85,
    resolvedActions: [{ control: 'button.west', outputs: ['key:Space'] }], outputError: 'KeyUp',
  })
  const panel = page.getByRole('region', { name: 'Diagnose' })
  await expect(panel).toContainText('XInput')
  await expect(panel).toContainText('Testpad')
  await expect(panel).toContainText('2 · Spiel')
  await expect(panel.locator('.axes')).toContainText('-0.250')
  await expect(panel.locator('.axes')).toContainText('0.850')
  await expect(panel.locator('.buttons .on')).toHaveText('X 1', { useInnerText: true })
  await expect(panel).toContainText('Taste X → key:Space')
  await expect(panel).toContainText('KeyUp')
})

test('Fehler beim Speichern stellt das registrierte Notfallkürzel wieder her', async ({ page }) => {
  await connect(page)
  await page.locator('.side .settings').click()
  await page.getByRole('tab', { name: 'Notfall' }).click()
  await page.getByRole('button', { name: 'Aufnehmen' }).click()
  await page.keyboard.press('Control+K')
  await expect(page.getByRole('alert')).toContainText('Hotkey belegt')
  await expect(page.locator('.hotkey .kbd')).toHaveText('Strg+Alt+Pause')
  await expect(page.locator('.head .saved')).toHaveCount(0)
})
