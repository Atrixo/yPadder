import type { LivePayload, ProfileView } from './tauri'
import { tr } from './i18n'
import { appVersion } from './version'

export function diagnose(p: LivePayload, profile: ProfileView | null, locked: boolean) {
  const active = p.devices.find((device) => device.active)
  const player = active?.player
  const name = p.osk ? tr`Bildschirmtastatur` : p.multiplayer ? player?.profile : p.mappingName ?? profile?.name
  const source = p.osk ? 'keyboard'
    : p.multiplayer && !player ? 'unassigned'
    : p.multiplayer ? 'player'
    : !name ? 'none'
    : locked ? 'locked'
    : profile?.name === name ? profile.selection?.source ?? 'opened' : 'opened'
  const reasons = {
    keyboard: tr`Bildschirmtastatur`,
    unassigned: tr`Kein Spielerprofil zugeordnet`,
    player: tr`Feste Zuordnung pro Controller`,
    none: tr`Kein Profil geöffnet`,
    locked: tr`Profil fixiert`,
    opened: tr`Im Editor geöffnet`,
    restored: tr`Beim Start wiederhergestellt`,
    rule: tr`Regel ${profile?.selection?.number}`,
    steam: tr`Steam-Spielzuordnung`,
    default: tr`Standardprofil`,
  }
  const actions = name ? p.resolvedActions : []
  const outputs = actions.flatMap((action) => action.outputs)
  const duplicate = new Set(outputs).size < outputs.length
  const delivery = p.lastDelivery ?? (p.delivery?.submitted || p.delivery?.cursorAttempts ? p.delivery : null)
  return {
    active, source, name, reason: reasons[source], actions, duplicate, delivery,
    failed: delivery && (delivery.accepted < delivery.submitted || delivery.cursorMoves < delivery.cursorAttempts),
    layer: name ? p.layer + 1 : null,
    layerName: p.layerName ?? (!p.multiplayer && !p.osk ? profile?.layers[p.layer]?.name : null),
  }
}

export function previewReport(p: LivePayload, summary: ReturnType<typeof diagnose>) {
  const family = summary.active?.family ?? p.family
  const d = summary.delivery
  return JSON.stringify({
    version: appVersion,
    backend: p.backend === 'SDL3' || p.backend === 'XInput' ? p.backend : 'Unknown',
    controllers: p.devices.length,
    activeFamily: family && ['xbox', 'playstation', 'nintendo', 'steam', 'generic'].includes(family) ? family : null,
    multiplayer: !!p.multiplayer,
    selection: summary.source,
    enabled: p.enabled,
    calibrating: !!p.calibrating,
    layer: summary.layer,
    bindingResolved: summary.actions.length > 0,
    overridesBase: summary.actions.some((action) => action.overridesBase),
    duplicateOutput: summary.duplicate,
    lastWindowsBatch: d ? {
      submitted: d.submitted,
      accepted: d.accepted,
      cursorAttempts: d.cursorAttempts,
      cursorMoves: d.cursorMoves,
    } : null,
  }, null, 2)
}
