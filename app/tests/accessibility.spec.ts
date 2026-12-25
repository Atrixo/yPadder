import { expect, test, type Page } from './german'
import { mockTauri } from './tauri'

const button = (page: Page, name: string) => page.getByRole('button', { name, exact: true })
const control = (page: Page, id: string) => page.locator(`[data-callout="${id}"]`)

async function tools(page: Page) {
  await button(page, 'Profilaktionen').click()
  await page.getByRole('menuitem', { name: 'Ebenen und Einhandmodus' }).click()
  await expect(page.getByRole('dialog')).toBeVisible()
}

test('gehaltene Karte zeigt eigene und geerbte Belegungen aus Fahrzeug und Basis', async ({ page }) => {
  await page.setViewportSize({ width: 960, height: 620 })
  await mockTauri(page)
  await page.goto('/')
  await expect(page.locator('.welcome')).toBeVisible()
  await page.evaluate(() => {
    window.events.profile({
      layers: ['Basis', 'Fahrzeug', 'Karte'].map((name, i) => ({ name, transparent: !!i })),
      bindings: [['south', 0, 'Q'], ['south', 1, 'W'], ['south', 2, 'E'], ['east', 1, 'F'], ['west', 0, 'J']].map(([control, layer, label]) => ({
        control: 'button.' + control, layer: Number(layer), trigger: 'press', holdMs: null, turboDuty: null, turboHz: null,
        toggle: false, outputs: [{ id: 'key:Key' + label, label: String(label) }],
      })),
    })
  })
  await tools(page)
  const d = page.getByRole('dialog')
  await d.getByLabel('Eingerastet').selectOption({ label: 'Fahrzeug' })
  await d.getByLabel('Darüber gehalten').selectOption({ label: 'Karte' })
  for (const [label, winner, output] of [['Taste A', 'Karte', 'E'], ['Taste B', 'Fahrzeug', 'F'], ['Taste X', 'Basis', 'J']]) {
    const row = d.getByRole('row').filter({ hasText: label })
    await expect(row).toContainText(winner)
    await expect(row).toContainText('Drücken · ' + output)
  }
  await d.getByLabel('Darüber gehalten').selectOption({ label: 'Keine' })
  await expect(d.getByRole('row').filter({ hasText: 'Taste A' })).toContainText('Fahrzeug')
  expect(await d.evaluate((el) => el.scrollWidth <= el.clientWidth && el.scrollHeight <= el.clientHeight)).toBe(true)
})

test('Einhandmodus speichert Frist und kopiert eine Kombination als Ausweichbelegung', async ({ page }) => {
  await page.goto('/')
  await button(page, 'Demo-Profil').click()
  await button(page, 'Auslöser oder Kombination hinzufügen').click()
  await page.getByRole('menuitem', { name: 'Schulter LB' }).click()
  const chord = page.locator('.insp .row').filter({ hasText: 'LB +' })
  await chord.getByRole('button', { name: '+ Taste', exact: true }).click()
  await page.keyboard.press('q')
  await expect(button(page, 'Q entfernen')).toBeVisible()
  await tools(page)
  await button(page, 'Einhandmodus').click()
  const d = page.getByRole('dialog')
  await d.getByLabel('Einhandmodus für dieses Profil').check()
  await d.getByRole('slider').press('ArrowRight')
  await button(page, 'Speichern').click()
  await expect(button(page, 'Speichern')).toBeDisabled()
  await d.getByLabel('Freie Taste').selectOption('button.east')
  await button(page, 'Ausweichbelegung hinzufügen').click()
  await expect(d).toContainText('Ausweichbelegung für Taste B hinzugefügt.')
  await page.keyboard.press('Escape')
  await control(page, 'button.east').click()
  await expect(button(page, 'Q entfernen')).toBeVisible()
  await page.keyboard.press('Control+z')
  await expect(button(page, 'Q entfernen')).toHaveCount(0)
  await tools(page)
  await button(page, 'Einhandmodus').click()
  await expect(d.getByLabel('Einhandmodus für dieses Profil')).toBeChecked()
  await expect(d.getByRole('slider')).toHaveValue('1300')
})

test('Textbausteine werden explizit gespeichert und bieten weder Turbo noch Einrasten', async ({ page }) => {
  await page.goto('/')
  await button(page, 'Demo-Profil').click()
  await control(page, 'button.east').click()
  await page.getByText('+ Textbaustein', { exact: true }).click()
  await page.getByRole('textbox', { name: 'Textbaustein' }).fill('Grüße aus Köln')
  await button(page, 'Text speichern').click()
  await expect(button(page, 'Textbaustein entfernen')).toBeVisible()
  await expect(page.locator('.insp').getByLabel('Turbo')).toHaveCount(0)
  await expect(page.locator('.insp').getByLabel('Einrasten')).toHaveCount(0)
  await button(page, 'Textbaustein entfernen').click()
  await expect(button(page, 'Textbaustein entfernen')).toHaveCount(0)
  await page.keyboard.press('Control+z')
  await expect(button(page, 'Textbaustein entfernen')).toBeVisible()
})

for (const locale of ['de', 'en']) {
  test(`Bildschirmtastatur sendet im Test nur simulierte Tastencodes (${locale})`, async ({ page }) => {
    await mockTauri(page)
    await page.addInitScript((lang) => localStorage.setItem('ypadder.lang', lang), locale)
    await page.setViewportSize({ width: 940, height: 360 })
    await page.goto('/#osk')
    const rows = page.locator('.osk .row')
    await expect(rows).toHaveCount(5)
    if (locale === 'en') await button(page, 'US · QWERTY').click()
    await expect(rows.nth(1)).toContainText('qwertz')
    for (const ch of ['z', 'y', 'ä', 'ö', 'ü', 'ß']) await button(page, ch).click()
    await button(page, '⇧').click()
    await button(page, 'Ä').click()
    await button(page, 'AltGr').click()
    await button(page, '@').click()
    const ctrl = locale === 'de' ? 'Strg' : 'Ctrl'
    await button(page, ctrl).click()
    await button(page, 'z').click()
    await button(page, 'DE · QWERTZ').click()
    await expect(rows.nth(1)).toContainText('qwerty')
    for (const ch of ['z', 'y']) await button(page, ch).click()
    await button(page, '⇧').click()
    await button(page, '@').click()
    await button(page, ctrl).click()
    await button(page, 'z').click()
    const calls = await page.evaluate(() => window.calls.filter((c) => c.cmd === 'osk_text' || c.cmd === 'osk_key'))
    expect(calls.filter((c) => c.cmd === 'osk_text').map((c) => c.args)).toEqual(
      ['z', 'y', 'ä', 'ö', 'ü', 'ß', 'Ä', '@', 'z', 'y', '@'].map((text) => ({ text })))
    expect(calls.filter((c) => c.cmd === 'osk_key').map((c) => c.args)).toEqual(
      ['KeyY', 'KeyZ'].map((code) => ({ code, ctrl: true, shift: false })))
    expect(await page.locator('.osk').evaluate((el) => el.scrollWidth <= el.clientWidth && el.scrollHeight <= el.clientHeight)).toBe(true)
    await page.reload()
    await expect(button(page, 'US · QWERTY')).toBeVisible()
  })
}
