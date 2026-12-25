<script lang="ts">
  import { tr } from './i18n'
  import { response } from './stick'
  import type { StickConfig } from './tauri'

  let {
    config,
    magnitude,
    onedit,
    oncommit,
  }: {
    config: StickConfig
    magnitude: number
    onedit: (points: [number, number][]) => void
    oncommit: () => void
  } = $props()

  const S = 200
  const STEPS = 80

  let svg = $state<SVGSVGElement | null>(null)
  let dragging = $state<number | null>(null)

  const span = $derived(Math.max(1e-6, config.outer_deadzone - config.inner_deadzone))
  const anti = $derived(Math.min(0.9, Math.max(0, config.anti_deadzone)))

  const path = $derived.by(() => {
    const parts: string[] = []
    for (let i = 0; i <= STEPS; i++) {
      const x = i / STEPS
      parts.push(`${i ? 'L' : 'M'}${(x * S).toFixed(2)} ${(S - response(config, x) * S).toFixed(2)}`)
    }
    return parts.join(' ')
  })

  const handles = $derived(
    (config.curve_points ?? []).map(([x, y]) => ({
      cx: (config.inner_deadzone + x * span) * S,
      cy: S - (anti + (1 - anti) * y) * S,
    })),
  )

  const dot = $derived({
    cx: Math.min(1, magnitude) * S,
    cy: S - response(config, Math.min(1, magnitude)) * S,
  })

  function toCurve(e: PointerEvent): [number, number] {
    const r = svg!.getBoundingClientRect()
    const px = ((e.clientX - r.left) / r.width) * S
    const py = ((e.clientY - r.top) / r.height) * S
    const x = (px / S - config.inner_deadzone) / span
    const y = (1 - py / S - anti) / Math.max(1e-6, 1 - anti)
    return [x, Math.min(1, Math.max(0, y))]
  }

  function down(e: PointerEvent, i: number) {
    dragging = i
    ;(e.currentTarget as Element).setPointerCapture(e.pointerId)
  }

  function move(e: PointerEvent) {
    if (dragging === null || !config.curve_points) return
    const pts = config.curve_points.map((p) => [...p] as [number, number])
    const [x, y] = toCurve(e)
    const lo = dragging > 0 ? pts[dragging - 1][0] + 0.02 : 0.02
    const hi = dragging < pts.length - 1 ? pts[dragging + 1][0] - 0.02 : 0.98
    const below = dragging > 0 ? pts[dragging - 1][1] : 0
    const above = dragging < pts.length - 1 ? pts[dragging + 1][1] : 1
    const cy = Math.min(above, Math.max(below, y))
    pts[dragging] = [Math.round(Math.min(hi, Math.max(lo, x)) * 1000) / 1000, Math.round(cy * 1000) / 1000]
    onedit(pts)
  }

  function up() {
    if (dragging === null) return
    dragging = null
    oncommit()
  }

  function nudge(e: KeyboardEvent, i: number) {
    if (!config.curve_points) return
    const step = e.shiftKey ? 0.05 : 0.01
    const d: Record<string, [number, number]> = {
      ArrowLeft: [-step, 0],
      ArrowRight: [step, 0],
      ArrowUp: [0, step],
      ArrowDown: [0, -step],
    }
    const delta = d[e.key]
    if (!delta) return
    e.preventDefault()
    const pts = config.curve_points.map((p) => [...p] as [number, number])
    const lo = i > 0 ? pts[i - 1][0] + 0.02 : 0.02
    const hi = i < pts.length - 1 ? pts[i + 1][0] - 0.02 : 0.98
    const below = i > 0 ? pts[i - 1][1] : 0
    const above = i < pts.length - 1 ? pts[i + 1][1] : 1
    const x = Math.min(hi, Math.max(lo, pts[i][0] + delta[0]))
    const y = Math.min(above, Math.max(below, pts[i][1] + delta[1]))
    pts[i] = [Math.round(x * 1000) / 1000, Math.round(y * 1000) / 1000]
    onedit(pts)
  }
</script>

<svg
  bind:this={svg}
  class="curve"
  class:editing={dragging !== null}
  viewBox="-6 -6 {S + 12} {S + 12}"
  role="img"
  aria-label={tr`Antwortkurve des Sticks`}
  onpointermove={move}
  onpointerup={up}
  onpointercancel={up}
>
  <rect class="bg" x="0" y="0" width={S} height={S} rx="4" />
  {#each [0.25, 0.5, 0.75] as g (g)}
    <line class="grid" x1={g * S} y1="0" x2={g * S} y2={S} />
    <line class="grid" x1="0" y1={g * S} x2={S} y2={g * S} />
  {/each}
  <rect class="dead" x="0" y="0" width={config.inner_deadzone * S} height={S} />
  <rect class="dead" x={config.outer_deadzone * S} y="0" width={(1 - config.outer_deadzone) * S} height={S} />
  <line class="diag" x1="0" y1={S} x2={S} y2="0" />
  <path class="line" d={path} />
  {#if magnitude > 0.02}
    <circle class="live" cx={dot.cx} cy={dot.cy} r="5.5" />
  {/if}
  {#each handles as h, i (i)}
    <circle
      class="handle"
      class:active={dragging === i}
      cx={h.cx}
      cy={h.cy}
      r="6"
      role="slider"
      tabindex="0"
      aria-valuetext={tr`Eingang ${Math.round((config.curve_points?.[i]?.[0] ?? 0) * 100)} %, Ausgang ${Math.round((config.curve_points?.[i]?.[1] ?? 0) * 100)} %`}
      onkeydown={(e) => nudge(e, i)}
      onkeyup={(e) => e.key.startsWith('Arrow') && oncommit()}
      aria-label={`Kurvenpunkt ${i + 1}`}
      aria-valuenow={Math.round((config.curve_points?.[i]?.[1] ?? 0) * 100)}
      onpointerdown={(e) => down(e, i)}
    />
  {/each}
</svg>

<style>
  .curve {
    width: 100%;
    aspect-ratio: 1;
    display: block;
    touch-action: none;
    user-select: none;
  }
  .bg {
    fill: var(--surface-2);
    stroke: var(--border);
  }
  .grid {
    stroke: var(--border);
    stroke-width: 0.5;
  }
  .dead {
    fill: var(--text-3);
    opacity: 0.12;
  }
  .diag {
    stroke: var(--text-3);
    stroke-dasharray: 3 3;
    stroke-width: 0.75;
    opacity: 0.6;
  }
  .line {
    fill: none;
    stroke: var(--accent);
    stroke-width: 2.25;
    stroke-linejoin: round;
  }
  .live {
    fill: var(--signal);
    stroke: var(--surface-1);
    stroke-width: 1.5;
  }
  .handle {
    fill: var(--surface-1);
    stroke: var(--accent);
    stroke-width: 2;
    cursor: grab;
  }
  .handle:hover,
  .handle.active {
    fill: var(--accent);
  }
  .editing,
  .editing .handle {
    cursor: grabbing;
  }
</style>
