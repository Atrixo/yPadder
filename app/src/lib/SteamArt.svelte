<script lang="ts">
  import { onMount } from 'svelte'
  import { api } from './api'
  import type { SteamGame } from './tauri'

  let { game }: { game: SteamGame } = $props()
  let target: HTMLDivElement
  let cover = $state<string | null>(null)
  let icon = $state<string | null>(null)

  onMount(() => {
    if (!game.cover && !game.icon) return
    let disposed = false
    const observer = new IntersectionObserver(([entry]) => {
      if (!entry.isIntersecting) return
      observer.disconnect()
      if (game.cover) void api.steamImage(game.appId, 'cover').then((url) => {
        if (!disposed) cover = url
      }).catch(() => {})
      if (game.icon) void api.steamImage(game.appId, 'icon').then((url) => {
        if (!disposed) icon = url
      }).catch(() => {})
    }, { rootMargin: '120px' })
    observer.observe(target)
    return () => { disposed = true; observer.disconnect() }
  })
</script>

<div class="art" bind:this={target} aria-hidden="true">
  {#if cover}
    <img class="cover" src={cover} alt="" onerror={() => (cover = null)} />
  {:else}
    <span>{game.name.slice(0, 2).toUpperCase()}</span>
  {/if}
  {#if icon}
    <img class="game-icon" src={icon} alt="" onerror={() => (icon = null)} />
  {/if}
</div>

<style>
  .art {
    position: relative;
    display: grid;
    place-items: center;
    aspect-ratio: 2 / 3;
    background: linear-gradient(140deg, var(--accent-soft), var(--surface-3));
  }
  span { font-size: 40px; font-weight: 600; color: var(--accent-text); }
  .cover { position: absolute; width: 100%; height: 100%; object-fit: cover; }
  .game-icon {
    position: absolute;
    bottom: 8px;
    left: 8px;
    width: 30px;
    height: 30px;
    border-radius: var(--r-sm);
    border: 2px solid var(--surface-1);
    background: var(--surface-1);
  }
</style>
