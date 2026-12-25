import { expect, test, type Page } from './german'
import { mockTauri } from './tauri'
import type { DeviceView } from '../src/lib/tauri'

const pad: DeviceView = {
  key: 'one', name: 'Wave', instance: 5, active: true, family: 'generic', identity: 'path',
  setup: {
    needsSetup: false, choices: [], pressed: false, extras: ['button.left_paddle1'],
    capture: { buttons: [false, false, false], axes: [0, -1], hats: [0] },
  },
}

async function setup(page: Page, device = pad) {
  await mockTauri(page)
  await page.goto('/')
  await expect(page.locator('.welcome')).toBeVisible()
  await page.evaluate((device) => {
    const bridge = (window as unknown as { __TAURI_INTERNALS__: { invoke: (cmd: string, args: unknown) => Promise<unknown> } }).__TAURI_INTERNALS__
    const invoke = bridge.invoke
    bridge.invoke = async (cmd, args) => {
      if (!cmd.startsWith('controller_')) return invoke(cmd, args)
      window.calls.push({ cmd, args })
      if (cmd === 'controller_begin') return {
        preferences: { name: '', icon: '', inputs: {} }, defaults: { b0: ['button.south'] },
        copies: [{ key: 'two', name: 'Ocean', icon: '★', number: 2 }],
      }
    }
    window.sendLive({ devices: [device], device: device.name })
  }, device)
  await page.locator('.side .setup').click()
  return page.getByRole('dialog')
}

async function sample(page: Page, button = -1, axes = [0, -1], hat = 0) {
  const capture = { buttons: [0, 1, 2].map((i) => i === button), axes, hats: [hat] }
  await page.evaluate((d) => window.sendLive({ devices: [d] }), { ...pad, setup: { ...pad.setup!, capture } })
}

test('Aufnahme trennt gespiegelte Tasten, Rücktasten, Achsen und Steuerkreuz', async ({ page }) => {
  await page.setViewportSize({ width: 960, height: 620 })
  const dialog = await setup(page)
  await expect(dialog).toContainText('Kennung gilt für den Anschluss')
  await dialog.getByLabel('Gerätename').fill('Reise')
  await dialog.getByLabel('Symbol').fill('◆')
  const target = dialog.getByLabel('Ziel am Controller')
  const capture = dialog.getByRole('button', { name: 'Eingang erfassen' })
  await target.selectOption('button.left_paddle1')
  await capture.click()
  await sample(page, 0)
  await expect(page.getByRole('alertdialog')).toContainText('gespiegelte Taste')
  await page.getByRole('alertdialog').getByText('Abbrechen').click()
  await sample(page)
  await capture.click()
  await sample(page, 1)
  await expect(dialog.locator('.row')).toContainText('Rücktaste links 1')
  await sample(page)
  await target.selectOption('button.extra32')
  await capture.click()
  await sample(page, 2)
  await expect(dialog.locator('.row')).toHaveCount(2)
  await sample(page)
  await target.selectOption('stick.left.y')
  await capture.click()
  await sample(page, -1, [-0.8, -1])
  await expect(dialog.locator('.row')).toHaveCount(3)
  await sample(page)
  await target.selectOption('trigger.right')
  await capture.click()
  await sample(page, -1, [0, 1])
  await expect(dialog.locator('.row')).toHaveCount(4)
  await sample(page)
  await target.selectOption('button.dpad_right')
  await capture.click()
  await sample(page, -1, [0, -1], 2)
  await expect(dialog.locator('.row')).toHaveCount(5)
  await sample(page)
  await dialog.getByText('Speichern').click()
  await expect(dialog).toHaveCount(0)
  expect(await page.evaluate(() => window.calls.find((c) => c.cmd === 'controller_save')?.args)).toEqual({
    instance: 5, copyFrom: null, preferences: {
      icon: '◆', name: 'Reise', inputs: {
        'button.left_paddle1': { source: 'b1', rest: 0, direction: 1 },
        'button.extra32': { source: 'b2', rest: 0, direction: 1 },
        'stick.left.y': { source: 'a0', rest: 0, direction: -1 },
        'trigger.right': { source: 'a1', rest: -1, direction: 1 },
        'button.dpad_right': { source: 'h0.2', rest: 0, direction: 1 },
      },
    },
  })
})

test('Unklare Gerätezuordnung bindet nur die bestätigte Verbindung', async ({ page }) => {
  const dialog = await setup(page, {
    ...pad, identity: 'slot', key: 'pending:5',
    setup: { ...pad.setup!, pressed: true, choices: [{ name: 'Reise', key: 'two', icon: '', number: 2 }] },
  })
  await expect(dialog).toContainText('Steckplatz')
  await expect(dialog).toContainText('Taste erkannt')
  await dialog.getByText('Reise').click()
  await expect(dialog).toHaveCount(0)
  expect(await page.evaluate(() => window.calls.filter((c) => c.cmd.startsWith('controller_')))).toEqual([
    { cmd: 'controller_confirm', args: { instance: 5, key: 'two' } },
  ])
})

test('English setup requires confirmation before copying, escape discards the draft', async ({ page }) => {
  await page.setViewportSize({ width: 1920, height: 1080 })
  await page.addInitScript(() => localStorage.setItem('ypadder.lang', 'en'))
  const dialog = await setup(page)
  await expect(dialog).toContainText('Set up controller')
  await dialog.getByLabel('From an identical model').selectOption('two')
  await dialog.getByText('Transfer', { exact: true }).click()
  await page.getByRole('alertdialog').getByText('Cancel').click()
  await page.keyboard.press('Escape')
  await expect(dialog).toHaveCount(0)
  expect(await page.evaluate(() => window.calls.filter((c) => c.cmd.startsWith('controller_')).map((c) => c.cmd))).toEqual(['controller_begin', 'controller_cancel'])
  await page.locator('.side .setup').click()
  await dialog.getByLabel('From an identical model').selectOption('two')
  await dialog.getByText('Transfer', { exact: true }).click()
  await page.getByRole('alertdialog').getByText('Transfer', { exact: true }).click()
  await expect(dialog).toHaveCount(0)
  expect(await page.evaluate(() => window.calls.find((c) => c.cmd === 'controller_save')?.args)).toMatchObject({ instance: 5, copyFrom: 'two' })
})
