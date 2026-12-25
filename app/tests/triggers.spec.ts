import { expect, test, type Locator, type Page } from './german'

const card = (page: Page, name: string) => page.locator('.insp .row').filter({ has: page.getByText(name, { exact: true }) })
const control = (page: Page, id: string) => page.locator(`[data-callout="${id}"]`)

async function add(page: Page, name: string) {
  await page.getByRole('button', { name: 'Auslöser oder Kombination hinzufügen' }).click()
  await page.getByRole('menuitem', { name: new RegExp(`^${name}`) }).click()
}

async function bind(page: Page, row: Locator, letter: string) {
  await row.getByRole('button', { name: '+ Taste', exact: true }).click()
  await page.keyboard.press(letter)
  await expect(row.getByRole('button', { name: `${letter.toUpperCase()} entfernen` })).toBeVisible()
}

async function enter(field: Locator, text: string) {
  await field.fill(text)
  await field.blur()
  await expect(field).toHaveValue(text)
}

async function reopen(page: Page) {
  await page.locator('.prof').getByText('Demo-Profil', { exact: true }).click()
}

test.beforeEach(async ({ page }) => {
  await page.goto('/')
  await reopen(page)
  await expect(page.locator('.pname')).toHaveText('Demo-Profil')
})

test('zwei analoge Bereiche bleiben getrennt und können nicht auf eine digitale Taste kopiert werden', async ({ page }) => {
  await control(page, 'trigger.left').click()
  const zones = card(page, 'Triggerbereich')
  await add(page, 'Triggerbereich')
  await enter(zones.first().getByLabel('Obergrenze'), '40')
  await bind(page, zones.first(), 'q')
  await add(page, 'Triggerbereich')
  await expect(zones.nth(1).getByLabel('Untergrenze')).toHaveValue('40')
  await enter(zones.nth(1).getByLabel('Obergrenze'), '100')
  await bind(page, zones.nth(1), 'w')
  await reopen(page)
  await expect(zones).toHaveCount(2)
  await expect(zones.first().getByLabel('Obergrenze')).toHaveValue('40')
  await expect(zones.nth(1).getByLabel('Obergrenze')).toHaveValue('100')
  await page.getByRole('button', { name: 'Kopieren', exact: true }).click()
  await control(page, 'button.south').click()
  await page.getByRole('button', { name: 'Einfügen', exact: true }).click()
  await expect(page.getByText('Ungültige Belegung')).toBeVisible()
  await expect(page.getByLabel('Leertaste entfernen')).toBeVisible()
})

test('eine Tastenfolge behält Reihenfolge, Zeitabstand, Reihum und Wiederholungsverzögerung', async ({ page }) => {
  await add(page, 'Tastenfolge')
  const seq = card(page, 'Tastenfolge')
  await seq.getByRole('button', { name: '+ Zwischenschritt' }).click()
  await seq.getByLabel('Taste 2 der Folge').selectOption('button.north')
  await enter(seq.getByLabel('Maximaler Tastenabstand in Millisekunden'), '260')
  await bind(page, seq, 'q')
  await bind(page, seq, 'w')
  await seq.getByLabel('Reihum').check()
  await seq.getByLabel('Turbo', { exact: true }).check()
  await enter(seq.getByLabel('Wiederholungsverzögerung in Millisekunden'), '500')
  await reopen(page)
  await expect(seq.getByLabel('Reihum')).toBeChecked()
  await expect(seq.getByLabel('Taste 2 der Folge')).toHaveValue('button.north')
  await expect(seq.getByLabel('Maximaler Tastenabstand in Millisekunden')).toHaveValue('260')
  await expect(seq.getByLabel('Wiederholungsverzögerung in Millisekunden')).toHaveValue('500')
})

test('Loslassen, Dreifachtipp und Dauer lassen sich zuweisen und wieder löschen', async ({ page }) => {
  await control(page, 'button.east').click()
  for (const [name, letter] of [['Loslassen', 'l'], ['Dreifachtipp', 't'], ['Druckdauer', 'd']]) {
    await add(page, name)
    await bind(page, card(page, name), letter)
  }
  await enter(card(page, 'Druckdauer').getByLabel('Untergrenze'), '150')
  await reopen(page)
  await expect(card(page, 'Druckdauer').getByLabel('Untergrenze')).toHaveValue('150')
  await card(page, 'Loslassen').getByRole('button', { name: 'Entfernen', exact: true }).click()
  await expect(card(page, 'Loslassen')).toHaveCount(0)
  await expect(card(page, 'Dreifachtipp')).toHaveCount(1)
})
