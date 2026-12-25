<script lang="ts">
  import { onMount, tick } from 'svelte'
  import { invoke } from '@tauri-apps/api/core'
  import { listen } from '@tauri-apps/api/event'
  import { tr } from './i18n'
  import RadialMenu from './RadialMenu.svelte'
  import type { MenuView } from './radial'
  import { inTauri, type Settings } from './tauri'

  interface Frame {
    position: Settings['overlayPosition']
    profile: string | null
    layer: number
    layerName: string | null
    menu: MenuView | null
    revision: number
  }

  let frame = $state.raw<Frame | null>(null)

  async function render(next: Frame) {
    if (frame && frame.revision > next.revision) return
    frame = next
    await tick()
    requestAnimationFrame(() => requestAnimationFrame(() => {
      if (frame?.revision === next.revision) void invoke('overlay_rendered', { revision: next.revision })
    }))
  }

  onMount(() => {
    if (!inTauri) return
    const listening = listen<Frame>('overlay', ({ payload }) => void render(payload))
    void listening.then(() => invoke('overlay_ready'))
    return () => { void listening.then((stop) => stop()) }
  })
</script>

{#if frame?.profile && frame.position !== 'off'}
  <div class="indicator" data-position={frame.position}>
    <span class="number">{frame.layer + 1}</span>
    <div>
      <strong>{frame.profile}</strong>
      <span>{frame.layerName || tr`Ebene ${frame.layer + 1}`}</span>
    </div>
  </div>
{/if}
{#if frame?.menu}
  <RadialMenu menu={frame.menu} />
{/if}

<style>
  :global(html.game-overlay), :global(html.game-overlay body), :global(html.game-overlay #app) {
    background: transparent;
    pointer-events: none;
    overflow: hidden;
  }
  .indicator {
    position: fixed;
    display: flex;
    align-items: center;
    max-width: min(340px, 42vw);
    padding: 10px 16px 10px 11px;
    gap: 12px;
    background: rgb(16 20 29 / 89%);
    color: #fff;
    border: 1px solid rgb(255 255 255 / 24%);
    border-radius: 14px;
    box-shadow: 0 3px 12px rgb(0 0 0 / 24%);
    line-height: 1.35;
  }
  [data-position^="top"] { top: 24px; }
  [data-position^="bottom"] { bottom: 24px; }
  [data-position$="Left"] { left: 24px; }
  [data-position$="Right"] { right: 24px; }
  .indicator div {
    display: grid;
    gap: 1px;
    min-width: 0;
    font-size: 12px;
    color: #c9d4e5;
  }
  .indicator strong, .indicator div span {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  strong {
    color: white;
    font-size: 14px;
    font-weight: 600;
  }
  .number {
    display: grid;
    place-items: center;
    flex: none;
    width: 32px;
    height: 32px;
    border-radius: 9px;
    color: #abf2dc;
    background: rgb(57 214 169 / 16%);
    font: 500 17px var(--font-mono);
  }
</style>
