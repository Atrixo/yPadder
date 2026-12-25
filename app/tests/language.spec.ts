import { expect, test } from '@playwright/test'
import { mockTauri } from './tauri'

test.use({ locale: 'de-DE' })

test('A fresh German Windows installation opens in English and tells the native app', async ({ page }) => {
  await mockTauri(page)
  await page.goto('/')
  await expect(page.locator('html')).toHaveAttribute('lang', 'en')
  await expect.poll(() => page.evaluate(() => window.calls.find(c => c.cmd === 'set_language')?.args)).toEqual({ english: true })
  await page.getByRole('button', { name: 'Settings', exact: true }).click()
  const language = page.getByRole('radiogroup', { name: 'Language' })
  await expect(language.getByRole('radio', { name: 'English' })).toHaveAttribute('aria-checked', 'true')
  await language.getByRole('radio', { name: 'Like Windows' }).click()
  await expect(page.locator('html')).toHaveAttribute('lang', 'de')
  await expect.poll(() => page.evaluate(() => window.calls.find(c => c.cmd === 'set_language')?.args)).toEqual({ english: false })
  expect(await page.evaluate(() => localStorage.getItem('ypadder.lang'))).toBe('system')
  await page.reload()
  await page.getByRole('button', { name: 'Einstellungen', exact: true }).click()
  const sprache = page.getByRole('radiogroup', { name: 'Sprache' })
  await expect(sprache.getByRole('radio', { name: 'Wie Windows' })).toHaveAttribute('aria-checked', 'true')
  await sprache.getByRole('radio', { name: 'English' }).click()
  await expect(page.locator('html')).toHaveAttribute('lang', 'en')
  expect(await page.evaluate(() => localStorage.getItem('ypadder.lang'))).toBe('en')
})

test('The default demo and keyboard use English even on a German system', async ({ page }) => {
  await page.goto('/')
  await page.getByRole('button', { name: 'Demo profile', exact: true }).click()
  await expect(page.locator('.pname')).toHaveText('Demo profile')
  await page.goto('/?keyboard#osk')
  await expect(page.getByText('US · QWERTY', { exact: true })).toBeVisible()
})

test('An existing German preference wins over an English system', async ({ browser }) => {
  const page = await browser.newPage({ locale: 'en-US' })
  await page.addInitScript(() => localStorage.setItem('ypadder.lang', 'de'))
  await page.goto('/')
  await expect(page.locator('html')).toHaveAttribute('lang', 'de')
  await expect(page.getByRole('button', { name: 'Einstellungen', exact: true })).toBeVisible()
  await page.close()
})

test('An invalid preference falls back to English', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('ypadder.lang', 'unsupported'))
  await page.goto('/')
  await expect(page.getByRole('button', { name: 'Settings', exact: true })).toBeVisible()
})

test('A saved keyboard layout survives a change of interface language', async ({ page }) => {
  await page.addInitScript(() => localStorage.setItem('ypadder.osk.layout', 'de'))
  await page.goto('/?keyboard#osk')
  await expect(page.locator('html')).toHaveAttribute('lang', 'en')
  await expect(page.getByText('DE · QWERTZ', { exact: true })).toBeVisible()
})
