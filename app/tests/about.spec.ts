import { expect, test } from '@playwright/test'
import metadata from '../package.json' with { type: 'json' }
import { mockTauri } from './tauri'

const appVersion = metadata.version
const news = "What's new in " + appVersion

test('About provides offline licenses and opens only named project pages', async ({ page }) => {
  await mockTauri(page)
  await page.goto('/')
  await page.getByRole('button', { name: 'Settings', exact: true }).click()
  await page.getByRole('tab', { name: 'About' }).click()
  await expect(page.getByRole('heading', { name: 'yPadder v' + appVersion })).toBeVisible()
  await expect(page.getByRole('heading', { name: news })).toBeVisible()
  for (const [label, text] of [
    ['MIT', 'Permission is hereby granted'],
    ['Apache 2.0', 'Version 2.0, January 2004'],
    ['Third-party notices', 'Third-party software notices'],
  ]) {
    await page.getByRole('button', { name: label, exact: true }).click()
    await expect(page.locator('.about pre')).toContainText(text)
  }
  for (const name of ['Documentation', 'Report a bug', 'GitHub repository']) {
    await page.getByRole('button', { name }).click()
  }
  expect(await page.evaluate(() => window.calls.filter(c => c.cmd === 'open_project_page').map(c => c.args)))
    .toEqual([{ page: 'guide' }, { page: 'report' }, { page: 'repository' }])
})

test('A fresh install is quiet and a version upgrade offers the highlights once', async ({ page }) => {
  await mockTauri(page)
  await page.goto('/')
  const notice = page.getByRole('button', { name: news })
  await expect.poll(() => page.evaluate(() => localStorage.getItem('ypadder.lastVersion'))).toBe(appVersion)
  await expect(notice).toBeHidden()
  await page.evaluate(() => localStorage.setItem('ypadder.lastVersion', '2.0.0'))
  await page.reload()
  await notice.click()
  await expect(page.getByRole('tab', { name: 'About' })).toHaveAttribute('aria-selected', 'true')
  await expect(page.getByRole('heading', { name: news })).toBeVisible()
  await page.reload()
  await expect(page.getByRole('button', { name: 'Settings', exact: true })).toBeVisible()
  await expect(notice).toBeHidden()
})

test('An existing profile predating the version marker gets localized highlights', async ({ page }) => {
  await mockTauri(page, true, 'desktop')
  await page.addInitScript(() => localStorage.setItem('ypadder.lang', 'de'))
  await page.setViewportSize({ width: 960, height: 620 })
  await page.goto('/')
  await page.getByRole('button', { name: 'Neu in ' + appVersion }).click()
  await expect(page.getByRole('tab', { name: 'Über yPadder' })).toHaveAttribute('aria-selected', 'true')
  await page.getByRole('button', { name: 'Dokumentation' }).click()
  expect(await page.evaluate(() => window.calls.find(c => c.cmd === 'open_project_page')?.args)).toEqual({ page: 'germanGuide' })
  await expect(page.getByRole('heading', { name: 'Lizenzen' })).toBeVisible()
  expect(await page.locator('.stage .settings').evaluate(el => el.scrollWidth <= el.clientWidth)).toBe(true)
})

test('A rollback preserves the highest version seen', async ({ page }) => {
  await mockTauri(page)
  await page.addInitScript(() => localStorage.setItem('ypadder.lastVersion', '10.0.0'))
  await page.goto('/')
  await page.getByRole('button', { name: 'Settings', exact: true }).click()
  await page.getByRole('button', { name: 'Settings', exact: true }).click()
  await expect(page.getByRole('button', { name: news })).toBeHidden()
  expect(await page.evaluate(() => localStorage.getItem('ypadder.lastVersion'))).toBe('10.0.0')
})

test('Release notes stay plain text and disappear when the offer changes', async ({ page }) => {
  await mockTauri(page)
  await page.goto('/')
  await page.getByRole('button', { name: 'Settings', exact: true }).click()
  const notes = 'New controls\n<img src=x onerror=alert(1)> <a href="https://example.org">Link</a>'
  await page.evaluate(notes => { window.updatePackage = { version: '3.0.0', portable: true, size: 4194304, notes } }, notes)
  const check = page.getByRole('button', { name: 'Check now' })
  await check.click()
  await expect(page.getByRole('heading', { name: 'Release notes' })).toBeVisible()
  const body = page.getByRole('article').locator('p')
  await expect(body).toHaveText(notes)
  await expect(body.locator('*')).toHaveCount(0)
  await page.evaluate(() => { delete window.updatePackage })
  await check.click()
  await expect(page.getByText('You are up to date.')).toBeVisible()
  await expect(body).toHaveCount(0)
})
