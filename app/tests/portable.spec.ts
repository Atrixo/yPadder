import { expect, test } from './german'
import { mockTauri } from './tauri'

test('Der portable Modus erklärt den Speicherort und bietet keine Autostart-Änderungen an', async ({ page }) => {
  await mockTauri(page, true)
  await page.goto('/')
  await page.getByRole('button', { name: 'Einstellungen', exact: true }).click()
  await expect(page.getByText('Portabler Modus', { exact: true })).toBeVisible()
  await expect(page.getByText(/im Ordner Data neben der Anwendung/)).toBeVisible()
  await expect(page.getByRole('checkbox', { name: /Mit Windows starten|Mit Administratorrechten starten/ })).toHaveCount(0)
  await expect(page.getByRole('checkbox', { name: /Schließen minimiert/ })).toBeVisible()
})
