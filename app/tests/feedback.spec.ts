
import { expect, test } from './german'

test('Overlay bleibt transparent, bestätigt sichtbare Menüs und ignoriert alte Zustände', async ({ page }) => {
  await page.setViewportSize({ width: 960, height: 620 })
  await page.addInitScript(() => {
    Object.assign(window, {
      __TAURI_INTERNALS__: {
        transformCallback: (fn: unknown) => fn,
        invoke: async (cmd: string, args: { handler: (value: unknown) => void; revision: number }) => {
          if (cmd === 'plugin:event|listen') {
            window.addEventListener('test-frame', (e) => args.handler({ payload: (e as CustomEvent).detail }))
            return 1
          }
          if (cmd === 'overlay_ready') document.body.dataset.ready = 'true'
          if (cmd === 'overlay_rendered') document.body.dataset.frame = String(args.revision)
        },
      },
    })
  })
  await page.goto('/#overlay')
  await expect(page.locator('body')).toHaveAttribute('data-ready', 'true')
  await expect(page.locator('body')).toHaveCSS('background-color', 'rgba(0, 0, 0, 0)')
  await expect(page.locator('#app')).toHaveCSS('pointer-events', 'none')
  const display = (revision: number, position: string, menu = false) => page.evaluate((detail) => {
    window.dispatchEvent(new CustomEvent('test-frame', { detail }))
  }, {
    revision, position, profile: 'Flug', layer: 1, layerName: 'Fahrwerk',
    menu: menu ? { name: 'Schnellwahl', labels: ['Start', 'Karte', 'Licht', 'Funk'], selected: 1 } : null,
  })
  await display(1, 'bottomRight')
  const indicator = page.locator('.indicator')
  await expect(indicator).toContainText('Flug')
  await expect(indicator).toContainText('Fahrwerk')
  await expect(indicator).toHaveCSS('right', '24px')
  await expect(indicator).toHaveCSS('bottom', '24px')
  await display(2, 'off', true)
  await expect(indicator).toHaveCount(0)
  await expect(page.locator('.radial')).toBeVisible()
  await expect(page.locator('.radial [aria-pressed=true]')).toHaveAccessibleName(/Karte/)
  await expect(page.locator('body')).toHaveAttribute('data-frame', '2')
  await display(1, 'topRight')
  await expect(page.locator('.radial')).toBeVisible()
  await display(3, 'topLeft')
  await expect(page.locator('.radial')).toHaveCount(0)
  await expect(indicator).toHaveCSS('left', '24px')
  await expect(indicator).toHaveCSS('top', '24px')
  await display(4, 'off')
  await expect(indicator).toHaveCount(0)
})

test('Position und Ebenenbestätigung werden separat gespeichert', async ({ page }) => {
  await page.goto('/')
  await page.getByRole('button', { name: 'Demo-Profil', exact: true }).click()
  const settings = page.locator('.side .settings')
  await settings.click()
  const position = page.getByLabel('Profil und Ebene einblenden')
  const confirmation = page.getByLabel('Beim Ebenenwechsel kurz vibrieren')
  await expect(position).toHaveValue('off')
  await expect(confirmation).not.toBeChecked()
  await position.selectOption('bottomLeft')
  await confirmation.check()
  await page.getByRole('button', { name: '← Zurück zum Editor' }).click()
  await settings.click()
  await expect(position).toHaveValue('bottomLeft')
  await expect(confirmation).toBeChecked()
  await position.selectOption('off')
  await expect(confirmation).toBeChecked()
})

test('Vibration ergänzt die Tastaturbelegung und lässt sich anpassen und rückgängig machen', async ({ page }) => {
  await page.goto('/')
  await page.getByRole('button', { name: 'Demo-Profil', exact: true }).click()
  await page.getByRole('button', { name: /Maus, Makro/ }).first().click()
  await page.getByRole('menuitem', { name: 'Vibration', exact: true }).click()
  const strength = page.getByLabel('Vibrationsstärke in Prozent')
  const duration = page.getByLabel('Vibrationsdauer in Millisekunden')
  await expect(strength).toHaveValue('40')
  await strength.fill('75')
  await strength.blur()
  await expect(page.locator('.chip').filter({ hasText: 'Vibration 75 % · 180 ms' })).toBeVisible()
  await duration.fill('640')
  await duration.blur()
  await expect(page.locator('.chip').filter({ hasText: 'Vibration 75 % · 640 ms' })).toBeVisible()
  await duration.fill('9000')
  await duration.blur()
  await expect(duration).toHaveValue('640')
  await page.keyboard.press('Control+z')
  await expect(duration).toHaveValue('180')
  await expect(page.getByRole('button', { name: 'Leertaste entfernen' })).toBeVisible()
})
