import { invoke } from '@tauri-apps/api/core'

interface StickRange {
  center: [number, number]
  deadzone: number
  outer: [number, number, number, number]
}

export interface CalibrationStatus {
  token: number
  stage: 'idle' | 'buttons' | 'rest' | 'range' | 'preview' | 'release'
  buttons: string[]
  progress: number
  ready: boolean
  values: {
    gyro_bias?: [number, number, number]
    sticks: [StickRange, StickRange]
    triggers: [[number, number], [number, number]]
  } | null
  corrected: [number, number, number, number, number, number]
  error: string | null
}

export type CalibrationAction = 'start' | 'measure' | 'preview' | 'save' | 'cancel' | 'reset'

export function calibrate(key: string, token: number, action: CalibrationAction) {
  return invoke<number>('calibration_action', { key, token, action })
}
