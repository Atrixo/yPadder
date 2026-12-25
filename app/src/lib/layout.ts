import { invoke } from '@tauri-apps/api/core'
import { tr } from './i18n'
import { badgeName, controlName } from './labels'
import { inTauri, snake, type LivePayload } from './tauri'

export type Point = { x: number; y: number; name: string }
export type Layout = { points: Record<string, Point>; pixels: number[] | null; source: string }
export type LayoutImport = { layout: Layout; warnings: number }

const controls: Record<string, string> = {
  Button1: 'button.south', Button2: 'button.east', Button3: 'button.west', Button4: 'button.north',
  Button5: 'button.left_shoulder', Button6: 'button.right_shoulder', Button7: 'button.back',
  Button8: 'button.start', Button9: 'button.left_stick', Button10: 'button.right_stick',
  TriggerLeft: 'trigger.left', TriggerRight: 'trigger.right', Gyro: 'gyro', Touchpad: 'touchpad',
}
const arrows: Record<string, string> = { Up: '↑', Right: '→', Down: '↓', Left: '←' }
for (const d in arrows) {
  controls['DPad' + d] = 'button.dpad_' + d.toLowerCase()
  controls['Stick1' + d] = 'stick.left'
  controls['Stick2' + d] = 'stick.right'
}
for (let i = 11; i <= 32; i++) controls['Button' + i] = 'button.extra' + i
export const targets = Object.keys(controls)

export function targetId(target: string) {
  return controls[target]
}

export function targetName(target: string, family: string | null, short = false) {
  const id = controls[target]
  if (!id) return target
  const label = (short ? badgeName : controlName)(id, family)
  if (short && label.length > 3) return badgeName(id, null)
  return target.startsWith('Stick') ? label + (short ? '' : ' ') + arrows[target.slice(6)] : label
}

export function highlighted(target: string, live: LivePayload) {
  const id = controls[target]
  if (id === 'gyro') return Math.hypot(...live.gyro) > 20
  if (id === 'touchpad') return live.touch.some((t) => t[0] > 0) || live.buttons.includes('Touchpad')
  if (id === 'trigger.left') return live.leftTrigger > 0.1
  if (id === 'trigger.right') return live.rightTrigger > 0.1
  if (target.startsWith('Stick')) {
    const [x, y] = target.startsWith('Stick1') ? live.leftStick : live.rightStick
    return ({ Up: y, Right: x, Down: -y, Left: -x }[target.slice(6)] ?? 0) > 0.3
  }
  return live.buttons.some((button) => 'button.' + snake(button) === id)
}

export function defaultLayout(): Layout {
  const points: Layout['points'] = {}
  function put(id: string, x: number, y: number) {
    points[id] = { x, y, name: '' }
  }
  function cross(id: string, x: number, y: number) {
    put(id + 'Up', x, y - 34)
    put(id + 'Right', x + 34, y)
    put(id + 'Down', x, y + 34)
    put(id + 'Left', x - 34, y)
  }
  put('TriggerLeft', 54, 7)
  put('TriggerRight', 428, 7)
  put('Button5', 94, 7)
  put('Button6', 388, 7)
  put('Button7', 203, 82)
  put('Button8', 279, 82)
  put('Button1', 407, 132)
  put('Button2', 441, 98)
  put('Button3', 373, 98)
  put('Button4', 407, 64)
  put('Button9', 76, 98)
  put('Button10', 321, 177)
  cross('Stick1', 76, 98)
  cross('Stick2', 321, 177)
  cross('DPad', 160, 177)
  return { points, source: '', pixels: null }
}

const transparent = 0xff00ff

function canvas() {
  const canvas = document.createElement('canvas')
  canvas.width = 512
  canvas.height = 256
  return canvas.getContext('2d')!
}

export async function readImage(file: File) {
  if (!['image/png', 'image/jpeg', 'image/webp', 'image/bmp'].includes(file.type) || file.size > 16 * 1024 * 1024) {
    throw new Error(tr`Bitte PNG, JPEG, BMP oder WebP bis 16 MB wählen.`)
  }
  const image = await createImageBitmap(file).catch(() => { throw new Error(tr`Bild konnte nicht geladen werden.`) })
  const ctx = canvas()
  const scale = Math.min(512 / image.width, 256 / image.height)
  const w = Math.round(image.width * scale)
  const h = Math.round(image.height * scale)
  ctx.drawImage(image, Math.floor((512 - w) / 2), Math.floor((256 - h) / 2), w, h)
  image.close()
  const { data } = ctx.getImageData(0, 0, 512, 256)
  const pixels: number[] = []
  for (let i = 0; i < data.length; i += 4) {
    const rgb = data[i] << 16 | data[i + 1] << 8 | data[i + 2]
    pixels.push(data[i + 3] < 128 ? transparent : rgb === transparent ? transparent - 1 : rgb)
  }
  return pixels
}

export function preview(pixels: number[] | null) {
  if (!pixels) return null
  const ctx = canvas()
  const image = ctx.createImageData(512, 256)
  pixels.forEach((v, i) => {
    image.data[i * 4] = v >> 16
    image.data[i * 4 + 1] = v >> 8 & 255
    image.data[i * 4 + 2] = v & 255
    image.data[i * 4 + 3] = v === transparent ? 0 : 255
  })
  ctx.putImageData(image, 0, 0)
  return ctx.canvas.toDataURL()
}

const localKey = 'ypadder.layout.'
export async function getLayout(device: string): Promise<Layout | null> {
  if (inTauri) return invoke('get_layout', { device })
  return JSON.parse(localStorage.getItem(localKey + device) ?? localStorage.getItem(localKey) ?? 'null')
}

export async function saveLayout(device: string, layout: Layout | null) {
  if (inTauri) return invoke('set_layout', { device, layout })
  if (layout) localStorage.setItem(localKey + device, JSON.stringify(layout))
  else localStorage.removeItem(localKey + device)
}

export async function importLayout(file: File): Promise<LayoutImport> {
  if (file.size > 3 * 1024 * 1024) throw new Error(tr`Controllerdatei zu groß (maximal 3 MB).`)
  return invoke('import_layout', new Uint8Array(await file.arrayBuffer()))
}

export const exportLayout = (layout: Layout) => invoke<boolean>('export_layout', { layout })
