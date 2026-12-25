<script lang="ts">
  import { tr } from './i18n'
  import type { MenuView } from './radial'

  let { menu, onselect }: { menu: MenuView; onselect?: (index: number) => void } = $props()
  const step = $derived(2 * Math.PI / menu.labels.length)
  const point = (angle: number, radius: number) => [radius * Math.sin(angle), -radius * Math.cos(angle)]
  const clip = (label: string, limit: number) => label.length > limit ? label.slice(0, limit - 1) + '…' : label

  function sector(index: number) {
    const start = step * (index - 0.5) + 0.012
    const end = step * (index + 0.5) - 0.012
    return `M${point(start, 196)} A196 196 0 0 1 ${point(end, 196)} L${point(end, 80)} A80 80 0 0 0 ${point(start, 80)} Z`
  }
</script>

<svg viewBox="-202 -202 404 404" role="group" aria-label={menu.name}>
  <circle r="200" fill="#141826" fill-opacity="0.88" />
  {#each menu.labels as label, i}
    {const pos = $derived(point(step * i, 137))}
    <g role="button" aria-label={tr`Sektor ${i + 1} · ${label}`} aria-pressed={i === menu.selected}
      tabindex={onselect ? 0 : -1} class={{ editable: !!onselect, active: i === menu.selected }}
      onclick={() => onselect?.(i)}
      onkeydown={(e) => {
        if (e.key === 'Enter' || e.key === ' ') {
          e.preventDefault()
          onselect?.(i)
        }
      }}>
      <path d={sector(i)} />
      <text class="number" x={pos[0]} y={pos[1] - 6}>{i + 1}</text>
      <text x={pos[0]} y={pos[1] + 13}>{clip(label, menu.labels.length > 8 ? 7 : 11)}</text>
    </g>
  {/each}
  <text class="name" y="-8">{clip(menu.name, 16)}</text>
  <text y="15">{menu.selected === null ? tr`Abbrechen` : clip(menu.labels[menu.selected], 16)}</text>
</svg>

<style>
  svg {
    display: block;
    width: 100%;
    font: 600 14px var(--font-ui);
    text-anchor: middle;
    fill: #fff;
  }
  .number, .name {
    font-size: 12px;
    fill: #c9cce0;
  }
  .editable {
    cursor: pointer;
  }
  path {
    fill: #303649;
    stroke: #667087;
  }
  .active path {
    fill: #6752df;
    stroke: #c1bbff;
    stroke-width: 2;
  }
  .editable:hover path, .editable:focus path {
    stroke: white;
    stroke-width: 3;
  }
</style>
