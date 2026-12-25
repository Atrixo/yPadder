<script lang="ts">
  import { highlighted, preview, targetId, targetName, type Layout } from './layout'
  import type { LivePayload } from './tauri'

  let { layout, live, selected, onselect, onmove }: {
    layout: Layout
    live: LivePayload
    selected: string
    onselect: (target: string) => void
    onmove?: (target: string, x: number, y: number) => void
  } = $props()

  let root: SVGSVGElement
  const pixels = $derived(layout.pixels)
  const image = $derived(preview(pixels))
  const editing = $derived(!!onmove)
  let drag: { pointer: number; target: string; dx: number; dy: number } | null = null

  function position(e: PointerEvent) {
    return new DOMPoint(e.clientX, e.clientY).matrixTransform(root.getScreenCTM()!.inverse())
  }

  function begin(e: PointerEvent, target: string) {
    if (!editing || e.button !== 0 || !e.isPrimary) return
    const p = position(e)
    const { x, y } = layout.points[target]
    drag = { pointer: e.pointerId, target, dx: p.x - x, dy: p.y - y }
    const element = e.currentTarget as SVGGElement
    element.setPointerCapture(e.pointerId)
    onselect(target)
  }

  function move(e: PointerEvent) {
    if (!drag || drag.pointer !== e.pointerId) return
    const p = position(e)
    onmove?.(drag.target, p.x - drag.dx, p.y - drag.dy)
  }

  function key(e: KeyboardEvent, target: string) {
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault()
      onselect(editing ? target : targetId(target))
    } else if (editing && e.key.startsWith('Arrow')) {
      e.preventDefault()
      const { x, y } = layout.points[target]
      const delta = e.shiftKey ? 10 : 1
      onmove?.(target,
        x + (e.key === 'ArrowLeft' ? -delta : e.key === 'ArrowRight' ? delta : 0),
        y + (e.key === 'ArrowUp' ? -delta : e.key === 'ArrowDown' ? delta : 0))
    }
  }
</script>

<svg bind:this={root} xmlns="http://www.w3.org/2000/svg" class={{ editing }} width={editing ? '100%' : 512} height={editing ? 'auto' : 256} viewBox="0 0 512 256">
  {#if image}
    <image href={image} width="512" height="256" />
  {:else}
    <path d="M75 50 Q256 31 437 50 C499 60 501 197 474 226 Q444 251 395 203 L370 225 H143 L119 203 Q68 251 38 226 C11 199 13 60 75 50Z" fill="var(--surface-2)" stroke="var(--border-strong)" />
  {/if}
  {#each Object.entries(layout.points) as [target, point] (target)}
    {const id = $derived(targetId(target))}
    {const active = $derived(editing ? selected === target : selected === id || (id === 'touchpad' && selected === 'button.touchpad'))}
    {const label = $derived(targetName(target, live.family ?? null))}
    {const badge = $derived(point.name && point.name.length <= 3 ? point.name : targetName(target, live.family ?? null, true))}
    <g transform="translate({point.x} {point.y})" class={{ active, on: highlighted(target, live) }}
      role="button" aria-disabled={!editing && !id} aria-label={point.name ? point.name + ' · ' + label : label}
      aria-pressed={active} tabindex={editing && active ? 0 : -1}
      data-pad={editing ? undefined : id} data-layout={editing ? target : undefined}
      onpointerdown={(e) => begin(e, target)} onpointermove={move} onlostpointercapture={() => (drag = null)}
      onclick={() => (editing || id) && onselect(editing ? target : id)} onkeydown={(e) => key(e, target)}>
      <title>{point.name ? point.name + ' · ' + label : label}</title>
      <rect class="shape" x="1" y="1" width="28" height="28" rx="8" />
      <text class={{ small: badge.length === 3 }} x="15" y="19" text-anchor="middle">{badge}</text>
    </g>
  {/each}
</svg>

<style>
  svg { display: block; }
  .editing { touch-action: none; user-select: none; }
  g { cursor: pointer; }
  .editing g { cursor: grab; }
  .editing g:active { cursor: grabbing; }
  g[aria-disabled=true] { cursor: default; opacity: 0.75; }
  rect { fill: var(--surface-1); stroke: var(--border-strong); stroke-width: 1.5; }
  text { fill: var(--text-1); font: 600 12px var(--font-ui); pointer-events: none; }
  text.small { font-size: 10px; }
  .active rect, g:hover rect, g:focus-visible rect { stroke: var(--accent); stroke-width: 2; }
  .active rect { fill: var(--accent); }
  .active text { fill: var(--on-accent); }
  .on rect { fill: var(--signal); stroke: var(--surface-1); }
  .on text { fill: var(--surface-1); }
</style>
