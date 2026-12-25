import { expect, test, type Page } from './german'
import { mockTauri } from './tauri'

async function open(page: Page) {
  await page.getByRole('button', { name: 'Profilaktionen' }).click()
  await page.getByText('Controller-Layout', { exact: true }).click()
  return page.getByRole('dialog', { name: /Controller-Layout/ })
}

test('Layout speichert Positionen und Bild. Ziehen im Dialog lässt die Belegungen unverändert', async ({ page }) => {
  await page.setViewportSize({ width: 960, height: 620 })
  await page.goto('/')
  await page.getByRole('button', { name: 'Demo-Profil', exact: true }).click()
  const original = await page.locator('[data-callout="button.south"]').getAttribute('aria-label')
  const editor = await open(page)
  const a = editor.locator('[data-layout="Button1"]')
  const x = editor.getByRole('spinbutton', { name: 'X', exact: true })
  const rect = (await a.boundingBox())!
  await page.mouse.move(rect.x + 10, rect.y + 10)
  await page.mouse.down()
  await page.mouse.move(rect.x - 55, rect.y + 70, { steps: 4 })
  await page.mouse.up()
  const moved = Number(await x.inputValue())
  expect(moved).toBeLessThan(400)
  await a.press('Shift+ArrowLeft')
  await expect(x).toHaveValue(String(moved - 10))
  await x.fill('35')
  await x.blur()
  await editor.getByLabel('Beschriftung').fill('JMP')
  await editor.getByLabel('Controllerbild').setInputFiles('src-tauri/icons/128x128.png')
  await expect(editor.locator('image')).toHaveCount(1)
  await editor.getByRole('button', { name: 'Speichern' }).click()
  await expect(editor).toHaveCount(0)
  const saved = page.locator('[data-pad="button.south"]')
  await expect(saved).toHaveAttribute('transform', /^translate\(35 /)
  await expect(saved).toContainText('JMP')
  await expect(page.locator('[data-callout="button.south"]')).toHaveAttribute('aria-label', original!)
  await saved.dragTo(page.locator('[data-pad="button.north"]'))
  await expect(page.locator('[data-callout="button.north"]')).toHaveAttribute('aria-label', /Leertaste/)
  await expect(saved).toHaveAttribute('transform', /^translate\(35 /)
  await page.reload()
  await page.getByRole('button', { name: 'Demo-Profil', exact: true }).click()
  await expect(page.locator('.pad image')).toHaveCount(1)
  await expect(saved).toContainText('JMP')
  await open(page)
  await editor.getByRole('button', { name: 'Vom Bild entfernen' }).click()
  await page.keyboard.press('Escape')
  await expect(editor).toHaveCount(0)
  await expect(saved).toContainText('JMP')
  await open(page)
  await editor.getByRole('button', { name: 'Zurücksetzen' }).click()
  await editor.getByRole('button', { name: 'Speichern' }).click()
  await expect(page.locator('.pad image')).toHaveCount(0)
})

test('Xpadder-Import und -Export sowie Sperre bei Gerätewechsel', async ({ page }) => {
  await mockTauri(page)
  await page.addInitScript(() => {
    const tauri = (window as any).__TAURI_INTERNALS__
    const invoke = tauri.invoke
    tauri.invoke = (cmd: string, args: any) => {
      if (cmd === 'import_layout') {
        if (!new TextDecoder().decode(args).includes('DataType=Controller')) throw new Error('Daten fehlen')
        return Promise.resolve({ layout: { points: { Button5: { x: 136, y: 96, name: 'LB' } }, pixels: null, source: '' }, warnings: 0 })
      }
      if (cmd === 'export_layout') return Promise.resolve(args.layout.points.Button5.x === 136)
      if (cmd === 'set_layout') {
        window.calls.push({ cmd, args })
        return Promise.resolve()
      }
      return invoke(cmd, args)
    }
  })
  await page.goto('/')
  await page.evaluate(() => {
    window.events.profile({})
    window.sendLive({ devices: [{ key: 'one', name: 'Pad 1', active: true, family: 'xbox' }] })
  })
  const editor = await open(page)
  await editor.getByLabel('Controllerdatei').setInputFiles('../crates/yp-formats/tests/data/ble_xinput.xpaddercontroller')
  await expect(editor.locator('[data-layout]')).toHaveCount(1)
  await editor.getByRole('button', { name: /Xpadder exportieren/ }).click()
  await expect(editor.getByRole('status')).toContainText('Layout exportiert')
  await page.evaluate(() => window.sendLive({ devices: [] }))
  await expect(editor.getByRole('alert')).toContainText('Aktiver Controller geändert')
  await expect(editor.getByRole('button', { name: 'Speichern' })).toBeDisabled()
  await page.evaluate(() => window.sendLive({ devices: [{ key: 'one', name: 'Pad 1', active: true, family: 'xbox' }] }))
  await editor.getByRole('button', { name: 'Speichern' }).click()
  await expect(editor).toHaveCount(0)
  expect(await page.evaluate(() => window.calls.find(({ cmd }) => cmd === 'set_layout')?.args)).toMatchObject({
    device: 'one', layout: { points: { Button5: { x: 136, y: 96 } } },
  })
})
