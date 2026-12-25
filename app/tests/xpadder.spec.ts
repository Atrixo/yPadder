import { expect, test } from './german'
import { mockTauri } from './tauri'

test('Xpadder-Vorschau vor dem Import, Set-Auswahl und Export des Originals', async ({ page }) => {
  await mockTauri(page)
  await page.goto('/')
  const file = page.locator('input[accept=".xpadderprofile"]')
  const fixture = '../crates/yp-formats/tests/data/untitled.xpadderprofile'
  const dialog = page.getByRole('dialog')
  await file.setInputFiles(fixture)
  await expect(dialog).toContainText('Set 1 · Button12')
  await dialog.locator('summary').first().click()
  await expect(dialog.getByText('Button1 → Q')).toBeVisible()
  await dialog.getByText('Abbrechen').click()
  expect(await page.evaluate(() => window.calls.some(({ cmd }) => cmd === 'import_xpadder_profile'))).toBe(false)
  await file.setInputFiles(fixture)
  await dialog.getByLabel('Set für die Basis').selectOption('2')
  await dialog.getByLabel('Profilname').fill('Arena')
  await dialog.getByText('Als neues Profil importieren').click()
  await expect(page.locator('.pname')).toHaveText('Arena')
  expect(await page.evaluate(() => window.calls.find(({ cmd }) => cmd === 'import_xpadder_profile')?.args))
    .toMatchObject({ name: 'Arena', set: 2 })
  for (const original of [true, false]) {
    await page.getByRole('button', { name: 'Profilaktionen' }).click()
    await page.getByText('Xpadder-Profil exportieren', { exact: true }).click()
    await expect(dialog).toContainText('Kompatibilitätsbericht')
    await dialog.getByText(original ? 'Original speichern' : 'Aktuelle Belegung speichern').click()
    await expect(dialog).toHaveCount(0)
    expect(await page.evaluate(() => window.calls.filter(({ cmd }) => cmd === 'export_xpadder_profile').at(-1)?.args))
      .toEqual({ expected: { id: 'desktop', revision: 3 }, original })
  }
})

test('Xpadder-Dateien legen in der Browser-Demo keine leeren Profile an', async ({ page }) => {
  await page.goto('/')
  await page.locator('input[accept=".xpadderprofile"]').setInputFiles('../crates/yp-formats/tests/data/untitled.xpadderprofile')
  await expect(page.getByRole('dialog')).toContainText('Desktop-App')
  await page.keyboard.press('Escape')
  await expect(page.getByRole('dialog')).toHaveCount(0)
})
