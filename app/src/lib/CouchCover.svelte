<script lang="ts">
  import { onMount } from 'svelte'
  import { api } from './api'
  import type { SteamGame } from './tauri'

  let { name, game }: { name: string; game?: SteamGame } = $props()
  let cover = $state<string | null>(null)
  let root: HTMLDivElement
  const hue = $derived([251, 198, 332, 168, 29, 223][Array.from(name).reduce((n, c) => n + c.charCodeAt(0), 0) % 6])
  const initials = $derived(name.split(/[\s._-]+/).filter(Boolean).slice(0, 2).map((w) => Array.from(w)[0]).join('').toUpperCase())

  onMount(() => {
    if (!game || (!game.cover && !game.icon)) return
    const entry = game
    let visible = false
    let version = 0
    const observer = new IntersectionObserver(([event]) => {
      if (event.isIntersecting === visible) return
      visible = event.isIntersecting
      const request = ++version
      if (!visible) {
        cover = null
        return
      }
      void api.steamImage(entry.appId, entry.cover ? 'cover' : 'icon')
        .then((image) => { if (version === request) cover = image })
        .catch(() => {})
    }, { rootMargin: '220px' })
    observer.observe(root)
    return () => {
      observer.disconnect()
      version++
    }
  })
</script>

<div class="art" bind:this={root} style:--h={hue} aria-hidden="true">
  <svg viewBox="0 0 300 210" preserveAspectRatio="xMidYMid slice" fill="none" stroke="white">
    {#each Array(13) as _, i}
      <path d="M-50 {18 + i * 12} Q100 {220 + i * 3} 184 {86 + i * 8} T350 {60 + i * 10}" />
    {/each}
  </svg>
  {#if cover}
    <img src={cover} class={{ icon: !game?.cover }} alt="" onerror={() => (cover = null)} />
  {:else}
    <span>{initials}</span>
  {/if}
</div>

<style>
  .art {
    position: relative; display: grid; place-items: center; isolation: isolate;
    overflow: hidden; width: 100%; height: 100%; container-type: inline-size;
    background:
      radial-gradient(ellipse at 86% 20%, hsl(calc(var(--h) + 32) 85% 72% / .78), transparent 62%),
      linear-gradient(150deg, hsl(var(--h) 65% 49%), hsl(calc(var(--h) - 25) 60% 21%));
  }
  span { font-size: 30cqw; font-weight: 780; letter-spacing: -.08em; color: white; text-shadow: 0 4px 20px #0003; }
  svg, img { position: absolute; width: 100%; height: 100%; }
  svg { opacity: .21; z-index: -1; }
  img { object-fit: cover; }
  img.icon { width: 42%; height: 42%; object-fit: contain; }
</style>
