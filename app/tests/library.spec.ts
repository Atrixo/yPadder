import { expect, test, type Page } from './german'
import catalog from '../../library/games.json' with { type: 'json' }
import { mockTauri } from './tauri'

const library = (page: Page) => page.getByRole('dialog', { name: 'Profilbibliothek' })
const open = (page: Page) => page.getByRole('button', { name: 'Profilbibliothek' }).click()
const copied = (page: Page) => page.getByRole('button', { name: 'Als Kopie speichern' })
const toml = 'format = "ypadder-profile"\nversion = 1\nname = "Garten"\n[[macro]]\nname = "Springen"\nsteps = ["tap:key:Space"]\n'

async function desktop(page: Page) {
  await mockTauri(page)
  await page.addInitScript(({ catalog, toml }) => {
    localStorage.setItem('ypadder.githubCli', '1')
    const ipc = (window as any).__TAURI_INTERNALS__
    const invoke = ipc.invoke
    const next = { ...catalog, revision: catalog.revision + 1 }
    let downloaded = false
    ipc.invoke = async (cmd: string, args: any) => {
      if (!/^(profile_catalog|fetch_catalog|cache_catalog|save_catalog_profile|preview_shared_profile|preview_profile_share|save_shared_profile|export_shared_profile)$/.test(cmd)) return invoke(cmd, args)
      window.calls.push({ cmd, args })
      switch (cmd) {
        case 'profile_catalog': return downloaded ? next : catalog
        case 'fetch_catalog': return JSON.stringify(next)
        case 'cache_catalog': downloaded = true; return next
        case 'save_catalog_profile':
        case 'save_shared_profile': return 'garden'
        case 'preview_shared_profile':
        case 'preview_profile_share': {
          const p = await invoke('create_desktop_profile')
          if (args.text === 'broken') throw new Error('Ungültiges Profil')
          const name = args.keepNames === false ? 'Geteiltes Profil' : 'Garten'
          return {
            profile: { ...p, name, macros: [{ name: 'Springen', repeat: 'once', durationMs: 30, steps: [{ id: 'tap:key:Space', label: 'Space' }] }] },
            warnings: ['Tastenfolgen prüfen'], text: toml.replace('Garten', name),
          }
        }
        case 'export_shared_profile': return true
      }
    }
  }, { catalog, toml })
  await page.goto('/')
}

async function selectFile(page: Page, text: string) {
  await library(page).locator('input[type="file"]').evaluate((el: HTMLInputElement, contents) => {
    const data = new DataTransfer()
    data.items.add(new File([contents], 'garten.toml'))
    el.files = data.files
    el.dispatchEvent(new Event('change', { bubbles: true }))
  }, text)
}

test('Offline-Katalog speichert eine eigene Kopie, ohne das laufende Profil zu wechseln', async ({ page }) => {
  await page.setViewportSize({ width: 960, height: 620 })
  await page.goto('/')
  await page.getByRole('button', { name: 'Demo-Profil', exact: true }).click()
  await open(page)
  const dialog = library(page)
  await expect(dialog.getByRole('navigation').getByRole('button')).toHaveCount(catalog.profiles.length)
  await dialog.getByRole('searchbox').fill('portal')
  await expect(dialog.getByRole('row').filter({ hasText: 'Blaues Portal' })).toContainText('Linke Maustaste')
  await expect(dialog.getByRole('button', { name: 'Online aktualisieren' })).toHaveCount(0)
  await dialog.getByLabel('Profilname', { exact: true }).fill('Versuch')
  await copied(page).click()
  await expect(page.locator('.pname')).toHaveText('Demo-Profil')
  await page.locator('.prof').getByText('Versuch', { exact: true }).click()
  await expect(page.locator('.pname')).toHaveText('Versuch')
  await expect(page.getByRole('button', { name: 'Leertaste entfernen' })).toBeVisible()
})

test('Aktualisierung nur auf Anforderung, erneutes Öffnen verwendet die neue Revision', async ({ page }) => {
  await desktop(page)
  await open(page)
  const dialog = library(page)
  await expect(copied(page)).toBeEnabled()
  expect(await page.evaluate(() => window.calls.filter((c) => c.cmd === 'fetch_catalog'))).toEqual([])
  await dialog.getByText('Online aktualisieren').click()
  await expect(dialog).toContainText('Katalog aktualisiert')
  await dialog.getByText('Abbrechen').click()
  await open(page)
  await expect(dialog).toContainText('Katalog · ' + (catalog.revision + 1))
  await dialog.getByRole('button', { name: 'Factorio' }).click()
  await copied(page).click()
  await expect(dialog).toHaveCount(0)
  expect(await page.evaluate(() => window.calls.filter((c) => ['fetch_catalog', 'save_catalog_profile', 'set_enabled', 'open_profile'].includes(c.cmd))))
    .toEqual([{ cmd: 'fetch_catalog', args: { auth: true } }, { cmd: 'save_catalog_profile', args: { id: 'factorio', name: 'Factorio', revision: catalog.revision + 1 } }])
})

test('TOML-Import prüft Größe und Belegung vor der Bestätigung und wechselt kein Profil', async ({ page }) => {
  await desktop(page)
  await open(page)
  await selectFile(page, 'x'.repeat(1024 * 1024 + 1))
  const dialog = page.getByRole('dialog', { name: 'Profil importieren' })
  await expect(dialog).toContainText('1 MiB')
  expect(await page.evaluate(() => window.calls.some((c) => c.cmd === 'preview_shared_profile'))).toBe(false)
  await dialog.getByText('Abbrechen').click()
  await selectFile(page, 'broken')
  await expect(dialog).toContainText('Ungültiges Profil')
  await dialog.getByText('Abbrechen').click()
  await selectFile(page, toml)
  await expect(dialog).toContainText('Leertaste tippen')
  await dialog.getByText('TOML anzeigen').click()
  await expect(dialog.locator('pre')).toContainText('tap:key:Space')
  await expect(copied(page)).toBeDisabled()
  await dialog.getByRole('checkbox').check()
  await dialog.getByLabel('Profilname').fill('Saat')
  await copied(page).click()
  await expect(page.locator('.welcome')).toBeVisible()
  expect(await page.evaluate(() => window.calls.filter((c) => ['save_shared_profile', 'open_profile', 'set_enabled'].includes(c.cmd))))
    .toEqual([{ cmd: 'save_shared_profile', args: { text: toml, name: 'Saat', reviewed: true } }])
})

test('Export verwendet neutrale Namen, prüft erneut nach Änderungen und sendet nur die Profilreferenz', async ({ page }) => {
  await desktop(page)
  await page.locator('.card').filter({ hasText: 'Desktop' }).first().click()
  await page.getByRole('button', { name: 'Profilaktionen' }).click()
  await page.getByText('Profil teilen …', { exact: true }).click()
  const dialog = page.getByRole('dialog', { name: 'Profil teilen …' })
  await dialog.getByText('TOML anzeigen').click()
  await expect(dialog.locator('pre')).toContainText('Geteiltes Profil')
  await dialog.getByLabel('Ich habe die Hinweise', { exact: false }).check()
  await dialog.getByLabel('Eigene Namen', { exact: false }).check()
  await expect(dialog.locator('pre')).toContainText('Garten')
  await expect(dialog.getByText('TOML speichern …')).toBeDisabled()
  await dialog.getByLabel('Ich habe die Hinweise', { exact: false }).check()
  await dialog.getByText('TOML speichern …').click()
  await expect(dialog).toHaveCount(0)
  expect(await page.evaluate(() => window.calls.filter((c) => c.cmd === 'export_shared_profile')))
    .toEqual([{ cmd: 'export_shared_profile', args: { expected: { id: 'desktop', revision: 1 }, keepNames: true, reviewed: true } }])
})

test('English offline catalog shows game actions and copy controls at desktop minimum size', async ({ page }) => {
  await page.setViewportSize({ width: 960, height: 620 })
  await page.addInitScript(() => localStorage.setItem('ypadder.lang', 'en'))
  await page.goto('/')
  const opener = page.getByRole('button', { name: 'Profile library' })
  await opener.click()
  const dialog = page.getByRole('dialog', { name: 'Profile library' })
  await dialog.getByRole('searchbox').fill('valheim')
  await expect(dialog.getByRole('row').filter({ hasText: 'Secondary attack' })).toContainText('Middle mouse button')
  await expect(dialog.getByRole('button', { name: 'Save a copy' })).toBeInViewport({ ratio: 1 })
  expect(await dialog.evaluate((el) => el.scrollWidth <= el.clientWidth && el.scrollHeight <= el.clientHeight)).toBe(true)
  await page.keyboard.press('Escape')
  await expect(opener).toBeFocused()
})

test('Steam-App-ID schlägt unabhängig vom Titel das passende Profil vor', async ({ page }) => {
  await desktop(page)
  await page.addInitScript(() => {
    const ipc = (window as any).__TAURI_INTERNALS__
    const invoke = ipc.invoke
    ipc.invoke = async (cmd: string, args: any) => {
      if (cmd === 'steam_games') return {
        games: [{ appId: 620, name: 'Testspiel', profile: null, cover: false, icon: false }],
        warnings: [], automatic: true, multiplayer: false,
      }
      if (cmd === 'assign_steam') { window.calls.push({ cmd, args }); return }
      return invoke(cmd, args)
    }
  })
  await page.goto('/')
  await page.getByRole('button', { name: 'Steam-Spiele', exact: true }).click()
  await page.getByRole('button', { name: 'Passendes Spielprofil' }).click()
  const dialog = library(page)
  await expect(dialog.getByRole('heading', { name: 'Portal 2' })).toBeVisible()
  await dialog.getByLabel('Auf Steam installiert').check()
  await expect(dialog.getByRole('navigation').getByRole('button')).toHaveCount(1)
  await dialog.getByText(/Spieltest offen/).click()
  await expect(dialog.getByText(/Steam 620/)).toBeVisible()
  await copied(page).click()
  await expect.poll(() => page.evaluate(() => window.calls.find((c) => c.cmd === 'assign_steam')?.args)).toEqual({appId:620,profile:'garden'})
})

test('Katalog filtert nach Steuerung und nennt den tatsächlichen Prüfstand', async ({ page }) => {
  await page.goto('/')
  await open(page)
  const dialog = library(page)
  await dialog.getByLabel('Steuerungsschema').selectOption('classic')
  await expect(dialog.getByRole('navigation').getByRole('button')).toHaveCount(2)
  await dialog.getByRole('searchbox').fill('2310')
  await expect(dialog.getByRole('heading', { name: 'Quake' })).toBeVisible()
  await expect(dialog.getByText(/Spieltest offen/)).toBeVisible()
})

test('Vorschlag öffnet eine lokale neutrale Vorschau ohne Upload', async ({ page }) => {
  await page.setViewportSize({ width: 960, height: 620 })
  await desktop(page)
  await page.locator('.card').filter({ hasText: 'Desktop' }).first().click()
  await open(page)
  await library(page).getByRole('button', { name: 'Profil vorschlagen' }).click()
  const dialog = page.getByRole('dialog', { name: 'Profil teilen …' })
  await dialog.getByText('TOML anzeigen').click()
  await expect(dialog.locator('pre')).toContainText('Geteiltes Profil')
  await expect(dialog.getByText('TOML speichern …')).toBeInViewport()
  expect(await page.evaluate(() => window.calls.filter((c) => ['fetch_catalog', 'export_shared_profile'].includes(c.cmd)))).toEqual([])
})

test('Das gewählte Spiel landet direkt im Profilvergleich', async ({ page }) => {
  await page.goto('/')
  await page.getByRole('button', { name: 'Demo-Profil', exact: true }).click()
  await open(page)
  await library(page).getByRole('searchbox').fill('valheim')
  await library(page).getByRole('button', { name: 'Mit aktivem Profil vergleichen' }).click()
  await expect(page.getByRole('dialog').getByRole('combobox').locator('option:checked')).toContainText('Valheim')
})
