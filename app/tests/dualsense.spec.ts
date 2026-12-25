import { expect, test, type Page } from './german'
import { mockTauri } from './tauri'
import type { DeviceView } from '../src/lib/tauri'

const pad: DeviceView = {
  key: 'test-pad', instance: 9, name: 'DualSense', family: 'playstation', active: true,
  dualsense: { link: 'usb', armed: false, failed: false, resetPending: false, active: false },
}

async function open(page: Page, device: DeviceView, english = false) {
  await mockTauri(page)
  if (english) await page.addInitScript(() => localStorage.setItem('ypadder.lang', 'en'))
  await page.goto('/')
  await expect(page.locator('.welcome')).toBeVisible()
  await page.evaluate((device) => {
    const bridge = (window as unknown as { __TAURI_INTERNALS__: { invoke: (cmd: string, args: unknown) => Promise<unknown> } }).__TAURI_INTERNALS__
    const invoke = bridge.invoke
    bridge.invoke = async (cmd, args) => {
      if (!cmd.startsWith('dualsense_')) return invoke(cmd, args)
      window.calls.push({ cmd, args })
      if (cmd === 'dualsense_load') return {
        name: 'Desktop', layers: ['Basis', 'Spiel'], armed: false,
        preferences: { colors: [null, null], left: 0, right: 0 },
      }
    }
    window.events.profile({})
    window.sendLive({ devices: [device], device: device.name })
  }, device)
  await page.locator('.side .settings').click()
  await page.getByRole('tab', { name: english ? 'Diagnostics' : 'Diagnose' }).click()
  return page.getByRole('group', { name: 'DualSense' })
}

test('USB speichert Ebenenfarben und Trigger erst nach expliziter Freigabe', async ({ page }) => {
  await page.setViewportSize({ width: 960, height: 620 })
  const panel = await open(page, pad)
  await expect(panel).toContainText('USB · Experimentell')
  await expect(panel).toContainText('An echter Hardware ungeprüft.')
  await panel.getByText('Licht und Trigger').click()
  const allow = panel.getByRole('checkbox', { name: /Beim Speichern/ })
  await expect(allow).not.toBeChecked()
  await expect(allow).toBeDisabled()
  await panel.getByRole('checkbox', { name: '2 · Spiel' }).check()
  await panel.getByLabel('Farbe für Spiel').fill('#0077ff')
  const left = panel.getByRole('slider', { name: 'L2' })
  await left.press('ArrowRight')
  await left.press('ArrowRight')
  await panel.getByRole('slider', { name: 'R2' }).press('End')
  await allow.check()
  await panel.getByText('Speichern', { exact: true }).click()
  const confirm = page.getByRole('alertdialog')
  await confirm.getByText('Abbrechen').click()
  expect(await page.evaluate(() => window.calls.some((c) => c.cmd === 'dualsense_save'))).toBe(false)
  await panel.getByText('Speichern', { exact: true }).click()
  await confirm.getByRole('button', { name: 'Freigeben' }).click()
  await expect(panel.getByText('Licht und Trigger')).toBeVisible()
  expect(await page.evaluate(() => window.calls.find((c) => c.cmd === 'dualsense_save')?.args)).toEqual({
    instance: 9, key: 'test-pad', profile: 'desktop',
    preferences: { colors: [null, [0, 119, 255]], left: 2, right: 8 }, armed: true,
  })
})

test('Bluetooth warns about DirectInput, follows the player and stops all effects', async ({ page }) => {
  await page.setViewportSize({ width: 1920, height: 1080 })
  const panel = await open(page, {
    ...pad, player: { id: 'game', profile: 'Game', running: true, layer: 0 },
    dualsense: { ...pad.dualsense!, link: 'bluetooth', armed: true, active: true },
  }, true)
  await expect(panel).toContainText('Bluetooth · Experimental')
  await panel.getByText('Light and triggers').click()
  await expect(panel).toContainText('DirectInput')
  await panel.getByText('Stop all effects').click()
  expect(await page.evaluate(() => window.calls.filter((c) => c.cmd.startsWith('dualsense_')))).toEqual([
    { cmd: 'dualsense_load', args: { instance: 9, key: 'test-pad', profile: 'game' } },
    { cmd: 'dualsense_stop', args: { instance: 9 } },
  ])
})

test('Unbekannte Geräte haben keine DualSense-Ausgabe, Fehler bleiben sichtbar', async ({ page }) => {
  const panel = await open(page, { ...pad, dualsense: null })
  await expect(panel).toBeVisible()
  await expect(panel.getByText('Licht und Trigger')).toHaveCount(0)
  await page.evaluate((device) => window.sendLive({ devices: [device] }), {
    ...pad, dualsense: { ...pad.dualsense!, failed: true, resetPending: true },
  })
  await expect(panel.getByRole('alert')).toContainText('Zurücksetzen fehlgeschlagen')
  await panel.getByText('Licht und Trigger').click()
  await panel.getByRole('slider', { name: 'L2' }).press('ArrowRight')
  await expect(panel.getByRole('checkbox', { name: /Beim Speichern/ })).toBeDisabled()
  await panel.getByText('Zurücksetzen', { exact: true }).click()
  await expect(panel.getByRole('slider', { name: 'L2' })).toHaveValue('0')
  await page.evaluate(() => window.sendLive({ devices: [] }))
  await expect(panel).toHaveCount(0)
  expect(await page.evaluate(() => window.calls.some((c) => c.cmd === 'dualsense_save'))).toBe(false)
})
