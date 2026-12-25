import { expect, test, type Page } from './german'
import { mockTauri } from './tauri'

const entry = (page: Page) => page.getByRole('button', { name: 'Couch-Modus', exact: true })
const couch = (page: Page) => page.getByRole('dialog', { name: 'Couch-Modus' })

test('Englische Fernsehansicht zeigt die Spiele vollständig und öffnet die Vorlagen im Editor', async ({ page }) => {
  await page.setViewportSize({ width: 1920, height: 1080 })
  await page.addInitScript(() => localStorage.setItem('ypadder.lang', 'en'))
  await page.goto('/')
  await page.getByRole('button', { name: 'Couch mode', exact: true }).click()
  const tv = page.getByRole('dialog', { name: 'Couch mode' })
  await expect(tv.getByRole('button', { name: /^Games / })).toBeFocused()
  await expect(tv.locator('[data-game]').first()).toBeInViewport({ ratio: 1 })
  await expect(tv.getByRole('button', { name: /^Favorites / })).toBeVisible()
  await page.keyboard.press('PageDown')
  await tv.getByRole('button', { name: /Templates/ }).click()
  await expect(tv).toHaveCount(0)
  await expect(page.getByRole('dialog', { name: 'Profile templates' })).toBeVisible()
})

test('Couch-Modus am Handheld aktiviert Profile und Mapping und verwaltet Favoriten per Tastatur', async ({ page }) => {
  await page.setViewportSize({ width: 960, height: 620 })
  await page.goto('/')
  const dialog = couch(page)
  await entry(page).click()
  const games = dialog.getByRole('button', { name: /^Spiele / })
  await expect(games).toBeFocused()
  await page.keyboard.press('PageDown')
  await expect(dialog.getByRole('button', { name: /^Profile / })).toBeFocused()
  await page.keyboard.press('ArrowDown')
  const demo = dialog.locator('[data-profile]').first()
  await expect(demo).toBeFocused()
  await page.keyboard.press('f')
  await expect(dialog.getByRole('status')).toHaveText('Zu Favoriten hinzugefügt')
  await page.keyboard.press('PageDown')
  await expect(dialog.locator('[data-profile]')).toHaveCount(1)
  await page.keyboard.press('ArrowDown')
  await page.keyboard.press('Enter')
  await expect(dialog.getByRole('button', { name: 'Profil aktivieren' })).toBeFocused()
  await page.keyboard.press('Enter')
  await expect(dialog.getByRole('status')).toContainText('ist jetzt aktiv')
  const mapping = dialog.getByRole('switch', { name: 'Mapping' })
  await page.keyboard.press('ArrowUp')
  await page.keyboard.press('ArrowUp')
  await expect(mapping).toBeFocused()
  await page.keyboard.press('Enter')
  await expect(mapping).toBeChecked()
  await expect(dialog.locator('footer')).toBeInViewport({ ratio: 1 })
  await page.keyboard.press('Escape')
  await expect(dialog).toHaveCount(0)
  await expect(entry(page)).toBeFocused()
  await expect(page.getByRole('switch', { name: 'Mapping' })).toBeChecked()
  await expect(page.getByRole('button', { name: 'Demo-Profil als Favorit' })).toHaveAttribute('aria-pressed', 'true')
})

test('Spielzuordnung über den Controller bleibt bei eingeschaltetem Mapping bedienbar', async ({ page }) => {
  await page.clock.install({ time: 0 })
  await page.clock.pauseAt(1000)
  await mockTauri(page)
  await page.addInitScript(() => {
    const tauri = (window as any).__TAURI_INTERNALS__
    const invoke = tauri.invoke
    tauri.invoke = async (cmd: string, args: any) => {
      switch (cmd) {
        case 'set_couch':
        case 'assign_steam':
        case 'start_steam':
          window.calls.push({ cmd, args })
          return
        case 'set_enabled': return { enabled: args.enabled }
        case 'list_profiles': return [{ id: 'desktop', name: 'Desktop' }]
        case 'steam_games': return {
          games: [{ appId: 23, name: 'Testspiel', profile: null, cover: true, icon: false }],
          warnings: [], automatic: true, multiplayer: false,
        }
        case 'steam_image': {
          const image = document.createElement('canvas')
          image.width = image.height = 1
          return (await fetch(image.toDataURL())).arrayBuffer()
        }
        default: return invoke(cmd, args)
      }
    }
  })
  const press = async (button: string) => {
    await page.evaluate((b) => window.sendLive({ buttons: [b] }), button)
    await page.clock.runFor(90)
    await page.evaluate(() => window.sendLive({ buttons: [] }))
    await page.clock.runFor(90)
  }
  await page.goto('/')
  await page.evaluate(() => {
    window.events.profile({})
    window.sendLive({})
  })
  await page.clock.runFor(100)
  await entry(page).click()
  const dialog = couch(page)
  await expect(dialog.locator('img')).toHaveCount(1)
  await dialog.getByRole('switch').click()
  await expect(dialog.getByRole('switch')).toBeChecked()
  await dialog.getByRole('button', { name: /^Spiele / }).focus()
  await press('DPadDown')
  await expect(dialog.locator('[data-game]')).toBeFocused()
  await press('South')
  await expect(dialog.getByRole('button', { name: 'Über Steam starten' })).toBeFocused()
  await press('DPadDown')
  await press('South')
  await expect(dialog.locator('[data-choice]')).toBeFocused()
  await press('South')
  await expect(dialog.getByRole('status')).toContainText('Profil zugeordnet')
  await press('DPadUp')
  await press('South')
  await expect(dialog.getByRole('status')).toContainText('Start an Steam übergeben')
  await press('East')
  await expect(dialog.locator('[data-game]')).toBeFocused()
  await press('RightShoulder')
  await expect(dialog.getByRole('button', { name: /^Profile / })).toBeFocused()
  await press('East')
  await expect(dialog).toHaveCount(0)
  const calls = await page.evaluate(() => window.calls.filter((c) => ['set_couch', 'assign_steam', 'start_steam'].includes(c.cmd)))
  expect(calls).toEqual([
    { cmd: 'set_couch', args: { active: true } },
    { cmd: 'assign_steam', args: { appId: 23, profile: 'desktop' } },
    { cmd: 'start_steam', args: { appId: 23 } },
    { cmd: 'set_couch', args: { active: false } },
  ])
})
