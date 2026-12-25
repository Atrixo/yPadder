<script lang="ts">
  import { tr } from './i18n'
  import Icon from './Icon.svelte'

  type Item = [string, string] | [string, string, string]
  type Group = { title: string; items: Item[]; collapsed?: boolean }

  let {
    groups,
    onpick,
    label = tr`+ Mehr`,
    ariaLabel,
    icon,
    primary = false,
  }: { groups: Group[]; onpick: (id: string) => void; label?: string; ariaLabel?: string; icon?: 'dots'; primary?: boolean } = $props()

  let query = $state('')
  let expanded = $state<Record<string, boolean>>({})
  let search = $state<HTMLInputElement>()
  const total = $derived(groups.reduce((n, g) => n + g.items.length, 0))
  const searchable = $derived(total > 10)
  const uid = Math.random().toString(36).slice(2, 8)
  const shown = $derived.by(() => {
    const q = query.trim().toLowerCase()
    return groups
      .map((g) => ({
        ...g,
        open: !!q || !g.collapsed || !!expanded[g.title],
        items: q ? g.items.filter(([, t]) => t.toLowerCase().includes(q) || g.title.toLowerCase().includes(q)) : g.items,
      }))
      .filter((g) => g.items.length)
  })

  let open = $state(false)
  let root = $state<HTMLElement>()
  let pop = $state<HTMLElement>()
  let trigger = $state<HTMLButtonElement>()
  let place = $state({ top: 0, left: 0, maxHeight: 340 })

  const WIDTH = 260
  const GAP = 4
  const MARGIN = 8

  function position() {
    if (!trigger) return
    const r = trigger.getBoundingClientRect()
    const below = window.innerHeight - r.bottom - GAP - MARGIN
    const above = r.top - GAP - MARGIN
    const wanted = Math.min(340, pop?.scrollHeight ?? 340)
    const up = below < Math.min(wanted, 320) && above > below
    const maxHeight = Math.max(120, Math.min(340, up ? above : below))
    const height = Math.min(wanted, maxHeight)
    const left = Math.min(Math.max(MARGIN, r.right - WIDTH), window.innerWidth - WIDTH - MARGIN)
    place = { top: up ? r.top - GAP - height : r.bottom + GAP, left, maxHeight }
  }

  function items() {
    return [...(pop?.querySelectorAll<HTMLElement>('.it, .gt.fold') ?? [])]
  }

  $effect(() => {
    if (!open) return
    const onScroll = (e: Event) => {
      if (pop && e.target instanceof Node && pop.contains(e.target)) return
      position()
    }
    document.addEventListener('scroll', onScroll, true)
    return () => document.removeEventListener('scroll', onScroll, true)
  })

  function toggle() {
    open = !open
    if (open) {
      query = ''
      expanded = {}
      position()
      queueMicrotask(() => {
        position()
        if (search) search.focus()
        else items()[0]?.focus()
      })
    }
  }

  function close(refocus = true) {
    open = false
    if (refocus) trigger?.focus()
  }

  function pick(id: string) {
    close()
    onpick(id)
  }

  function nav(e: KeyboardEvent) {
    const list = items()
    const i = list.indexOf(document.activeElement as HTMLElement)
    if (e.target === search) {
      if (e.key === 'ArrowDown' || (e.key === 'Enter' && list.length)) {
        e.preventDefault()
        if (e.key === 'Enter' && query.trim()) list.find((el) => el.classList.contains('it'))?.click()
        else list[0]?.focus()
      } else if (e.key === 'Tab') close(false)
      return
    }
    if (search && e.key.length === 1 && !e.ctrlKey && !e.altKey && !e.metaKey && e.key !== ' ') {
      e.preventDefault()
      query += e.key
      search.focus()
      return
    }
    let next = -1
    if (e.key === 'ArrowDown') next = (i + 1) % list.length
    else if (e.key === 'ArrowUp') {
      if (i <= 0 && search) {
        e.preventDefault()
        search.focus()
        return
      }
      next = (i - 1 + list.length) % list.length
    }
    else if (e.key === 'Home') next = 0
    else if (e.key === 'End') next = list.length - 1
    else if (e.key === 'Tab') {
      close(false)
      return
    } else return
    e.preventDefault()
    list[next]?.focus()
  }

  function outside(e: MouseEvent) {
    if (open && root && !root.contains(e.target as Node)) open = false
  }

  function onKey(e: KeyboardEvent) {
    if (open && e.key === 'Escape') {
      e.stopPropagation()
      close()
    }
  }
</script>

<svelte:window onclick={outside} onkeydown={onKey} onresize={() => open && close(false)} />

<div class="menu" bind:this={root}>
  <button class="btn small trigger" class:iconic={!!icon} class:primary bind:this={trigger} aria-haspopup="menu" aria-expanded={open} aria-label={ariaLabel} onclick={toggle}
    >{#if icon}<Icon name={icon} size={16} />{:else}{label} <span class="caret" aria-hidden="true">▾</span>{/if}</button
  >
  {#if open}
    <div
      class="pop"
      role="presentation"
      bind:this={pop}
      onkeydown={nav}
      style:top={`${place.top}px`}
      style:left={`${place.left}px`}
      style:width={`${WIDTH}px`}
      style:max-height={`${place.maxHeight}px`}
    >
      {#if searchable}
        <label class="search">
          <Icon name="search" size={14} />
          <input bind:this={search} bind:value={query} placeholder={tr`Tippen zum Filtern`} aria-label={tr`Einträge filtern`} />
        </label>
      {/if}
      <div role="menu" tabindex="-1" aria-label={ariaLabel ?? label}>
        {#each shown as g (g.title)}
          <div role="group" aria-labelledby={`${uid}-${g.title}`}>
            {#if g.collapsed && !query.trim()}
              <button
                class="gt fold"
                id={`${uid}-${g.title}`}
                tabindex="-1"
                aria-expanded={g.open}
                onclick={(e) => {
                  e.stopPropagation()
                  expanded[g.title] = !expanded[g.title]
                }}><span aria-hidden="true">{g.open ? '▾' : '▸'}</span> {g.title} <small>{g.items.length}</small></button
              >
            {:else}
              <div class="gt" id={`${uid}-${g.title}`}>{g.title}</div>
            {/if}
            {#if g.open}
              {#each g.items as [id, text, note] (id)}
                <button class="it" role="menuitem" tabindex="-1" onclick={() => pick(id)}><span>{text}</span>{#if note}<small>{note}</small>{/if}</button>
              {/each}
            {/if}
          </div>
        {:else}
          <p class="none">{tr`Nichts gefunden`}</p>
        {/each}
      </div>
    </div>
  {/if}
</div>

<style>
  .menu {
    position: relative;
  }
  .trigger.primary .caret {
    color: inherit;
  }
  .caret {
    font-size: 9px;
    color: var(--text-3);
    margin-left: 2px;
  }
  .pop {
    position: fixed;
    z-index: 60;
    overflow: auto;
    padding: 6px;
    border-radius: var(--r-md);
    background: var(--surface-1);
    border: 1px solid var(--border-strong);
    box-shadow: 0 12px 32px rgba(0, 0, 0, 0.3);
    display: grid;
  }
  .pop [role='menu'],
  .pop [role='group'] {
    display: grid;
  }
  .search {
    position: sticky;
    top: -6px;
    z-index: 1;
    display: flex;
    align-items: center;
    gap: 6px;
    margin: -6px -6px 4px;
    padding: 8px 10px;
    background: var(--surface-1);
    border-bottom: 1px solid var(--border);
    color: var(--text-3);
  }
  .search input {
    flex: 1;
    min-width: 0;
    border: 0;
    background: transparent;
    color: var(--text-1);
    font: inherit;
    font-size: var(--fs-13);
    outline: none;
  }
  .none {
    margin: 0;
    padding: 8px;
    font-size: var(--fs-12);
    color: var(--text-3);
  }
  .iconic {
    padding-inline: 8px;
  }
  .gt.fold {
    display: flex;
    align-items: center;
    gap: 6px;
    width: 100%;
    border: 0;
    border-radius: var(--r-sm);
    background: transparent;
    font-family: inherit;
    text-align: left;
    cursor: pointer;
  }
  .gt.fold:hover,
  .gt.fold:focus-visible {
    background: var(--surface-2);
    color: var(--text-1);
    outline: none;
  }
  .gt small {
    margin-left: auto;
    font-weight: var(--fw-regular);
  }
  .gt {
    padding: 8px 8px 4px;
    font-size: var(--fs-11);
    font-weight: var(--fw-semibold);
    color: var(--text-3);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }
  .it {
    display: flex;
    align-items: baseline;
    justify-content: space-between;
    gap: 12px;
    text-align: left;
    border: 0;
    border-radius: var(--r-sm);
    background: transparent;
    color: var(--text-1);
    font: inherit;
    font-size: var(--fs-13);
    padding: 6px 8px;
    cursor: pointer;
  }
  .it small {
    flex: none;
    font-size: var(--fs-11);
    color: var(--text-3);
  }
  .it:hover,
  .it:focus-visible {
    background: var(--accent-soft);
    color: var(--accent-text);
    outline: none;
  }
</style>
