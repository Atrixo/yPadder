import { expect, test } from './german'
import type { DeviceView } from '../src/lib/tauri'
import { mockTauri } from './tauri'

const primary: DeviceView = {
  key: '054c:0ce6:path-1', instance: 1, name: 'DualSense', family: 'playstation', active: true,
  connection: 'bluetooth', identity: 'path', vendorId: 0x054c, productId: 0x0ce6, rumble: true,
  battery: { status: 'charging', percent: 64, level: null },
}
const second: DeviceView = {
  ...primary, key: '054c:0ce6:path-2', instance: 2, active: false, connection: 'wireless',
  battery: { status: 'battery', percent: null, level: 'low' },
}

test.beforeEach(async ({ page }) => {
  await mockTauri(page)
  await page.goto('/')
  await expect(page.locator('.welcome')).toBeVisible()
})

test('Gleiche Controller bleiben bei neuer Reihenfolge unterscheidbar und gezielt ansprechbar', async ({ page }) => {
  await page.setViewportSize({ width: 960, height: 620 })
  await page.evaluate((devices) => {
    const bridge = (window as unknown as { __TAURI_INTERNALS__: { invoke: (cmd: string, args: unknown) => Promise<unknown> } }).__TAURI_INTERNALS__
    const invoke = bridge.invoke
    bridge.invoke = async (cmd, args) => {
      if (cmd === 'rumble_test' || cmd === 'set_preferred_device') {
        window.calls.push({ cmd, args })
        return
      }
      return invoke(cmd, args)
    }
    window.sendLive({ devices, device: devices[0].name })
  }, [primary, second])
  const first = page.locator('.side .dev').filter({ hasText: 'DualSense · 1' })
  const other = page.locator('.side .dev').filter({ hasText: 'DualSense · 2' })
  await expect(first).toContainText('Lädt · 64 %')
  await expect(first.locator('meter')).toHaveAttribute('value', '64')
  await expect(other).toContainText('Akku niedrig')
  await expect(other).not.toContainText('%')
  await other.locator('.pinbtn').click()
  await page.evaluate((devices) => window.sendLive({ devices }), [second, primary])
  await expect(other.locator('.pinbtn')).toHaveAttribute('aria-pressed', 'true')
  await page.locator('.side .settings').click()
  await page.getByRole('tab', { name: 'Diagnose' }).click()
  const details = page.getByRole('group', { name: 'DualSense · 1' })
  await expect(details).toContainText('Bluetooth')
  await expect(details).toContainText('054C / 0CE6')
  await expect(details).toContainText('Gerätepfad')
  await page.getByRole('button', { name: 'DualSense · 2 vibrieren lassen' }).click()
  const calls = await page.evaluate(() => window.calls.filter((c) => ['rumble_test', 'set_preferred_device'].includes(c.cmd)))
  expect(calls).toEqual([
    { cmd: 'set_preferred_device', args: { key: second.key } },
    { cmd: 'rumble_test', args: { key: second.key, instance: 2 } },
  ])
  await page.evaluate((devices) => window.sendLive({ devices }), [primary])
  await expect(page.locator('.side .gone')).toContainText('fest gewählt, nicht verbunden')
  await page.evaluate((devices) => window.sendLive({ devices }), [{ ...second, instance: 3 }, primary])
  await expect(page.locator('.side .gone')).toHaveCount(0)
  await expect(other.locator('.pinbtn')).toHaveAttribute('aria-pressed', 'true')
})

test('Ein Controller zeigt unbekannten Ladestand, Null und Kabelbetrieb ohne erfundene Werte', async ({ page }) => {
  const battery = page.locator('.side .battery')
  for (const [status, percent, expected] of [['unknown', null, 'Akku unbekannt'], ['battery', 0, '0 %'], ['wired', null, 'Kabelbetrieb']] as const) {
    await page.evaluate((device) => window.sendLive({ devices: [device], device: device.name }), {
      ...primary, battery: { status, percent, level: null },
    })
    await expect(battery).toHaveText(expected)
    await expect(battery.locator('meter')).toHaveCount(percent === null ? 0 : 1)
  }
})

test('Diagnose kennzeichnet den Windows-Wert und entfernt den Hinweis bei einer direkten Messung', async ({ page }) => {
  await page.locator('.side .settings').click()
  await page.getByRole('tab', { name: 'Diagnose' }).click()
  const details = page.getByRole('group', { name: 'DualSense' })
  for (const windowsReported of [true, false]) {
    const device: DeviceView = { ...primary, battery: { status: 'battery', percent: 100, level: null, windowsReported } }
    await page.evaluate((d) => window.sendLive({ devices: [d], device: d.name }), device)
    await expect(details).toContainText('100 %')
    await expect(details.getByText(/letzter Windows-Meldung/)).toHaveCount(windowsReported ? 1 : 0)
  }
})
