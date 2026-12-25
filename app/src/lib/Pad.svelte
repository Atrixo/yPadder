<script lang="ts">
  import { tr } from './i18n'
  import LayoutSurface from './LayoutSurface.svelte'
  import { targetId, type Layout } from './layout'
  import { shortName, type Summary } from './labels'
  import { snake, type LivePayload } from './tauri'

  let {
    live,
    layout,
    summary,
    selected,
    onselect,
    sensors,
  }: {
    live: LivePayload
    layout?: Layout | null
    summary: (id: string) => Summary | null
    selected: string
    onselect: (id: string) => void
    sensors: { gyro: boolean; touchpad: boolean; gyroOn: boolean; touchOn: boolean }
  } = $props()

  const S = 0.92
  const OX = 208
  const OY = 80
  const W = 820
  const BASE_H = 432
  const LEFT_X = 190
  const RIGHT_X = 630
  const BOX_W = 176
  const BOX_H = 42
  const ROW = 47
  const TOP = 6
  const MIN_SCALE = 0.8

  let w = $state(0)
  let h = $state(0)

  const pressed = (b: string) => live.buttons.includes(b)

  const face = [
    { id: 'North', label: 'Y', cx: 336, cy: 104 },
    { id: 'West', label: 'X', cx: 306, cy: 134 },
    { id: 'East', label: 'B', cx: 366, cy: 134 },
    { id: 'South', label: 'A', cx: 336, cy: 164 },
  ]

  const dpad = [
    { id: 'DPadUp', x: 161, y: 170, w: 20, h: 22 },
    { id: 'DPadDown', x: 161, y: 212, w: 20, h: 22 },
    { id: 'DPadLeft', x: 139, y: 192, w: 22, h: 20 },
    { id: 'DPadRight', x: 181, y: 192, w: 22, h: 20 },
  ]

  type Callout = { id: string; name: string; ax: number; ay: number; live: () => boolean }

  const LEFT: Callout[] = [
    { id: 'trigger.left', name: 'LT', ax: 70, ay: 29, live: () => live.leftTrigger > 0.1 },
    { id: 'button.left_shoulder', name: 'LB', ax: 70, ay: 61, live: () => pressed('LeftShoulder') },
    { id: 'stick.left', name: tr`Linker Stick`, ax: 92, ay: 136, live: () => Math.hypot(...live.leftStick) > 0.3 },
    { id: 'button.left_stick', name: tr`L3 · Klick`, ax: 104, ay: 160, live: () => pressed('LeftStick') },
    { id: 'button.back', name: tr`Ansicht`, ax: 196, ay: 128, live: () => pressed('Back') },
    { id: 'button.dpad_up', name: tr`Steuerkreuz ↑`, ax: 166, ay: 172, live: () => pressed('DPadUp') },
    { id: 'button.dpad_left', name: tr`Steuerkreuz ←`, ax: 141, ay: 202, live: () => pressed('DPadLeft') },
    { id: 'button.dpad_right', name: tr`Steuerkreuz →`, ax: 192, ay: 210, live: () => pressed('DPadRight') },
    { id: 'button.dpad_down', name: tr`Steuerkreuz ↓`, ax: 166, ay: 232, live: () => pressed('DPadDown') },
  ]

  const RIGHT: Callout[] = [
    { id: 'trigger.right', name: 'RT', ax: 370, ay: 29, live: () => live.rightTrigger > 0.1 },
    { id: 'button.right_shoulder', name: 'RB', ax: 370, ay: 61, live: () => pressed('RightShoulder') },
    { id: 'button.north', name: 'Y', ax: 351, ay: 104, live: () => pressed('North') },
    { id: 'button.east', name: 'B', ax: 381, ay: 134, live: () => pressed('East') },
    { id: 'button.south', name: 'A', ax: 351, ay: 164, live: () => pressed('South') },
    { id: 'button.west', name: 'X', ax: 300, ay: 120, live: () => pressed('West') },
    { id: 'button.start', name: tr`Menü`, ax: 246, ay: 128, live: () => pressed('Start') },
    { id: 'stick.right', name: tr`Rechter Stick`, ax: 302, ay: 196, live: () => Math.hypot(...live.rightStick) > 0.3 },
    { id: 'button.right_stick', name: tr`R3 · Klick`, ax: 290, ay: 220, live: () => pressed('RightStick') },
  ]

  const touching = () => live.touch.some((t) => t[0] > 0)
  const GYRO: Callout = { id: 'gyro', name: 'Gyro', ax: 220, ay: 176, live: () => sensors.gyroOn && live.hasGyro && Math.hypot(...live.gyro) > 20 }
  const TOUCH: Callout = { id: 'touchpad', name: 'Touchpad', ax: 220, ay: 95, live: () => sensors.touchOn && touching() }
  const left = $derived(sensors.gyro ? [...LEFT, GYRO] : LEFT)
  const right = $derived(sensors.touchpad ? [TOUCH, ...RIGHT] : RIGHT)
  const columns = $derived([left, right])
  const all = $derived([...left, ...right])
  const H = $derived(Math.max(BASE_H, TOP + Math.max(left.length, right.length) * ROW))
  const wide = $derived(w === 0 || Math.min(w / W, h / H) >= MIN_SCALE)
  const isSel = (id: string) => selected === id || (id === 'touchpad' && selected === 'button.touchpad')
  const focusId = $derived(all.find((c) => isSel(c.id))?.id ?? all[0].id)

  let root = $state<HTMLElement>()

  $effect(() => {
    const id = selected === 'button.touchpad' ? 'touchpad' : selected
    queueMicrotask(() => root?.querySelector(`.grid [data-callout="${id}"]`)?.scrollIntoView({ block: 'nearest' }))
  })

  function rowY(i: number) {
    return TOP + i * ROW
  }

  function trim(text: string, max = 17) {
    return text.length > max ? text.slice(0, max - 1) + '…' : text
  }

  function nm(c: Callout) {
    return shortName(c.id, live.family) ?? c.name
  }

  function valueText(v: Summary | null) {
    if (!v) return tr`+ belegen`
    return v.inherited ? `↳ ${v.text}` : v.text
  }

  function aria(c: Callout) {
    const v = summary(c.id)
    if (!v) return tr`${nm(c)}: nicht belegt`
    if (v.muted) return `${nm(c)}: ${v.text}`
    return `${nm(c)}: ${v.text}${v.inherited ? tr` (von der Basis übernommen)` : ''}`
  }

  function moveFocus(id: string) {
    onselect(id)
    queueMicrotask(() => root?.querySelector<HTMLElement | SVGElement>(`[data-callout="${id}"]`)?.focus())
  }

  function key(e: KeyboardEvent, id: string) {
    const col = left.some((c) => c.id === id) ? 0 : 1
    const list = columns[col]
    const i = list.findIndex((c) => c.id === id)
    let next: string | null = null
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault()
      onselect(id)
      return
    }
    if (e.key === 'ArrowDown') next = list[Math.min(i + 1, list.length - 1)].id
    else if (e.key === 'ArrowUp') next = list[Math.max(i - 1, 0)].id
    else if (e.key === 'ArrowLeft' || e.key === 'ArrowRight') {
      const other = columns[col === 0 ? 1 : 0]
      next = other[Math.min(i, other.length - 1)].id
    } else if (e.key === 'Home') next = list[0].id
    else if (e.key === 'End') next = list[list.length - 1].id
    if (next) {
      e.preventDefault()
      moveFocus(next)
    }
  }

  function anchor(c: Callout) {
    if (!layout) return { x: OX + c.ax * S, y: OY + c.ay * S }
    const matches = Object.entries(layout.points).filter(([target]) => targetId(target) === c.id)
    if (!matches.length) return null
    const avg = (axis: 'x' | 'y') => matches.reduce((sum, [, p]) => sum + p[axis] + 15, 0) / matches.length
    return { x: OX + avg('x') * 0.86 * S, y: OY + (35 + avg('y') * 0.86) * S }
  }

  function line(point: { x: number; y: number }, i: number, side: 'l' | 'r') {
    const y = rowY(i) + BOX_H / 2
    const { x: ax, y: ay } = point
    if (side === 'l') return `M${LEFT_X} ${y} H${LEFT_X + 14} L${ax} ${ay}`
    return `M${RIGHT_X} ${y} H${RIGHT_X - 14} L${ax} ${ay}`
  }
</script>

{#snippet controller()}
  {#if layout}
    <g transform="translate(0 35) scale(0.86)">
      <LayoutSurface {layout} {live} {selected} {onselect} />
    </g>
  {:else}
  <path class="body" d="M95 82 Q220 52 345 82 Q412 96 422 205 Q428 272 375 274 Q340 276 312 222 L128 222 Q100 276 65 274 Q12 272 18 205 Q28 96 95 82 Z" />

  {#each [['Left', 70, live.leftTrigger], ['Right', 290, live.rightTrigger]] as [s, x, value] (s)}
    {const id = $derived(`trigger.${(s as string).toLowerCase()}`)}
    <g class={['ctl', { sel: selected === id }]} role="presentation" data-pad={id} onclick={() => onselect(id)}>
      <rect class="shape" x={x as number} y="18" width="80" height="22" rx="8" />
      <rect class="fill" x={x as number} y="18" width={80 * (value as number)} height="22" rx="8" />
      <text x={(x as number) + 40} y="33">{shortName(id, live.family)}</text>
    </g>
  {/each}

  {#each [['LeftShoulder', 'LB', 70], ['RightShoulder', 'RB', 274]] as [b, label, x] (b)}
    {const id = $derived(`button.${snake(b as string)}`)}
    <g class={['ctl', { sel: selected === id, on: pressed(b as string) }]} role="presentation" data-pad={id} onclick={() => onselect(id)}>
      <rect class="shape" x={x as number} y="50" width="96" height="22" rx="11" />
      <text x={(x as number) + 48} y="65">{shortName(id, live.family) ?? label}</text>
    </g>
  {/each}

  {#each [['Left', 122, 136, live.leftStick, 'LeftStick'], ['Right', 272, 196, live.rightStick, 'RightStick']] as [s, cx, cy, v, click] (s)}
    {const id = $derived(`stick.${(s as string).toLowerCase()}`)}
    {const p = $derived(v as [number, number])}
    <g class={['ctl', { sel: selected === id || selected === `button.${snake(click as string)}`, on: pressed(click as string) }]} role="presentation" data-pad={id} onclick={() => onselect(id)}>
      <circle class="shape" cx={cx as number} cy={cy as number} r="30" />
      <circle class="dot" cx={(cx as number) + p[0] * 20} cy={(cy as number) - p[1] * 20} r="7" />
    </g>
  {/each}

  {#each dpad as d (d.id)}
    {const id = $derived(`button.${snake(d.id)}`)}
    <g class={['ctl', { sel: selected === id, on: pressed(d.id) }]} role="presentation" data-pad={id} onclick={() => onselect(id)}>
      <rect class="shape" x={d.x} y={d.y} width={d.w} height={d.h} rx="4" />
    </g>
  {/each}

  {#if sensors.touchpad}
    <g class={['ctl', { sel: isSel('touchpad'), on: touching() || pressed('Touchpad') }]} role="presentation" data-pad={'touchpad'} onclick={() => onselect('touchpad')}>
      <rect class="shape" x="180" y="78" width="80" height="32" rx="7" />
    </g>
  {/if}

  {#each [['Back', 190], ['Start', 228]] as [b, x] (b)}
    {const id = $derived(`button.${snake(b as string)}`)}
    <g class={['ctl', { sel: selected === id, on: pressed(b as string) }]} role="presentation" data-pad={id} onclick={() => onselect(id)}>
      <rect class="shape" x={x as number} y="118" width="22" height="14" rx="7" />
    </g>
  {/each}

  {#each face as f (f.id)}
    {const id = $derived(`button.${snake(f.id)}`)}
    <g class={['ctl', { sel: selected === id, on: pressed(f.id) }]} role="presentation" data-pad={id} onclick={() => onselect(id)}>
      <circle class="shape" cx={f.cx} cy={f.cy} r="15" />
      <text x={f.cx} y={f.cy + 4}>{shortName(id, live.family) ?? f.label}</text>
    </g>
  {/each}
  {/if}
{/snippet}

<div class="wrap" bind:this={root} bind:clientWidth={w} bind:clientHeight={h} role="group" aria-label={tr`Controller mit Belegungen. Pfeiltasten wechseln das Bedienelement.`}>
  {#if wide}
    <svg class="full" viewBox="0 0 {W} {H}">
      {#each [['l', left], ['r', right]] as [side, list] (side)}
        {#each list as Callout[] as c, i (c.id)}
          {const value = $derived(summary(c.id))}
          {const x = $derived(side === 'l' ? LEFT_X - BOX_W : RIGHT_X)}
          {const sel = $derived(isSel(c.id))}
          {const on = $derived(c.live())}
          {const point = $derived(anchor(c))}
          {#if point}
            <path class={['lead', { sel, on }]} d={line(point, i, side as 'l' | 'r')} />
            <circle class={['anchor', { sel, on }]} cx={point.x} cy={point.y} r="2.5" />
          {/if}
          <g
            class={['callout', {
              sel,
              on,
              empty: !value || value.muted,
              blank: !value,
              inherited: value?.inherited,
            }]}
            role="button"
            data-callout={c.id}
            tabindex={focusId === c.id ? 0 : -1}
            aria-label={aria(c)}
            aria-pressed={sel}
            onclick={() => onselect(c.id)}
            onkeydown={(e) => key(e, c.id)}
          >
            <rect class="ring" x={x - 4} y={rowY(i) - 4} width={BOX_W + 8} height={BOX_H + 8} rx="11" />
            <rect class="box" {x} y={rowY(i)} width={BOX_W} height={BOX_H} rx="8" />
            <text class={['name', { end: side === 'l' }]} x={side === 'l' ? x + BOX_W - 10 : x + 10} y={rowY(i) + 16}>{nm(c)}</text>
            <text class={['value', { end: side === 'l' }]} x={side === 'l' ? x + BOX_W - 10 : x + 10} y={rowY(i) + 34}>{trim(valueText(value))}</text>
          </g>
        {/each}
      {/each}
      <g transform="translate({OX} {OY}) scale({S})">
        {@render controller()}
      </g>
    </svg>
  {:else}
    <div class="compact">
      <svg class="small" viewBox="0 0 440 290">
        {@render controller()}
      </svg>
      <div class="grid">
        {#each columns as list, col (col)}
          <div class="col">
            {#each list as c (c.id)}
              {const value = $derived(summary(c.id))}
              <button
                class={['item', {
                  sel: isSel(c.id),
                  on: c.live(),
                  empty: !value || value.muted,
                  blank: !value,
                  inherited: value?.inherited,
                }]}
                data-callout={c.id}
                tabindex={focusId === c.id ? 0 : -1}
                aria-label={aria(c)}
                aria-pressed={isSel(c.id)}
                onclick={() => onselect(c.id)}
                onkeydown={(e) => key(e, c.id)}
              >
                <span class="n">{nm(c)}</span>
                <span class="v">{valueText(value)}</span>
              </button>
            {/each}
          </div>
        {/each}
      </div>
    </div>
  {/if}
</div>

<style>
  :global(.drag-label) {
    position: fixed;
    pointer-events: none;
    z-index: 1000;
    background: var(--accent);
    color: var(--on-accent);
    padding: 6px 12px;
    font-size: var(--fs-12);
    border-radius: var(--r-md);
    box-shadow: var(--shadow-1);
  }
  .wrap :global([data-moving]) { opacity: 0.4; }
  .wrap :global([data-receiving]) { outline: 2px solid var(--accent); outline-offset: -2px; }
  .wrap :global([data-receiving] .box), .wrap :global([data-receiving] .shape) { fill: var(--accent-soft); stroke: var(--accent); }

  .wrap {
    width: 100%;
    height: 100%;
    min-height: 0;
    display: grid;
    place-items: center;
  }
  .full {
    width: 100%;
    height: 100%;
    max-width: 1280px;
  }
  .compact {
    width: 100%;
    height: 100%;
    min-height: 0;
    display: grid;
    grid-template-rows: auto minmax(0, 1fr);
    gap: var(--sp-3);
  }
  .small {
    width: 100%;
    max-width: 460px;
    max-height: clamp(90px, 22vh, 210px);
    justify-self: center;
  }
  .grid {
    overflow: auto;
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 6px var(--sp-3);
    align-content: start;
  }
  .col {
    display: grid;
    gap: 6px;
    align-content: start;
  }
  .item {
    display: grid;
    grid-template-columns: auto minmax(0, 1fr);
    align-items: baseline;
    gap: 8px;
    text-align: left;
    padding: 6px 10px;
    border: 1px solid var(--border);
    border-radius: var(--r-md);
    background: var(--surface-1);
    color: var(--text-1);
    font: inherit;
    cursor: pointer;
    min-width: 0;
  }
  .item .n {
    font-size: var(--fs-11);
    font-weight: var(--fw-semibold);
    color: var(--text-3);
  }
  .item .v {
    text-align: right;
    font-size: var(--fs-13);
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
  .item:hover {
    border-color: var(--accent);
  }
  .item:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 2px;
  }
  .item.sel {
    background: var(--accent-soft);
    border-color: var(--accent);
  }
  .item.blank {
    border-style: dashed;
    background: transparent;
  }
  .item.blank .v {
    opacity: 0;
    font-style: normal;
  }
  .item.blank:hover .v,
  .item.blank:focus-visible .v,
  .item.blank.sel .v {
    opacity: 1;
  }
  .item.on {
    background: color-mix(in srgb, var(--signal) 16%, var(--surface-1));
  }
  .item.empty .v,
  .item.inherited .v {
    color: var(--text-3);
    font-style: italic;
  }
  .body {
    fill: var(--surface-2);
    stroke: color-mix(in srgb, var(--text-3) 55%, var(--border-strong));
    stroke-width: 1.5;
  }
  .ctl {
    cursor: pointer;
  }
  .shape {
    fill: var(--surface-1);
    stroke: color-mix(in srgb, var(--text-3) 55%, var(--border-strong));
    stroke-width: 1;
    transition:
      fill var(--dur-fast) var(--ease-out),
      stroke var(--dur-fast) var(--ease-out);
  }
  .ctl:hover .shape {
    stroke: var(--accent);
  }
  .ctl.sel .shape {
    fill: var(--accent-soft);
    stroke: var(--accent);
    stroke-width: 1.5;
  }
  .ctl.on .shape {
    stroke: var(--signal);
    stroke-width: 3;
  }
  .fill {
    fill: var(--signal);
    opacity: 0.35;
    pointer-events: none;
  }
  .dot {
    fill: var(--signal);
    stroke: var(--surface-1);
    stroke-width: 2;
    pointer-events: none;
  }
  text {
    font-family: var(--font-ui);
    font-size: 13px;
    font-weight: 500;
    fill: var(--text-2);
    text-anchor: middle;
    pointer-events: none;
  }
  .ctl.sel text {
    fill: var(--accent-text);
  }
  .lead {
    fill: none;
    stroke: var(--border-strong);
    stroke-width: 1;
    opacity: 0.7;
    pointer-events: none;
  }
  .lead.sel {
    stroke: var(--accent);
    opacity: 1;
    stroke-width: 1.5;
  }
  .lead.on {
    stroke: var(--signal);
    opacity: 1;
  }
  .anchor {
    fill: var(--border-strong);
    pointer-events: none;
  }
  .anchor.sel {
    fill: var(--accent);
  }
  .anchor.on {
    fill: var(--signal);
  }
  .callout {
    cursor: pointer;
    outline: none;
  }
  .ring {
    fill: none;
    stroke: var(--accent);
    stroke-width: 2;
    opacity: 0;
  }
  .callout:focus-visible .ring,
  :global(html.padnav) .callout:focus .ring {
    opacity: 1;
  }
  .box {
    fill: var(--surface-1);
    stroke: var(--border);
  }
  .callout:hover .box {
    stroke: var(--text-3);
  }
  .callout.sel .box {
    fill: var(--accent-soft);
    stroke: var(--accent);
    stroke-width: 1.5;
  }
  .callout.blank .box {
    fill: transparent;
    stroke-dasharray: 3 3;
  }
  .callout.blank .value {
    opacity: 0;
    font-style: normal;
  }
  .callout.blank .name {
    transform: translateY(9px);
    transition: transform var(--dur-fast) var(--ease-out);
  }
  .callout.blank:hover .name,
  .callout.blank:focus-visible .name,
  .callout.blank.sel .name {
    transform: none;
  }
  .callout.blank:hover .value,
  .callout.blank:focus-visible .value,
  .callout.blank.sel .value {
    opacity: 1;
  }
  .callout.on .box {
    fill: color-mix(in srgb, var(--signal) 16%, var(--surface-1));
  }
  .callout text {
    text-anchor: start;
  }
  .callout text.end {
    text-anchor: end;
  }
  .callout .name {
    font-size: 13px;
    font-weight: 600;
    fill: var(--text-3);
  }
  .callout .value {
    font-size: 15px;
    font-weight: 500;
    fill: var(--text-1);
  }
  .callout.empty .value,
  .callout.inherited .value {
    fill: var(--text-3);
    font-style: italic;
    font-weight: 400;
  }
  .callout.sel .name {
    fill: var(--accent-text);
  }
</style>
