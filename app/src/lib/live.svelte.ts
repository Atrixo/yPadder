import { inTauri, onLive, type LivePayload } from './tauri'
import { tr } from './i18n'
import { toast } from './toasts.svelte'

export const live: LivePayload = $state({
  backend: '',
  resolvedActions: [],
  outputError: null,
  device: null,
  family: null,
  buttons: [],
  leftStick: [0, 0],
  rightStick: [0, 0],
  leftTrigger: 0,
  rightTrigger: 0,
  enabled: false,
  layer: 0,
  tickRate: 0,
  devices: [],
  pinned: false,
  steam: false,
  osk: false,
  gyro: [0, 0, 0],
  touch: [
    [0, 0, 0],
    [0, 0, 0],
  ],
  hasGyro: false,
  hasTouchpad: false,
  dualLink: false,
})

export const pick = $state<{ preferred: string | null; family: string | null }>({ preferred: null, family: null })

export const historyMs = 30_000
export interface InputFrame {
  at: number
  sample: Omit<LivePayload, 'devices' | 'calibration'>
}

const frames: InputFrame[] = []

function expire(now: number) {
  while (frames.length && (now - frames[0].at > historyMs || frames.length > 8000)) frames.shift()
}

export function inputHistory(now: number) {
  expire(now)
  return frames.slice()
}

function apply(p: LivePayload) {
  const at = performance.now()
  const { devices, calibration, ...sample } = p
  frames.push({ at, sample })
  expire(at)
  if (p.outputError && p.outputError !== live.outputError) toast(tr`Ausgabefehler: ${p.outputError}`, 'error')
  Object.assign(live, p)
  if (p.family) pick.family = p.family
}

export function family(): string | null {
  const pinned = pick.preferred ? live.devices.find((d) => d.key === pick.preferred) : null
  if (pinned) return pinned.family
  if (live.devices.length === 1) return live.devices[0].family
  return pick.family ?? live.family ?? null
}

function demo() {
  let t = 0
  const order = ['South', 'East', 'West', 'North', 'LeftShoulder', 'DPadUp']
  setInterval(() => {
    t += 0.03
    apply({
      backend: 'Demo',
      resolvedActions: [],
      outputError: null,
      device: tr`Demo-Controller`,
      family: 'xbox',
      buttons: Math.sin(t * 2) > 0.6 ? [order[Math.floor(t) % order.length]] : [],
      leftStick: [Math.cos(t) * 0.8, Math.sin(t) * 0.8],
      rightStick: [Math.sin(t * 0.7) * 0.5, 0],
      leftTrigger: (Math.sin(t) + 1) / 2,
      rightTrigger: 0,
      enabled: live.enabled,
      layer: 0,
      tickRate: 250,
      devices: [
        { key: 'demo', name: tr`Demo-Controller`, family: 'xbox', active: true },
        { key: 'ds', name: 'DualSense Wireless Controller', family: 'playstation', active: false },
      ],
      pinned: false,
      steam: true,
      osk: false,
      gyro: [Math.sin(t * 1.3) * 60, Math.cos(t) * 90, 0],
      touch: [
        [Math.sin(t) > 0 ? 1 : 0, (Math.sin(t * 0.8) + 1) / 2, (Math.cos(t * 0.6) + 1) / 2],
        [0, 0, 0],
      ],
      hasGyro: true,
      hasTouchpad: true,
    })
  }, 33)
}

export function startLive() {
  if (inTauri) {
    void onLive(apply)
  } else {
    demo()
  }
}
