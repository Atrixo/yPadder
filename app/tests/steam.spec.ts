import { expect, test } from './german'
import { mockTauri } from './tauri'

test('Spielsuche, Profilwechsel und Zuordnungsfilter bleiben synchron', async ({ page }) => {
  await page.setViewportSize({ width: 960, height: 620 })
  await page.goto('/')
  const entry = page.getByRole('button', { name: 'Steam-Spiele', exact: true })
  await entry.click()
  const dialog = page.getByRole('dialog', { name: 'Steam-Spiele' })
  const search = dialog.getByRole('searchbox')
  await expect(search).toBeFocused()
  await expect(dialog.getByRole('article')).toHaveCount(2)
  await search.fill('101')
  await expect(dialog.getByRole('article')).toHaveCount(1)
  await search.fill('RALLY')
  const profile = dialog.getByLabel('Profil für Moonlight Rally')
  await profile.selectOption('demo')
  await expect(profile).toHaveValue('demo')
  await search.clear()
  await dialog.getByLabel('Nur mit Profil').check()
  await expect(dialog.getByRole('article')).toHaveCount(1)
  await dialog.getByText('Aktualisieren').click()
  await expect(profile).toHaveValue('demo')
  await profile.selectOption('')
  await expect(dialog.getByText('Kein Spiel entspricht dem Filter.')).toBeVisible()
  await page.keyboard.press('Escape')
  await expect(entry).toBeFocused()
})

test('Vorlage übernimmt den Spielnamen und verknüpft das neue Profil', async ({ page }) => {
  await page.goto('/')
  await page.getByRole('button', { name: 'Steam-Spiele', exact: true }).click()
  const card = page.getByRole('article', { name: 'Neon Summit' })
  await card.getByText('Profil aus Vorlage').click()
  const template = page.getByRole('dialog', { name: 'Profilvorlagen' })
  await expect(template.getByRole('textbox')).toHaveValue('Neon Summit')
  await template.getByText('Als eigenes Profil anlegen').click()
  await expect(template).toHaveCount(0)
  await expect(card.locator('option:checked')).toHaveText('Neon Summit')
})

test('Local artwork, IPC failures and launch request stay scoped to the selected app ID', async ({ page }) => {
  await mockTauri(page)
  await page.addInitScript(() => {
    localStorage.setItem('ypadder.lang', 'en')
    const tauri = (window as any).__TAURI_INTERNALS__
    const invoke = tauri.invoke
    tauri.invoke = async (cmd: string, args: any) => {
      switch (cmd) {
        case 'list_profiles': return [{ id: 'desktop', name: 'Desktop' }]
        case 'steam_games': return {
          games: [{ appId: 321, name: 'Track', profile: null, cover: true, icon: true }],
          warnings: [], automatic: false, multiplayer: false,
        }
        case 'steam_image': {
          const image = document.createElement('canvas')
          image.width = image.height = 1
          return (await fetch(image.toDataURL())).arrayBuffer()
        }
        case 'assign_steam': throw new Error('Save failed')
        case 'start_steam': window.calls.push({ cmd, args }); return
        default: return invoke(cmd, args)
      }
    }
  })
  await page.goto('/')
  await page.getByRole('button', { name: 'Steam games', exact: true }).click()
  const card = page.getByRole('article', { name: 'Track' })
  await expect(card.locator('img')).toHaveCount(2)
  await expect(card.locator('.cover')).toHaveJSProperty('naturalWidth', 1)
  await expect(card.locator('.game-icon')).toHaveJSProperty('naturalWidth', 1)
  const profile = card.getByLabel('Profile for Track')
  await profile.selectOption('desktop')
  await expect(page.getByText('Save failed')).toBeVisible()
  await expect(profile).toHaveValue('')
  await expect(page.getByText(/Enable Auto profiles/)).toBeVisible()
  await card.getByText('Launch via Steam').click()
  expect(await page.evaluate(() => window.calls.filter((c) => c.cmd === 'start_steam')))
    .toEqual([{ cmd: 'start_steam', args: { appId: 321 } }])
})
