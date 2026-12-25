import { expect, test, type Page } from './german'
import type { CalibrationStatus } from '../src/lib/calibration'
import { mockTauri } from './tauri'

const stick: NonNullable<CalibrationStatus['values']>['sticks'][0] = { center: [0.1, 0], deadzone: 0.04, outer: [0.92, 0.94, 0.9, 0.97] }
const values: CalibrationStatus['values'] = {
  sticks: [stick, stick],
  triggers: [[0.04, 0.96], [0.02, 0.9]],
}

async function emit(page: Page, stage: CalibrationStatus['stage'], patch: Partial<CalibrationStatus> = {}) {
  const status: CalibrationStatus = {
    stage, token: stage === 'idle' ? 1 : 2, buttons: [], ready: false, error: null,
    corrected: [0, 0, 0, 0, 0, 0], progress: 0, values: null, ...patch,
  }
  await page.evaluate((calibration) => window.sendLive({
    calibration, calibrating: calibration.stage !== 'idle',
    devices: [{ key: 'pad', name: 'Testpad', family: 'xbox', active: true, identity: 'slot' }],
    leftStick: [0.1, 0], rightStick: [0.1, 0],
  }), status)
}

const button = (page: Page, name: string) => page.getByRole('button', { name, exact: true })
const commands = (page: Page) => page.evaluate(() => window.calls.filter(({ cmd }) => cmd === 'calibration_action').map(({ args }) => args))

async function start(page: Page) {
  await mockTauri(page)
  await page.goto('/')
  await button(page, 'Einstellungen').click()
  await page.getByRole('tab', { name: 'Kalibrierung' }).click()
  await emit(page, 'idle')
  await button(page, 'Hardwaretest starten').click()
  await emit(page, 'buttons', { buttons: ['West'] })
  await expect(page.getByText('X ✓')).toBeVisible()
}

test('Hardwaretest zeigt den Messbereich, sperrt unvollständige Daten und speichert erst nach der Vorschau', async ({ page }) => {
  await page.setViewportSize({ width: 960, height: 620 })
  await start(page)
  await button(page, 'Ruhe messen').click()
  await emit(page, 'rest', { progress: 0.5 })
  await expect(page.getByRole('progressbar')).toHaveJSProperty('value', 0.5)
  await emit(page, 'range', { values: { ...values, triggers: [[0.04, 0], [0.02, 0]] } })
  await expect(page.getByText('Totzone 2 % · Maximum 0 %')).toBeVisible()
  await expect(button(page, 'Vorschau')).toBeDisabled()
  await expect(button(page, 'Speichern')).toHaveCount(0)
  await emit(page, 'range', { values, ready: true })
  await button(page, 'Vorschau').click()
  await emit(page, 'preview', { values, ready: true })
  await expect(page.getByText('0.10 / 0.00')).toHaveCount(2)
  await expect(page.getByText('0.00 / 0.00')).toHaveCount(2)
  await expect(page.getByText('10 % · 4 %')).toHaveCount(2)
  await button(page, 'Speichern').click()
  await emit(page, 'release', { token: 3 })
  await expect(page.getByText(/Lass alle Tasten/)).toBeVisible()
  await emit(page, 'idle', { token: 3, values })
  await button(page, 'Zurücksetzen').click()
  await page.getByRole('alertdialog').getByRole('button', { name: 'Zurücksetzen' }).click()
  expect(await commands(page)).toEqual([
    { action: 'start', key: 'pad', token: 1 },
    { action: 'measure', key: 'pad', token: 2 },
    { action: 'preview', key: 'pad', token: 2 },
    { action: 'save', key: 'pad', token: 2 },
    { action: 'reset', key: 'pad', token: 3 },
  ])
})

test('Controller-Tasten navigieren während des Tests nicht und ein Tabwechsel bricht ab', async ({ page }) => {
  await start(page)
  await page.evaluate(() => window.sendLive({ buttons: ['LeftShoulder', 'East'] }))
  await expect(page.locator('html')).not.toHaveClass(/padnav/)
  await page.evaluate(() => window.sendLive({ buttons: [] }))
  await page.getByRole('tab', { name: 'Allgemein' }).click()
  expect(await commands(page)).toEqual([
    { action: 'start', key: 'pad', token: 1 },
    { action: 'cancel', key: 'pad', token: 2 },
  ])
})
