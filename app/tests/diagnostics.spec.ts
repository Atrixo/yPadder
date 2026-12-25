import { expect, test, type Page } from './german'
import type { LivePayload } from '../src/lib/tauri'
import { mockTauri } from './tauri'

async function show(page: Page, tab: string) {
  await page.setViewportSize({ width: 960, height: 620 })
  await page.clock.install({ time: 0 })
  await page.clock.pauseAt(1000)
  await mockTauri(page)
  await page.goto('/')
  await page.locator('.side .settings').click()
  await page.getByRole('tab', { name: 'Diagnose' }).click()
  await page.getByRole('tab', { name: tab }).click()
  return page.getByRole('region', { name: 'Diagnose' })
}

async function send(page: Page, patch: Partial<LivePayload>, ms = 120) {
  await page.evaluate((p) => window.sendLive(p), patch)
  await page.clock.runFor(ms)
}

test('Eingabetest friert Rohwerte, Profil, Ebene, Aktion und Windows-Bestätigung ein', async ({ page }) => {
  const panel = await show(page, 'Eingabetest')
  await send(page, {
    buttons: ['West'], rightStick: [-0.75, 0.1], mappingName: 'Spiel A', layer: 1, layerName: 'Fahren',
    resolvedNow: true, resolvedActions: [{ control: 'button.west', outputs: ['key:Space'] }],
  })
  await expect(panel).toContainText('Vorschau bei ausgeschaltetem Mapping')
  await expect(panel).toContainText('Keine Übermittlung')
  await expect(panel).toContainText('Taste X → key:Space')
  await send(page, {
    enabled: true, delivery: { submitted: 2, accepted: 1, cursorAttempts: 0, cursorMoves: 0 }, outputError: 'KeyUp',
  })
  await expect(panel).toContainText('1 von 2 angenommen')
  await expect(panel).toContainText('KeyUp')
  await panel.getByRole('button', { name: 'Pausieren' }).click()
  await send(page, {
    mappingName: 'Spiel B', layer: 0, layerName: 'Basis', rightStick: [0, 0],
    resolvedNow: false, delivery: { submitted: 1, accepted: 1, cursorAttempts: 1, cursorMoves: 1 },
  })
  await expect(panel).toContainText('Spiel A · 2 Fahren')
  await expect(panel).toContainText('-0.750')
  const slider = panel.getByRole('slider', { name: 'Messzeitpunkt' })
  const before = Number(await slider.inputValue())
  await panel.getByRole('button', { name: 'Vorherige Messung' }).click()
  await expect(slider).toHaveValue(String(before - 120))
  await expect(slider).toHaveAttribute('aria-valuetext', await panel.locator('.toolbar code').innerText())
  await expect(panel).toContainText('Keine Übermittlung')
  await panel.getByRole('button', { name: 'Nächste Messung' }).click()
  await expect(slider).toHaveValue(String(before))
  await expect(panel).toContainText('1 von 2 angenommen')
  await panel.getByRole('button', { name: 'Fortsetzen' }).click()
  await expect(panel).toContainText('Spiel B · 1 Basis')
  await expect(panel).toContainText('SetCursorPos · 1 von 1 angenommen')
  await expect(panel).not.toContainText('KeyUp')
  await expect(panel).not.toContainText('key:Space')
  await page.clock.fastForward(31000)
  await send(page, { mappingName: 'Spiel C' })
  await expect(panel.getByRole('button', { name: 'Vorherige Messung' })).toBeDisabled()
  await expect(panel).not.toContainText('Spiel A')
})

test('Eingabetest nimmt kurze Tasten auf und gibt die Navigation nach langem B frei', async ({ page }) => {
  const panel = await show(page, 'Eingabetest')
  await send(page, {})
  for (const button of ['East', 'DPadLeft', 'LeftShoulder', 'South']) {
    await send(page, { buttons: [button] })
    await send(page, { buttons: [] })
  }
  await expect(panel.getByRole('button', { name: 'Pausieren' })).toBeVisible()
  await send(page, { buttons: ['East'] }, 690)
  await send(page, { buttons: [] })
  await expect(panel.getByRole('button', { name: 'Fortsetzen' })).toBeFocused()
})

test('Konfliktassistent unterscheidet laufende Programme, Verbindungen und kollidierende Auslöser', async ({ page }) => {
  const panel = await show(page, 'Konflikte')
  await expect(panel).toContainText('Keine bekannten Mapper-Prozesse gefunden')
  await page.evaluate(() => {
    window.mapperProcesses = ['Steam', 'DS4Windows', 'reWASD', 'JoyToKey', 'Xpadder']
    window.events.elevation('spiel.exe')
    const b = { layer: 0, control: 'button.south', holdMs: null, toggle: false, turboHz: null, turboDuty: null, outputs: [{ id: 'key:Space', label: 'Leertaste' }] }
    window.events.profile({ bindings: [
      { ...b, trigger: 'press' },
      { ...b, trigger: 'hold', holdMs: 400 },
      { ...b, control: 'button.west', trigger: 'tap' },
      { ...b, layer: 1, trigger: 'hold', holdMs: 400 },
    ] })
    window.sendLive({ devices: [
      { key: 'a', name: 'Pad 1', family: 'xbox', active: true, connection: 'wired' },
      { key: 'b', name: 'Pad 2', family: 'xbox', active: false, connection: 'bluetooth' },
    ] })
  })
  await panel.getByRole('button', { name: 'Erneut prüfen' }).click()
  await expect(panel).toContainText('Ob sie diesen Controller steuern, ist unbekannt')
  for (const program of ['Steam', 'DS4Windows', 'reWASD', 'JoyToKey', 'Xpadder']) {
    await expect(panel.getByText(program, { exact: true })).toBeVisible()
  }
  await expect(panel).toContainText('Es können zwei Geräte sein')
  await expect(panel).toContainText('spiel.exe läuft als Administrator')
  await expect(panel).toContainText('Basis · Taste A nutzt Drücken und Halten')
  await expect(panel).toContainText('Taste A / Taste X → key:Space')
  await expect(panel).toContainText('Spiel · Taste A / Taste X → key:Space')
  await expect(panel).not.toContainText('Spiel · Taste A nutzt Drücken und Halten')
  await page.evaluate(() => {
    window.mapperProcesses = []
    window.events.elevation(null)
    window.events.profile({ revision: 2, bindings: [] })
    window.sendLive({ devices: [] })
  })
  await page.clock.fastForward(6000)
  await expect(panel).toContainText('Keine bekannten Mapper-Prozesse gefunden')
  await expect(panel).toContainText('Keine Hinweise auf Verbindungs- oder Rechteprobleme')
  await expect(panel).toContainText('Keine Überschneidungen erkannt')
})

const pair = [
  { key: 'secret-serial-1', instance: 1, name: 'Pad links', family: 'xbox', active: true },
  { key: 'secret-serial-2', instance: 2, name: 'Pad rechts', family: 'xbox', active: false },
]

test('Zwei Pads · unzugeordnetes Gerät übernimmt kein Editorprofil', async ({ page }) => {
  const panel = await show(page, 'Übersicht')
  await page.evaluate(() => window.events.profile({ name: 'Editor' }))
  const player = { id: 'secret-id', profile: 'Fahren', layer: 0, running: true }
  await send(page, { devices: [pair[0], { ...pair[1], player }], multiplayer: true, enabled: true, device: 'Pad links' })
  await expect(panel.locator('.facts')).toContainText('Kein Spielerprofil zugeordnet')
  await expect(panel.locator('.facts')).not.toContainText('Editor')
  await expect(panel).toContainText('Allgemein → Mehrspieler')
  await send(page, { devices: [{ ...pair[0], active: false }, { ...pair[1], player, active: true }], device: 'Pad rechts' })
  await expect(panel.locator('.facts')).toContainText('Feste Zuordnung pro Controller')
  await expect(panel.locator('.facts')).toContainText('Fahren')
})

test('Zwei Pads · Profilfixierung und Gerätewahl haben verschiedene Gründe', async ({ page }) => {
  const panel = await show(page, 'Übersicht')
  await page.evaluate(() => window.events.profile({ name: 'Desktop', selection: { source: 'rule', number: 2 } }))
  await send(page, { devices: pair, pinned: true, mappingName: 'Desktop' })
  await expect(panel).toContainText('Regel 2')
  await expect(panel).not.toContainText('Profil fixiert')
  await page.evaluate(() => window.events.profileLock(true))
  await expect(panel).toContainText('Profil fixiert')
  await page.evaluate(() => window.events.profileLock(false))
  await expect(panel).toContainText('Regel 2')
})

test('Zwei Pads · ausgeschaltetes Mapping zeigt eine Vorschau ohne Übermittlung', async ({ page }) => {
  const panel = await show(page, 'Übersicht')
  await send(page, { devices: pair, mappingName: 'Desktop', enabled: false, resolvedActions: [{ control: 'button.west', outputs: ['key:Space'] }] })
  await expect(panel).toContainText('Vorschau bei ausgeschaltetem Mapping')
  await expect(panel).toContainText('Taste X → key:Space')
  await expect(panel).toContainText('Noch keine Übermittlung')
})

test('Zwei Pads · gewinnende Belegung unterscheidet Überlagerung und Vererbung', async ({ page }) => {
  const panel = await show(page, 'Übersicht')
  await send(page, { devices: pair, enabled: true, mappingName: 'Fahren', layer: 1, layerName: 'Spiel',
    resolvedActions: [{ control: 'button.south', layer: 1, overridesBase: true, outputs: ['key:Tab'] }] })
  await expect(panel).toContainText('Taste A → key:Tab · Ebene 2')
  await expect(panel).toContainText('Überlagert die Basisbelegung')
  await send(page, { resolvedActions: [{ control: 'button.west', layer: 0, overridesBase: false, outputs: ['key:Enter'] }] })
  await expect(panel).toContainText('Taste X → key:Enter · Ebene 1')
  await expect(panel).not.toContainText('Überlagert die Basisbelegung')
})

test('Zwei Pads · letzte Windows-Meldung bleibt auch im Leerlauf eindeutig', async ({ page }) => {
  const panel = await show(page, 'Übersicht')
  const lastDelivery = { submitted: 2, accepted: 1, cursorAttempts: 1, cursorMoves: 0 }
  await send(page, { devices: pair, enabled: true, delivery: { submitted: 0, accepted: 0, cursorAttempts: 0, cursorMoves: 0 }, lastDelivery })
  await expect(panel).toContainText('Windows hat Eingaben abgewiesen')
  await expect(panel).toContainText('SendInput · 1 von 2 angenommen')
  await expect(panel).toContainText('SetCursorPos · 0 von 1 angenommen')
  await expect(panel).toContainText('alle Controller')
  await expect(panel).toContainText('Ob das Zielprogramm sie verwendet, bleibt offen')
  await send(page, { lastDelivery: { ...lastDelivery, accepted: 2, cursorMoves: 1 } })
  await expect(panel).not.toContainText('Windows hat Eingaben abgewiesen')
})

test('Zwei Pads · Steam allein ist kein Konflikt, doppelte Ausgabe hat gezielte Prüfschritte', async ({ page }) => {
  const panel = await show(page, 'Übersicht')
  await page.evaluate(() => (window.mapperProcesses = ['Steam', 'JoyToKey']))
  await send(page, { devices: pair, mappingName: 'Spiel', steam: true, enabled: true, resolvedActions: [{ control: 'button.south', outputs: ['key:Tab'] }] })
  await expect(panel).not.toContainText('Mögliche Doppelausgabe')
  await send(page, { resolvedActions: [{ control: 'button.south', outputs: ['key:Tab', 'key:Tab'] }] })
  await expect(panel).toContainText('Mögliche Doppelausgabe')
  await panel.getByRole('button', { name: 'Doppelte Eingaben prüfen' }).click()
  await expect(panel).toContainText('Direkte Controller-Steuerung im Spiel')
  await expect(panel).toContainText('einmal ohne Steam Input')
  await expect(panel).toContainText('Pausiere die Belegung in JoyToKey')
  await expect(panel).toContainText('Ob sie diesen Controller steuern, ist unbekannt')
  await expect(panel.getByRole('alert')).toHaveCount(0)
})

test('Diagnosebericht speichert ausschließlich die eingefrorene Vorschau', async ({ page }) => {
  const panel = await show(page, 'Übersicht')
  await page.evaluate(() => window.events.elevation('secret-window.exe'))
  await send(page, { devices: pair, device: 'secret-device', mappingName: 'secret-title', layerName: 'C:/secret-folder',
    outputError: 'secret-error', resolvedActions: [{ control: 'button.south', outputs: ['macro:5', 'key:Tab', 'secret-macro'] }],
    buttons: ['West'], lastDelivery: { submitted: 1, accepted: 1, cursorAttempts: 0, cursorMoves: 0 } })
  await panel.getByRole('button', { name: 'Diagnosebericht anzeigen' }).click()
  const report = await panel.locator('pre').innerText()
  expect(report).not.toMatch(/secret|macro:|key:|button\.|West|C:\//i)
  expect(JSON.parse(report)).toMatchObject({ controllers: 2, activeFamily: 'xbox', bindingResolved: true, lastWindowsBatch: { accepted: 1 } })
  await send(page, { devices: [], lastDelivery: null })
  await expect(panel.locator('pre')).toHaveText(report)
  expect(await page.evaluate(() => window.calls.filter((c) => c.cmd === 'export_diagnostics'))).toHaveLength(0)
  await panel.getByRole('button', { name: 'Bericht lokal speichern' }).click()
  expect(await page.evaluate(() => window.calls.filter((c) => c.cmd === 'export_diagnostics'))).toEqual([{ cmd: 'export_diagnostics', args: { report } }])
  await expect(panel.locator('pre')).toHaveCount(0)
})
