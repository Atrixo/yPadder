<script lang="ts">
  import { tr } from './i18n'
  import { onDestroy, onMount, untrack } from 'svelte'
  import { trap } from './a11y'
  import AddMenu from './AddMenu.svelte'
  import { confirm, pending } from './confirm.svelte'
  import { REPEATS, TAP_MS, durationMs, formatDuration, stepLabel } from './macro'
  import type { MacroInput, MacroView, RepeatId } from './tauri'

  let {
    initial,
    target,
    onsave,
    ondelete,
    onclose,
  }: {
    initial: MacroView | null
    target: string | null
    onsave: (input: MacroInput) => Promise<void>
    ondelete: (() => Promise<boolean>) | null
    onclose: () => void
  } = $props()

  const MOUSE: [string, string][] = [
    ['tap:mouse:left', tr`Linksklick`],
    ['tap:mouse:right', tr`Rechtsklick`],
    ['tap:mouse:middle', tr`Mittelklick`],
    ['down:mouse:left', tr`Linke Maustaste drücken`],
    ['up:mouse:left', tr`Linke Maustaste loslassen`],
    ['wheel:up', tr`Mausrad hoch`],
    ['wheel:down', tr`Mausrad runter`],
  ]
  const ACTIONS: [string, string][] = [
    ['tap', tr`tippen`],
    ['down', tr`drücken`],
    ['up', tr`loslassen`],
  ]

  type Row = { uid: number; id: string }
  let uid = 0
  const row = (id: string): Row => ({ uid: ++uid, id })

  let name = $state(untrack(() => initial?.name ?? ''))
  let repeat = $state<RepeatId>(untrack(() => initial?.repeat ?? 'once'))
  let rows = $state<Row[]>(untrack(() => (initial?.steps ?? []).map((s) => row(s.id))))
  let mode = $state<'idle' | 'capture' | 'record'>('idle')
  let dragging = $state<number | null>(null)
  let over = $state<number | null>(null)
  let busy = $state(false)
  let error = $state('')
  let list = $state<HTMLElement>()

  const total = $derived(durationMs(rows.map((r) => r.id)))
  const start = untrack(() => JSON.stringify([name, repeat, rows.map((r) => r.id)]))
  const dirty = $derived(JSON.stringify([name, repeat, rows.map((r) => r.id)]) !== start)
  let playing = $state<number | null>(null)
  let playToken = 0

  async function requestClose() {
    if (dirty && !(await confirm(tr`Änderungen verwerfen?`, tr`Das Makro hat Änderungen, die noch nicht gespeichert sind.`, tr`Verwerfen`, tr`Weiter bearbeiten`))) return
    stopPlay()
    onclose()
  }

  function move(u: number, delta: number) {
    const i = rows.findIndex((r) => r.uid === u)
    const j = i + delta
    if (i < 0 || j < 0 || j >= rows.length) return
    const next = [...rows]
    ;[next[i], next[j]] = [next[j], next[i]]
    rows = next
    queueMicrotask(() => list?.querySelector<HTMLElement>(`[data-uid="${u}"]`)?.focus())
  }

  function stopPlay() {
    playToken++
    playing = null
  }

  async function play() {
    stop()
    const token = ++playToken
    for (const r of rows) {
      if (token !== playToken) return
      playing = r.uid
      const [kind, v] = r.id.split(':')
      const ms = kind === 'wait' ? Number(v) : kind === 'tap' ? TAP_MS : 0
      await new Promise((res) => setTimeout(res, Math.max(ms, 120)))
    }
    if (token === playToken) playing = null
  }

  let cleanup: (() => void) | null = null

  function stop() {
    cleanup?.()
    cleanup = null
    mode = 'idle'
  }

  function push(id: string) {
    rows = [...rows, row(id)]
    queueMicrotask(() => list?.scrollTo({ top: list.scrollHeight }))
  }

  function capture() {
    stop()
    mode = 'capture'
    const handler = (e: KeyboardEvent) => {
      e.preventDefault()
      e.stopPropagation()
      stop()
      push(`tap:key:${e.code}`)
    }
    window.addEventListener('keydown', handler, true)
    cleanup = () => window.removeEventListener('keydown', handler, true)
  }

  function record() {
    stop()
    mode = 'record'
    let last = 0
    const down = new Set<string>()
    const step = (e: KeyboardEvent, kind: 'down' | 'up') => {
      e.preventDefault()
      e.stopPropagation()
      if (e.repeat) return
      if (kind === 'down' && down.has(e.code)) return
      if (kind === 'up' && !down.has(e.code)) return
      if (kind === 'down') down.add(e.code)
      else down.delete(e.code)
      const now = performance.now()
      if (last) {
        const wait = Math.round((now - last) / 10) * 10
        if (wait > 0) push(`wait:${Math.min(wait, 60000)}`)
      }
      last = now
      push(`${kind}:key:${e.code}`)
    }
    const onDown = (e: KeyboardEvent) => step(e, 'down')
    const onUp = (e: KeyboardEvent) => step(e, 'up')
    window.addEventListener('keydown', onDown, true)
    window.addEventListener('keyup', onUp, true)
    cleanup = () => {
      window.removeEventListener('keydown', onDown, true)
      window.removeEventListener('keyup', onUp, true)
      for (const code of down) push(`up:key:${code}`)
    }
  }

  function remove(u: number) {
    rows = rows.filter((r) => r.uid !== u)
  }

  function setAction(r: Row, action: string) {
    const [, ...rest] = r.id.split(':')
    r.id = [action, ...rest].join(':')
  }

  function setWait(r: Row, value: string) {
    const ms = Math.max(0, Math.min(60000, Math.round(Number(value) || 0)))
    r.id = `wait:${ms}`
  }

  function drop(target: number) {
    if (dragging === null || dragging === target) return
    const from = rows.findIndex((r) => r.uid === dragging)
    const to = rows.findIndex((r) => r.uid === target)
    const next = [...rows]
    const [moved] = next.splice(from, 1)
    next.splice(to, 0, moved)
    rows = next
  }

  async function save() {
    stop()
    busy = true
    error = ''
    try {
      await onsave({ name, repeat, steps: rows.map((r) => r.id) })
      stopPlay()
      onclose()
    } catch (e) {
      error = String(e)
    } finally {
      busy = false
    }
  }

  async function remove_macro() {
    if (!ondelete) return
    busy = true
    try {
      if (await ondelete()) onclose()
    } catch (e) {
      error = String(e)
    } finally {
      busy = false
    }
  }

  function onKey(e: KeyboardEvent) {
    if (pending.current || document.querySelector('.pop')) return
    if (e.key === 'Escape' && mode === 'idle') void requestClose()
  }

  onMount(() => {
    window.addEventListener('keydown', onKey)
    return () => window.removeEventListener('keydown', onKey)
  })
  onDestroy(() => {
    stop()
    stopPlay()
  })
</script>

<div class="backdrop" role="presentation" onclick={(e) => e.target === e.currentTarget && !dirty && requestClose()}>
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="macro-title" {@attach trap}>
    <h2 id="macro-title">{initial ? tr`Makro bearbeiten` : target ? tr`Neues Makro für ${target}` : tr`Neues Makro`}{#if dirty}<span class="dirty" title={tr`Ungespeicherte Änderungen`}> •</span>{/if}</h2>
    <header>
      <input class="name" bind:value={name} placeholder={tr`Name des Makros`} aria-label={tr`Name des Makros`} data-autofocus />
      <span class="dur" title={tr`Gesamtdauer eines Durchlaufs`}>{formatDuration(total)}</span>
    </header>

    <div class="seg" role="radiogroup" aria-label={tr`Wiederholung`}>
      {#each REPEATS as [id, label, hint] (id)}
        <button role="radio" aria-checked={repeat === id} class={{ on: repeat === id }} title={hint} onclick={() => (repeat = id)}>{label}</button>
      {/each}
    </div>

    <div class="steps" role="listbox" aria-label={tr`Schritte`} bind:this={list}>
      {#each rows as r, i (r.uid)}
        {const [kind, ...rest] = $derived(r.id.split(':'))}
        <div
          class={['step', {
            play: playing === r.uid,
            drag: dragging === r.uid,
            over: over === r.uid && dragging !== r.uid,
          }]}
          data-uid={r.uid}
          tabindex="0"
          aria-label={`Schritt ${i + 1}: ${stepLabel(r.id)}. Alt+Pfeil hoch oder runter verschiebt ihn.`}
          onkeydown={(e) => {
            if (e.altKey && (e.key === 'ArrowUp' || e.key === 'ArrowDown')) {
              e.preventDefault()
              move(r.uid, e.key === 'ArrowUp' ? -1 : 1)
            } else if (e.key === 'Delete' && e.target === e.currentTarget) {
              e.preventDefault()
              remove(r.uid)
            }
          }}
          draggable="true"
          role="option"
          aria-selected="false"
          ondragstart={(e) => {
            dragging = r.uid
            e.dataTransfer?.setData('text/plain', String(r.uid))
          }}
          ondragover={(e) => {
            e.preventDefault()
            over = r.uid
          }}
          ondragleave={() => over === r.uid && (over = null)}
          ondrop={(e) => {
            e.preventDefault()
            drop(r.uid)
            over = null
          }}
          ondragend={() => {
            dragging = null
            over = null
          }}
        >
          <span class="grip" aria-hidden="true">⋮⋮</span>
          <span class="no">{i + 1}</span>
          {#if kind === 'wait'}
            <span class="kind wait">{tr`Warten`}</span>
            <input class="ms" type="number" min="0" max="60000" step="10" value={rest[0]} onchange={(e) => setWait(r, (e.currentTarget as HTMLInputElement).value)} />
            <span class="unit">ms</span>
          {:else if kind === 'down' || kind === 'up' || kind === 'tap'}
            <span class="kbd key">{stepLabel(`tap:${rest.join(':')}`).replace(/ tippen$/, '')}</span>
            <select value={kind} aria-label={tr`Aktion`} onchange={(e) => setAction(r, (e.currentTarget as HTMLSelectElement).value)}>
              {#each ACTIONS as [a, label] (a)}<option value={a}>{label}</option>{/each}
            </select>
          {:else}
            <span class="text">{stepLabel(r.id)}</span>
          {/if}
          <span class="moves">
            <button class="mv" aria-label={tr`Schritt nach oben`} title={tr`Nach oben (Alt+↑)`} disabled={i === 0} onclick={() => move(r.uid, -1)}>↑</button>
            <button class="mv" aria-label={tr`Schritt nach unten`} title={tr`Nach unten (Alt+↓)`} disabled={i === rows.length - 1} onclick={() => move(r.uid, 1)}>↓</button>
          </span>
          <button class="x" aria-label={tr`Schritt entfernen`} onclick={() => remove(r.uid)}>×</button>
        </div>
      {:else}
        <p class="empty">{tr`Noch keine Schritte. Nimm eine Folge auf oder füge Tasten und Wartezeiten einzeln hinzu.`}</p>
      {/each}
    </div>

    <div class="tools">
      {#if mode === 'record'}
        <button class="btn small rec" onclick={stop}><span class="dot"></span>{tr`Aufnahme stoppen`}</button>
        <span class="hint">{tr`Tippe die Folge auf der Tastatur – Pausen werden mitgemessen.`}</span>
      {:else if mode === 'capture'}
        <span class="hint">{tr`Drücke eine Taste …`}</span>
        <button class="btn small" onclick={stop}>{tr`Abbrechen`}</button>
      {:else}
        <button class="btn small" onclick={record}><span class="dot"></span>{tr`Aufnehmen`}</button>
        <button class="btn small" onclick={capture}>{tr`+ Taste`}</button>
        <button class="btn small" onclick={() => push('wait:100')}>{tr`+ Warten`}</button>
        <AddMenu label={tr`+ Maus`} ariaLabel={tr`Maus hinzufügen`} groups={[{ title: tr`Maus`, items: MOUSE }]} onpick={push} />
        {#if rows.length}
          {#if playing === null}
            <button class="btn small" title={tr`Zeigt den Ablauf an, ohne Tasten zu senden`} onclick={play}>{tr`▶ Testen`}</button>
          {:else}
            <button class="btn small" onclick={stopPlay}>{tr`■ Stopp`}</button>
          {/if}
          <button class="link" onclick={() => (rows = [])}>{tr`alle entfernen`}</button>
        {/if}
      {/if}
    </div>

    {#if error}<p class="error">{error}</p>{/if}

    <footer>
      {#if ondelete}<button class="link danger" onclick={remove_macro} disabled={busy}>{tr`Makro löschen`}</button>{/if}
      <span class="spacer"></span>
      <button class="btn small" onclick={requestClose}>{tr`Abbrechen`}</button>
      <button class="btn small primary" onclick={save} disabled={busy || mode !== 'idle' || !rows.length} title={rows.length ? undefined : tr`Füge zuerst mindestens einen Schritt hinzu`}>{tr`Speichern`}</button>
    </footer>
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 50;
    display: grid;
    place-items: center;
    padding: var(--sp-6);
    background: rgba(8, 9, 12, 0.55);
    backdrop-filter: blur(2px);
  }
  .dialog {
    width: min(560px, 100%);
    max-height: min(680px, 100%);
    display: flex;
    flex-direction: column;
    gap: var(--sp-3);
    padding: var(--sp-4);
    border-radius: var(--r-lg);
    background: var(--surface-1);
    border: 1px solid var(--border);
    box-shadow: 0 24px 64px rgba(0, 0, 0, 0.35);
  }
  h2 {
    margin: 0;
    font-size: var(--fs-16);
    font-weight: var(--fw-semibold);
  }
  .dirty {
    color: var(--accent-text);
  }
  .step.play {
    border-color: var(--signal);
    background: var(--signal-soft);
  }
  .step:focus-visible {
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }
  .moves {
    display: inline-flex;
    gap: 2px;
    margin-left: auto;
    opacity: 0.4;
  }
  .step:hover .moves,
  .step:focus-within .moves {
    opacity: 1;
  }
  .mv {
    width: 22px;
    height: 22px;
    border: 0;
    border-radius: var(--r-sm);
    background: transparent;
    color: var(--text-2);
    cursor: pointer;
  }
  .mv:hover:not(:disabled) {
    background: var(--surface-3);
    color: var(--text-1);
  }
  .mv:disabled {
    opacity: 0.3;
    cursor: default;
  }
  header {
    display: flex;
    align-items: center;
    gap: var(--sp-3);
  }
  .name {
    flex: 1;
    min-width: 0;
    height: 34px;
    border: 1px solid var(--border-strong);
    border-radius: var(--r-sm);
    background: var(--surface-1);
    color: var(--text-1);
    font: inherit;
    font-size: var(--fs-14);
    font-weight: var(--fw-semibold);
    padding: 0 10px;
  }
  .dur {
    font-size: var(--fs-12);
    color: var(--text-3);
    font-variant-numeric: tabular-nums;
    white-space: nowrap;
  }
  .seg {
    display: grid;
    grid-auto-flow: column;
    grid-auto-columns: 1fr;
    padding: 3px;
    gap: 3px;
    border-radius: var(--r-md);
    background: var(--surface-3);
  }
  .seg button {
    height: 28px;
    border: 0;
    border-radius: calc(var(--r-md) - 3px);
    background: transparent;
    color: var(--text-2);
    font: inherit;
    font-size: var(--fs-12);
    font-weight: var(--fw-medium);
    cursor: pointer;
  }
  .seg button.on {
    background: var(--surface-1);
    color: var(--text-1);
    box-shadow: var(--shadow-1);
  }
  .steps {
    flex: 1;
    min-height: 120px;
    overflow: auto;
    display: grid;
    align-content: start;
    gap: 4px;
    padding: 6px;
    border: 1px solid var(--border);
    border-radius: var(--r-md);
    background: var(--surface-2);
  }
  .step {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 34px;
    padding: 0 8px;
    border-radius: var(--r-sm);
    background: var(--surface-1);
    border: 1px solid var(--border);
    font-size: var(--fs-13);
    cursor: grab;
  }
  .step.drag {
    opacity: 0.4;
  }
  .step.over {
    border-color: var(--accent);
    box-shadow: 0 -2px 0 var(--accent);
  }
  .grip {
    color: var(--text-3);
    letter-spacing: -3px;
    font-size: 12px;
  }
  .no {
    width: 20px;
    color: var(--text-3);
    font-size: var(--fs-11);
    font-variant-numeric: tabular-nums;
  }
  .kind.wait {
    color: var(--text-2);
  }
  .ms {
    width: 76px;
    height: 24px;
    border: 1px solid var(--border-strong);
    border-radius: var(--r-sm);
    background: var(--surface-1);
    color: var(--text-1);
    font: inherit;
    font-size: var(--fs-12);
    padding: 0 6px;
  }
  .unit {
    color: var(--text-3);
    font-size: var(--fs-12);
  }
  .key {
    font-size: var(--fs-12);
  }
  .text {
    color: var(--text-1);
  }
  .step select {
    height: 24px;
    border: 1px solid var(--border-strong);
    border-radius: var(--r-sm);
    background: var(--surface-1);
    color: var(--text-1);
    font: inherit;
    font-size: var(--fs-12);
    padding: 0 6px;
  }
  .x {
    border: 0;
    background: transparent;
    color: var(--text-3);
    font-size: 16px;
    cursor: pointer;
  }
  .x:hover {
    color: var(--danger);
  }
  .empty {
    margin: 0;
    padding: var(--sp-4);
    text-align: center;
    color: var(--text-3);
    font-size: var(--fs-13);
  }
  .tools {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
  }
  .hint {
    font-size: var(--fs-12);
    color: var(--accent-text);
  }
  .dot {
    display: inline-block;
    width: 8px;
    height: 8px;
    margin-right: 6px;
    border-radius: 50%;
    background: var(--danger);
  }
  .rec {
    border-color: var(--danger);
  }
  .rec .dot {
    animation: blink 1s steps(2, start) infinite;
  }
  @keyframes blink {
    to {
      visibility: hidden;
    }
  }
  footer {
    display: flex;
    align-items: center;
    gap: 8px;
  }
  .spacer {
    flex: 1;
  }
  .primary {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--on-accent);
  }
  .primary:disabled {
    opacity: 0.5;
  }
  .link {
    border: 0;
    background: transparent;
    color: var(--accent-text);
    font: inherit;
    font-size: var(--fs-12);
    cursor: pointer;
  }
  .danger {
    color: var(--danger);
  }
  .error {
    margin: 0;
    color: var(--danger);
    font-size: var(--fs-12);
  }
</style>
