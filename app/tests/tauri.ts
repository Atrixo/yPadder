import type { Page } from '@playwright/test'
import type { LivePayload, ProfileView, Settings, StickConfig } from '../src/lib/tauri'

declare global {
  interface Window {
    events: {
      profileLock: (locked: boolean) => void
      elevation: (exe: string | null) => void
      profile: (patch: Partial<ProfileView>) => void
      autoSwitch: (revision: number) => void
      finishEdit: () => void
    }
    calls: { cmd: string; args: unknown }[]
    mapperProcesses: string[]
    updatePackage?: { version: string; size: number; portable: boolean; notes?: string | null }
    sendLive: (patch: Partial<LivePayload>) => void
  }
}

export async function mockTauri(page: Page, portable = false, lastProfile: string | null = null) {
  await page.addInitScript(({ portable, lastProfile }) => {
    const listeners = new Map<string, (event: unknown) => void>()
    const live: LivePayload = {
      backend: 'SDL3', device: 'Testpad', family: 'xbox', tickRate: 250,
      buttons: [], leftStick: [0, 0], rightStick: [0, 0], leftTrigger: 0, rightTrigger: 0,
      gyro: [0, 0, 0], touch: [], hasGyro: false, hasTouchpad: false,
      enabled: false, layer: 0, devices: [], pinned: false, steam: false,
      resolvedActions: [], outputError: null,
    }
    const stick: StickConfig = { inner_deadzone: 0.25, outer_deadzone: 1, anti_deadzone: 0, shape: 'radial', diagonal_overlap: 45, curve: 2 }
    const profile: ProfileView = {
      id: 'desktop', revision: 1, name: 'Desktop', notes: [], bindings: [], macros: [],
      canUndo: false, canRedo: false, sticks: [stick, stick],
      layers: [{ name: 'Basis', transparent: false }, { name: 'Spiel', transparent: true }],
      gyro: { enabled: false, speed: 10, deadzone: 1, activation: 'always', horizontal: 'yaw', invert_x: false, invert_y: false },
      touchpad: { enabled: false, speed: 1600, tap_click: true, scroll: true },
    }
    const settings: Partial<Settings> = {
      portable, lastProfile,
      controllerNav: true, rules: [], ignoreApps: [], autoProfiles: true,
      panic: { enabled: true, buttons: [], holdMs: 1000, hotkey: 'Ctrl+Alt+Pause' },
    }
    window.sendLive = (patch) => {
      Object.assign(live, patch)
      listeners.get('live')!({ payload: structuredClone(live) })
    }
    const entries = ['switched', 'waiting', 'pending'].map((reason, i) => ({
      reason, exe: 'spiel.exe', target: 'game', rule: 2, stamp: Date.now() - i * 1000,
    }))
    window.calls = []
    window.mapperProcesses = []
    window.events = {
      profileLock: (locked) => listeners.get('status')!({ payload: { enabled: true, locked, elevated: false } }),
      elevation: (exe) => listeners.get('elevation-needed')!({ payload: { exe } }),
      profile: (patch) => listeners.get('profile-changed')!({ payload: { ...profile, ...patch } }),
      autoSwitch: (revision) => listeners.get('auto-switched')!({
        payload: { revision, from: profile.id, fromName: profile.name, toName: 'Spielprofil', exe: 'spiel.exe' },
      }),
      finishEdit: () => { throw new Error('Keine Bearbeitung ausstehend') },
    }
    Object.assign(window, {
      __TAURI_INTERNALS__: {
        transformCallback: (fn: unknown) => fn,
        invoke: async (cmd: string, args: { event: string; handler: (event: unknown) => void }) => {
          if (cmd !== 'plugin:event|listen') window.calls.push({ cmd, args })
          switch (cmd) {
            case 'plugin:event|listen': listeners.set(args.event, args.handler); return 1
            case 'preview_xpadder_profile':
            case 'preview_xpadder_export':
              return {
                sets: [{ number: 1, name: '', count: 2, entries: ['Button1 → Q', 'Button2 → W'] }, { number: 2, name: 'Spiel', count: 1, entries: ['Button2 → Z'] }],
                notes: ['Set 1 · Button12'], original: cmd === 'preview_xpadder_export',
              }
            case 'import_xpadder_profile':
              return { ...profile, name: (args as unknown as { name: string }).name, revision: 3 }
            case 'export_diagnostics':
            case 'export_xpadder_profile': return true
            case 'get_settings': return structuredClone(settings)
            case 'switch_history': return structuredClone(entries)
            case 'clear_switch_history': entries.length = 0; return
            case 'check_update': return window.updatePackage ?? null
            case 'open_project_page':
            case 'install_update': return
            case 'virtual_status': return { session: null, active: false, busy: false, driver: false, hidhide: false, slots: [], error: null, config: null }
            case 'running_mappers': return structuredClone(window.mapperProcesses)
            case 'save_settings': throw new Error('Hotkey belegt')
            case 'current_profile': return null
            case 'get_layout': return null
            case 'recent_apps':
            case 'list_backups':
            case 'list_profiles': return []
            case 'status': return { enabled: false, locked: false, elevated: false }
            case 'set_language': return
            case 'calibration_action': {
              const { action, token } = args as unknown as { action: string; token: number }
              return action === 'start' ? token + 1 : token
            }
            case 'create_template_profile':
              return { ...profile, id: 'template', name: (args as unknown as { name: string }).name, revision: 3 }
            case 'create_desktop_profile': return profile
            case 'open_profile': throw new Error('Profil nicht gefunden')
            case 'set_binding': throw new Error('Rückweg ungültig')
            case 'rename_profile':
              return new Promise((resolve) => {
                window.events.finishEdit = () => resolve({ ...profile, revision: 2, name: 'Alter Name' })
              })
            default: throw new Error(cmd)
          }
        },
      },
    })
  }, { portable, lastProfile })
}
