import { expect, test, type Page } from './german'
import { mockTauri } from './tauri'

const button = (page: Page, name: string) => page.getByRole('button', { name, exact: true })
const control = (page: Page, id: string) => page.locator(`[data-callout="${id}"]`)

async function openDemo(page: Page) {
  await page.goto('/')
  await button(page, 'Demo-Profil').click()
  await expect(page.locator('.pname')).toHaveText('Demo-Profil')
}

test('die Desktop-Vorlage aus den Einstellungen aktiviert das richtige Profil und speichert getrennt', async ({ page }) => {
  await openDemo(page)
  await button(page, 'Einstellungen').click()
  await page.getByRole('tab', { name: 'Auto-Profile' }).click()
  await button(page, 'Desktop-Vorlage anlegen und hier verwenden').click()
  await expect(button(page, 'Desktop')).toBeVisible()
  await button(page, '← Zurück zum Editor').click()
  await expect(page.locator('.pname')).toHaveText('Desktop')
  await expect(button(page, 'Linke Maustaste entfernen')).toBeVisible()
  await button(page, '+ Taste').click()
  await page.keyboard.press('k')
  await expect(button(page, 'K entfernen')).toBeVisible()

  await page.locator('.prof').getByText('Demo-Profil', { exact: true }).click()
  await expect(button(page, 'Leertaste entfernen')).toBeVisible()
  await expect(button(page, 'K entfernen')).toHaveCount(0)
  await page.locator('.prof').getByText('Desktop', { exact: true }).click()
  await expect(button(page, 'K entfernen')).toBeVisible()
  await expect(button(page, 'Leertaste entfernen')).toHaveCount(0)
})

test('Touchpad-Klick und A werden in beide Richtungen explizit zugeordnet', async ({ page }) => {
  await openDemo(page)
  await control(page, 'touchpad').click()
  await button(page, '+ Taste').click()
  await page.keyboard.press('q')
  await button(page, 'Kopieren').click()
  await control(page, 'button.south').click()
  await button(page, 'Einfügen').click()
  await expect(button(page, 'Q entfernen')).toBeVisible()
  await expect(button(page, 'Leertaste entfernen')).toHaveCount(0)
  await button(page, '+ Taste').click()
  await page.keyboard.press('z')
  await button(page, 'Kopieren').click()
  await control(page, 'touchpad').click()
  await button(page, 'Einfügen').click()
  await expect(button(page, 'Z entfernen')).toBeVisible()
})

test('unterschiedliche Makros am selben Index werden beim Profilwechsel nicht verwechselt', async ({ page }) => {
  await openDemo(page)
  await page.getByRole('button', { name: /Maus, Makro/ }).first().click()
  await page.getByRole('menuitem', { name: /Doppelschlag/ }).click()
  await page.keyboard.press('Control+d')
  await expect(page.locator('.pname')).toHaveText('Demo-Profil (Kopie)')
  await page.getByTitle('Makro bearbeiten').click()
  await page.getByLabel('Name des Makros').fill('Andere Aktion')
  await button(page, 'Speichern').click()
  await expect(page.getByTitle('Makro bearbeiten')).toContainText('Andere Aktion')
  await button(page, 'Kopieren').click()
  await expect(button(page, 'Einfügen')).toBeEnabled()
  await button(page, 'Demo-Profil').click()
  await expect(button(page, 'Einfügen')).toBeDisabled()
  await page.keyboard.press('Control+v')
  await expect(page.getByTitle('Makro bearbeiten')).toContainText('Doppelschlag')
  await expect(page.locator('.history').getByLabel('Rückgängig')).toBeDisabled()
})

test('Hin- und Rückweg eines Ebenenwechsels haben genau einen Undo-Schritt', async ({ page }) => {
  await openDemo(page)
  await button(page, '+ Ebene').click()
  await page.getByLabel('Art des Ebenenwechsels').selectOption('switch')
  await button(page, 'Festlegen').click()
  const shoulder = control(page, 'button.left_shoulder')
  await expect(shoulder).toHaveAccessibleName(/Zurück zu Basis/)
  await button(page, 'Basis').click()
  await expect(shoulder).toHaveAccessibleName(/Zu Ebene 2 wechseln/)
  await shoulder.click()
  await button(page, 'Kopieren').click()
  await expect(button(page, 'Einfügen')).toBeEnabled()
  await page.keyboard.press('Control+z')
  await expect(shoulder).toHaveAccessibleName(/nicht belegt/)
  await page.getByRole('button', { name: /Ebene 2/ }).click()
  await expect(shoulder).toHaveAccessibleName(/nicht belegt/)
  await page.keyboard.press('Control+z')
  await expect(button(page, 'Einfügen')).toBeDisabled()
  await expect(page.getByRole('button', { name: /Ebene 2/ })).toHaveCount(0)
})

async function openNativeEditor(page: Page) {
  await mockTauri(page)
  await page.goto('/')
  await page.getByRole('button', { name: /^Desktop/ }).click()
  await expect(page.locator('.pname')).toHaveText('Desktop')
}

test('späte IPC-Antworten und veraltete Wechsel überschreiben kein neueres Profil', async ({ page }) => {
  await openNativeEditor(page)
  await page.locator('.pname').click()
  await page.getByLabel('Profilname').fill('Alter Name')
  await page.keyboard.press('Enter')
  expect(await page.evaluate(() => window.calls.find((call) => call.cmd === 'rename_profile')?.args))
    .toEqual({ expected: { id: 'desktop', revision: 1 }, name: 'Alter Name' })
  await page.evaluate(() => {
    window.events.profile({ revision: 3, id: 'game', name: 'Spielprofil' })
    window.events.finishEdit()
    window.events.profile({ revision: 2 })
    window.events.autoSwitch(2)
  })
  await expect(page.getByText('Das Profil hat sich geändert. Bitte versuche es erneut.')).toBeVisible()
  await expect(page.locator('.pname')).toHaveText('Spielprofil')
  await expect(page.getByText(/Automatisch zu/)).toHaveCount(0)
})

test('ein fehlgeschlagener Rückweg erzeugt keine halbe Belegung oder Erfolgsmeldung', async ({ page }) => {
  await openNativeEditor(page)
  await page.getByRole('button', { name: /Spiel ohne Taste/ }).click()
  await page.getByLabel('Art des Ebenenwechsels').selectOption('switch')
  await button(page, 'Festlegen').click()
  await expect(page.getByText('Rückweg ungültig')).toBeVisible()
  expect(await page.evaluate(() => window.calls.filter((call) => call.cmd === 'set_binding').map((call) => call.args)))
    .toMatchObject([{
      expected: { id: 'desktop', revision: 1 },
      binding: { layer: 0, control: 'button.left_shoulder', outputs: ['layer:1:switch'] },
      back: { layer: 1, control: 'button.left_shoulder', outputs: ['layer:0:switch'] },
    }])
  await expect(page.getByText(/zurück mit derselben Taste/)).toHaveCount(0)
  await expect(button(page, 'Rückgängig')).toBeDisabled()
})

test('fehlgeschlagenes Öffnen beim Zurückwechseln meldet keinen Erfolg und fixiert kein anderes Profil', async ({ page }) => {
  await openNativeEditor(page)
  await page.evaluate(() => {
    window.events.profile({ revision: 2, id: 'game', name: 'Spielprofil' })
    window.events.autoSwitch(2)
  })
  await button(page, 'Zurück zu „Desktop“ und fixieren').click()
  await expect(page.getByText('Profil nicht gefunden')).toBeVisible()
  await expect(page.locator('.pname')).toHaveText('Spielprofil')
  await expect(page.getByText(/Zurückgewechselt|Auto-Wechsel pausiert/)).toHaveCount(0)
  expect(await page.evaluate(() => window.calls.filter((call) => ['open_profile', 'set_profile_lock'].includes(call.cmd))))
    .toEqual([{ cmd: 'open_profile', args: { id: 'desktop', lock: true } }])
})
