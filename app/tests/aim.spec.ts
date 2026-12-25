import { expect, test, type Page } from './german'
import { mockTauri } from './tauri'

const control = (page: Page, id: string) => page.locator(`[data-callout="${id}"]`)
const button = (page: Page, name: string) => page.getByRole('button', { name, exact: true })

async function demo(page: Page) {
  await page.setViewportSize({ width: 960, height: 620 })
  await page.goto('/')
  await button(page, 'Demo-Profil').click()
  await expect(page.locator('.pname')).toHaveText('Demo-Profil')
}

test('Flick Stick, Visierwerte, Menütaste und Gyro-Pause bleiben unabhängig', async ({ page }) => {
  await demo(page)
  await control(page, 'stick.right').click()
  await button(page, 'Flick Stick und Drehkalibrierung').click()
  await expect(page.getByText('Drehkalibrierung · experimentell')).toBeVisible()
  await page.getByLabel('Normal · 360°').fill('6000')
  await page.getByLabel('Normal · 360°').blur()
  await page.getByLabel('Visier · 360°').fill('9000')
  await page.getByLabel('Visier · 360°').blur()
  await page.getByLabel('Drehwerte für den Gyro verwenden').check()
  await page.getByLabel('Flick Stick am rechten Stick').check()
  await page.getByLabel('Für Menüs halten').selectOption('button.right_shoulder')
  await page.getByLabel('Wann der Gyro aktiv ist').selectOption('unless')
  await page.getByLabel('Taste für den Gyro').selectOption('button.west')
  await control(page, 'button.south').click()
  await control(page, 'gyro').click()
  await expect(page.getByLabel('Flick Stick am rechten Stick')).toBeChecked()
  await expect(page.getByLabel('Normal · 360°')).toHaveValue('6000')
  await expect(page.getByLabel('Visier · 360°')).toHaveValue('9000')
  await expect(page.getByLabel('Für Menüs halten')).toHaveValue('button.right_shoulder')
  await expect(page.getByLabel('Taste für den Gyro')).toHaveValue('button.west')
  await expect(page.getByLabel('Wann der Gyro aktiv ist')).toHaveValue('unless')
  await page.getByLabel('Normal · 360°').fill('20')
  await page.getByLabel('Normal · 360°').blur()
  await expect(page.getByLabel('Normal · 360°')).toHaveValue('6000')
})

test('Touchpad trennt Zonen, Wischrichtung und mechanischen Klick', async ({ page }) => {
  await demo(page)
  await control(page, 'touchpad').click()
  await page.getByLabel(/Zonen und Wischgesten/).check()
  await expect(page.locator('.gestures button')).toHaveCount(7)
  for (const [gesture, key] of [['Links tippen', 'a'], ['Nach rechts wischen', 'q']]) {
    await page.getByRole('button', { name: new RegExp(gesture) }).click()
    await button(page, '+ Taste').click()
    await page.keyboard.press(key)
    await expect(button(page, key.toUpperCase() + ' entfernen')).toBeVisible()
    await button(page, 'Zurück zum Touchpad').click()
  }
  await expect(page.getByRole('button', { name: /Links tippen/ })).toContainText('A')
  await expect(page.getByRole('button', { name: /Nach rechts wischen/ })).toContainText('Q')
  await expect(button(page, 'Q entfernen')).toHaveCount(0)
  await page.getByLabel(/Zonen und Wischgesten/).uncheck()
  await expect(page.getByLabel(/Touchpad als Trackpad/)).toBeVisible()
  await expect(page.locator('.gestures button')).toHaveCount(0)
})

async function measurement(page: Page) {
  await mockTauri(page)
  await page.goto('/')
  await expect(page.locator('.welcome')).toBeVisible()
  await page.evaluate(() => {
    window.events.profile({ name: 'Spiel' })
    window.sendLive({
      devices: [{ key: 'pad', active: true, name: 'Pad', family: 'playstation' }],
      hasGyro: true, mappingName: 'Spiel', enabled: true, turnMeter: [1, 200],
    })
  })
  await control(page, 'gyro').click()
  await page.getByText('Drehung im Spiel messen', { exact: true }).click()
  await page.getByLabel('Messung für').selectOption('ads_turn')
  await button(page, 'Messung starten').click()
}

test('Messassistent übernimmt nur bestätigte Einheiten für die gewählte Zielart', async ({ page }) => {
  await measurement(page)
  await page.evaluate(() => window.sendLive({ turnMeter: [1, -1300] }))
  await expect(page.getByText('1500 Mauseinheiten')).toBeVisible()
  await button(page, 'Messung stoppen').click()
  await page.getByLabel('Beobachteter Winkel in Grad').fill('90')
  expect(await page.evaluate(() => window.calls.filter((c) => c.cmd === 'set_gyro'))).toHaveLength(0)
  await button(page, '6000 Einheiten für 360° übernehmen').click()
  expect(await page.evaluate(() => window.calls.filter((c) => c.cmd === 'set_gyro'))).toMatchObject([
    { args: { gyro: { aim: { ads_turn: 6000, turn: 4320, flick: false } } } },
  ])
})

test('Messung verwirft den Zwischenstand bei einem Wechsel der Engine', async ({ page }) => {
  await measurement(page)
  await page.evaluate(() => window.sendLive({ turnMeter: [2, 900] }))
  await expect(page.getByText(/Ausgabe unterbrochen/)).toBeVisible()
  await expect(button(page, 'Messung stoppen')).toHaveCount(0)
  expect(await page.evaluate(() => window.calls.filter((c) => c.cmd === 'set_gyro'))).toHaveLength(0)
})

test('Gyro-Kalibrierung zeigt Ruhepunkt und korrigierte Vorschau', async ({ page }) => {
  await mockTauri(page)
  await page.goto('/')
  await button(page, 'Einstellungen').click()
  await page.getByRole('tab', { name: 'Kalibrierung' }).click()
  await page.evaluate(() => {
    const s = { center: [0, 0] as [number, number], deadzone: 0.02, outer: [1, 1, 1, 1] as [number, number, number, number] }
    window.sendLive({
      devices: [{ key: 'pad', active: true, name: 'Pad', family: 'playstation' }],
      hasGyro: true, gyro: [0.2, 2.5, -0.5],
      calibration: {
        token: 1, stage: 'preview', buttons: [], ready: true, error: null, progress: 1,
        corrected: [0, 0, 0, 0, 0, 0],
        values: { sticks: [s, s], triggers: [[0, 1], [0, 1]], gyro_bias: [0.2, 0.5, -0.5] },
      },
    })
  })
  await expect(page.getByText(/Gyro-Ruhepunkt XYZ/)).toContainText('0.20 / 0.50 / -0.50')
  await expect(page.getByText(/0.00 \/ 2.00 \/ 0.00/)).toBeVisible()
})

test('Englische Oberfläche kennzeichnet ungeprüfte Funktionen und bleibt im kleinen Fenster bedienbar', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('ypadder.lang', 'en'))
  await page.setViewportSize({ width: 960, height: 620 })
  await mockTauri(page)
  await page.goto('/')
  await expect(page.locator('.welcome')).toBeVisible()
  await page.evaluate(() => {
    window.events.profile({ name: 'Example' })
    window.sendLive({ hasGyro: true, hasTouchpad: true })
  })
  await control(page, 'gyro').click()
  await expect(page.getByText('Turn calibration · experimental')).toBeVisible()
  await page.getByText('Measure a turn in game').click()
  await expect(button(page, 'Start measuring')).toBeDisabled()
  await expect(page.locator('.insp')).not.toContainText('Drehkalibrierung')
  expect(await page.locator('.insp').evaluate((el) => el.scrollWidth <= el.clientWidth + 1)).toBe(true)
  await control(page, 'touchpad').click()
  await expect(page.getByText('Zones and swipes · experimental')).toBeVisible()
})
