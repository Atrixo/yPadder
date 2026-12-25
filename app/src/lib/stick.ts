import type { StickConfig } from './tauri'

export function curve(c: StickConfig, x: number): number {
  x = Math.min(1, Math.max(0, x))
  const points = c.curve_points
  if (!points) return Math.pow(x, Math.max(0.01, c.curve))
  let prev: [number, number] = [0, 0]
  for (const p of [...points, [1, 1] as [number, number]]) {
    if (x <= p[0]) {
      const span = p[0] - prev[0]
      if (span <= 1e-6) return p[1]
      return prev[1] + ((p[1] - prev[1]) * (x - prev[0])) / span
    }
    prev = p
  }
  return 1
}

export function response(c: StickConfig, magnitude: number): number {
  if (magnitude <= 0 || magnitude < c.inner_deadzone) return 0
  const span = Math.max(1e-6, c.outer_deadzone - c.inner_deadzone)
  const norm = Math.min(1, Math.max(0, (magnitude - c.inner_deadzone) / span))
  const anti = Math.min(0.9, Math.max(0, c.anti_deadzone))
  return anti + (1 - anti) * curve(c, norm)
}

export function pointsFromPower(e: number): [number, number][] {
  return [0.25, 0.5, 0.75].map((x) => [x, Math.round(Math.pow(x, e) * 1000) / 1000])
}
