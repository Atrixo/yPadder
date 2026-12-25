<script lang="ts">
  import { lang, tr } from './i18n'
  import { onMount } from 'svelte'
  import { buttonName } from './labels'
  import { family, startLive } from './live.svelte'
  import { inTauri, oskKey, oskText, oskToggle, onOskInput, type OskInput } from './tauri'

  type Kind = 'char' | 'key' | 'shift' | 'caps' | 'ctrl' | 'altgr' | 'space' | 'close' | 'layout'
  type Key = { label: string; kind: Kind; w?: number; base?: string; shift?: string; alt?: string; code?: string }

  const c = (base: string, shift?: string, alt?: string): Key => ({ label: base, kind: 'char', base, shift, alt })
  const k = (label: string, code: string, w = 1): Key => ({ label, kind: 'key', code, w })

  const LAYOUT = 'ypadder.osk.layout'
  function initialLayout(): 'de' | 'us' {
    const saved = localStorage.getItem(LAYOUT)
    if (saved === 'de' || saved === 'us') return saved
    return lang === 'de' ? 'de' : 'us'
  }
  let layout = $state(initialLayout())
  const DE: Key[][] = [
    [c('^', '°'), c('1', '!'), c('2', '"', '²'), c('3', '§', '³'), c('4', '$'), c('5', '%'), c('6', '&'), c('7', '/', '{'), c('8', '(', '['), c('9', ')', ']'), c('0', '=', '}'), c('ß', '?', '\\'), c('´', '`'), k('⌫', 'Backspace', 1.6)],
    [k('Tab', 'Tab', 1.4), c('q', 'Q', '@'), c('w'), c('e', 'E', '€'), c('r'), c('t'), c('z'), c('u'), c('i'), c('o'), c('p'), c('ü'), c('+', '*', '~'), k('Esc', 'Escape', 1.2)],
    [{ label: tr`⇪ Fest`, kind: 'caps', w: 1.7 }, c('a'), c('s'), c('d'), c('f'), c('g'), c('h'), c('j'), c('k'), c('l'), c('ö'), c('ä'), c('#', "'"), k('↵', 'Enter', 1.3)],
    [{ label: '⇧', kind: 'shift', w: 1.3 }, c('<', '>', '|'), c('y'), c('x'), c('c'), c('v'), c('b'), c('n'), c('m', 'M', 'µ'), c(',', ';'), c('.', ':'), c('-', '_'), k('↑', 'ArrowUp'), { label: 'AltGr', kind: 'altgr', w: 1.4 }],
    [{ label: tr`Schließen`, kind: 'close', w: 2 }, { label: tr`Strg`, kind: 'ctrl', w: 1.3 }, k(tr`Entf`, 'Delete', 1.2), { label: tr`Leertaste`, kind: 'space', w: 4.9 }, k('←', 'ArrowLeft'), k('↓', 'ArrowDown'), k('→', 'ArrowRight'), k(tr`Pos1`, 'Home', 1.2), k(tr`Ende`, 'End', 1.2)],
  ]

  const US: Key[][] = [
    [c('`', '~'), c('1', '!'), c('2', '@'), c('3', '#'), c('4', '$'), c('5', '%'), c('6', '^'), c('7', '&'), c('8', '*'), c('9', '('), c('0', ')'), c('-', '_'), c('=', '+'), k('⌫', 'Backspace', 1.6)],
    [k('Tab', 'Tab', 1.4), c('q'), c('w'), c('e'), c('r'), c('t'), c('y'), c('u'), c('i'), c('o'), c('p'), c('[','{'), c(']','}'), k('Esc', 'Escape', 1.2)],
    [{ label: tr`⇪ Fest`, kind: 'caps', w: 1.7 }, c('a'), c('s'), c('d'), c('f'), c('g'), c('h'), c('j'), c('k'), c('l'), c(';', ':'), c("'", '"'), c('\\','|'), k('↵', 'Enter', 1.3)],
    [{ label: '⇧', kind: 'shift', w: 1.8 }, c('z'), c('x'), c('c'), c('v'), c('b'), c('n'), c('m'), c(',', '<'), c('.', '>'), c('/', '?'), k('↑', 'ArrowUp')],
    DE[4],
  ]
  const ROWS = $derived.by(() => {
    const rows = layout === 'de' ? DE : US
    const switcher: Key = { label: layout === 'de' ? 'DE · QWERTZ' : 'US · QWERTY', kind: 'layout', w: 2.3 }
    return [...rows.slice(0,4), [...rows[4], switcher]]
  })

  let row = $state(2)
  let col = $state(1)
  let shift = $state<'off' | 'once' | 'lock'>('off')
  let altgr = $state(false)
  let ctrl = $state(false)
  const fam = $derived(family())
  const n = (id: string) => buttonName(id, fam)
  const help = $derived([
    [n('button.south'), tr`tippen`],
    [n('button.east'), tr`löschen`],
    [n('button.west'), tr`Leertaste`],
    [n('button.back'), tr`schließen`],
    [n('button.north'), tr`Umschalt`],
    [n('button.start'), 'Enter'],
    [`${n('button.left_shoulder')}/${n('button.right_shoulder')}`, 'Cursor'],
    ['L3', tr`oben/unten`],
    ['R-Stick', tr`Maus`],
    [n('trigger.right'), tr`Klick`],
  ])

  function codeOf(ch: string): string | null {
    if (layout === 'de') {
      const german: Record<string, string> = { z: 'KeyY', y: 'KeyZ', ä: 'Quote', ö: 'Semicolon', ü: 'BracketLeft', ß: 'Minus' }
      if (german[ch]) return german[ch]
    }
    if (/^[a-z]$/i.test(ch)) return `Key${ch.toUpperCase()}`
    if (/^[0-9]$/.test(ch)) return `Digit${ch}`
    return null
  }
  let flash = $state<string | null>(null)
  let allHelp = $state(false)
  let error = $state('')

  const width = (key: Key) => key.w ?? 1

  function centers(r: number) {
    let x = 0
    return ROWS[r].map((key) => {
      const center = x + width(key) / 2
      x += width(key)
      return center
    })
  }

  function label(key: Key) {
    if (key.kind !== 'char') return key.label
    if (altgr && key.alt) return key.alt
    if (shift !== 'off') return key.shift ?? key.base!.toUpperCase()
    return key.base!
  }

  async function run(f: () => Promise<unknown>) {
    error = ''
    try {
      await f()
    } catch {
      error = tr`Eingabe konnte nicht gesendet werden. Läuft das Zielprogramm als Administrator?`
    }
  }

  function blink(id: string) {
    flash = id
    setTimeout(() => flash === id && (flash = null), 140)
  }

  async function press(r: number, i: number) {
    const key = ROWS[r][i]
    row = r
    col = i
    blink(`${r}-${i}`)
    switch (key.kind) {
      case 'char': {
        const text = label(key)
        const code = ctrl ? codeOf(key.base!) : null
        if (code) await run(() => oskKey(code, shift !== 'off', true))
        else await run(() => oskText(text))
        if (shift === 'once') shift = 'off'
        altgr = false
        ctrl = false
        break
      }
      case 'key':
        await run(() => oskKey(key.code!, false, ctrl))
        ctrl = false
        break
      case 'caps':
        shift = shift === 'lock' ? 'off' : 'lock'
        break
      case 'ctrl':
        ctrl = !ctrl
        break
      case 'space':
        await run(() => oskText(' '))
        break
      case 'shift':
        shift = shift === 'off' ? 'once' : 'off'
        break
      case 'altgr':
        altgr = !altgr
        break
      case 'layout':
        layout = layout === 'de' ? 'us' : 'de'
        localStorage.setItem(LAYOUT, layout)
        shift = 'off'
        altgr = false
        ctrl = false
        break
      case 'close':
        await run(oskToggle)
        break
    }
  }

  function move(dir: string) {
    if (dir === 'left') col = (col - 1 + ROWS[row].length) % ROWS[row].length
    else if (dir === 'right') col = (col + 1) % ROWS[row].length
    else {
      const target = dir === 'up' ? (row - 1 + ROWS.length) % ROWS.length : (row + 1) % ROWS.length
      const x = centers(row)[col]
      const cs = centers(target)
      let best = 0
      cs.forEach((cx, i) => {
        if (Math.abs(cx - x) < Math.abs(cs[best] - x)) best = i
      })
      row = target
      col = best
    }
  }

  function handle(input: OskInput) {
    if (input.kind === 'move' && input.dir) move(input.dir)
    else if (input.kind === 'press') void press(row, col)
    else if (input.kind === 'backspace') void run(() => oskKey('Backspace', false, false))
    else if (input.kind === 'space') void run(() => oskText(' '))
    else if (input.kind === 'shift') shift = shift === 'off' ? 'once' : shift === 'once' ? 'lock' : 'off'
    else if (input.kind === 'enter') void run(() => oskKey('Enter', false, false))
    else if (input.kind === 'left') void run(() => oskKey('ArrowLeft', false, false))
    else if (input.kind === 'right') void run(() => oskKey('ArrowRight', false, false))
  }

  onMount(() => {
    document.documentElement.classList.add('osk-root')
    startLive()
    if (!inTauri) return
    const off = onOskInput(handle)
    return () => void off.then((f) => f())
  })
</script>

<div class="osk">
  <header data-tauri-drag-region>
    <span class="title" data-tauri-drag-region>{tr`Bildschirmtastatur`}</span>
    <span class="help" data-tauri-drag-region>
      {#each allHelp ? help : help.slice(0, 4) as [glyph, what] (what)}<span class="hk"><kbd>{glyph}</kbd>{what}</span>{/each}
    </span>
    <button class="more" tabindex="-1" aria-expanded={allHelp} title={allHelp ? tr`Weniger Kürzel zeigen` : tr`Alle Kürzel zeigen`} onmousedown={(e) => e.preventDefault()} onclick={() => (allHelp = !allHelp)}>{allHelp ? '–' : '?'}</button>
  </header>
  {#if error}<p class="err" role="alert">{error}</p>{/if}
  <div class="rows">
    {#each ROWS as keys, r (r)}
      <div class="row">
        {#each keys as key, i (i)}
          <button
            class="key"
            title={key.kind === 'layout' ? tr`Tastaturlayout wechseln` : undefined}
            class:layout={key.kind === 'layout'}
            class:sel={row === r && col === i}
            class:flash={flash === `${r}-${i}`}
            class:on={(key.kind === 'shift' && shift !== 'off') || (key.kind === 'caps' && shift === 'lock') || (key.kind === 'altgr' && altgr) || (key.kind === 'ctrl' && ctrl)}
            class:lock={(key.kind === 'shift' || key.kind === 'caps') && shift === 'lock'}
            class:special={key.kind !== 'char'}
            style:flex-grow={width(key)}
            tabindex="-1"
            onmousedown={(e) => e.preventDefault()}
            onclick={() => press(r, i)}>{label(key)}</button
          >
        {/each}
      </div>
    {/each}
  </div>
</div>

<style>
  :global(html.osk-root),
  :global(html.osk-root body) {
    background: var(--bg);
    overflow: hidden;
  }
  .osk {
    height: 100vh;
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 8px 10px 10px;
    background: var(--surface-1);
    border: 1px solid var(--border-strong);
    box-sizing: border-box;
    user-select: none;
  }
  header {
    display: flex;
    align-items: center;
    gap: 12px;
    font-size: var(--fs-14);
    color: var(--text-2);
    cursor: move;
  }
  .title {
    font-weight: var(--fw-semibold);
    color: var(--text-1);
  }
  .help {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-wrap: wrap;
    gap: 2px 12px;
  }
  .more {
    flex: none;
    width: 24px;
    height: 24px;
    border: 1px solid var(--border-strong);
    border-radius: 50%;
    background: transparent;
    color: var(--text-2);
    font: inherit;
    font-size: var(--fs-12);
    cursor: pointer;
  }
  .more:hover {
    color: var(--text-1);
    border-color: var(--text-3);
  }
  .hk {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    white-space: nowrap;
  }
  kbd {
    min-width: 20px;
    padding: 0 5px;
    border-radius: var(--r-sm);
    background: var(--surface-3);
    color: var(--text-1);
    font: inherit;
    font-weight: var(--fw-semibold);
    text-align: center;
  }
  .err {
    margin: 0;
    padding: 4px 8px;
    border-radius: var(--r-sm);
    background: var(--danger-soft, var(--surface-2));
    color: var(--danger);
    font-size: var(--fs-13);
  }
  .rows {
    flex: 1;
    min-height: 0;
    display: grid;
    grid-template-rows: repeat(5, 1fr);
    gap: 6px;
  }
  .row {
    display: flex;
    gap: 6px;
  }
  .key {
    flex-basis: 0;
    min-width: 0;
    border: 1px solid var(--border-strong);
    border-radius: var(--r-sm);
    background: var(--surface-2);
    color: var(--text-1);
    font: inherit;
    font-size: 18px;
    font-weight: var(--fw-medium);
    cursor: pointer;
    transition:
      background var(--dur-fast) var(--ease-out),
      transform var(--dur-fast) var(--ease-out);
  }
  .key.special {
    font-size: 15px;
    color: var(--text-2);
    background: var(--surface-3);
  }
  .key.layout { font-size: var(--fs-12); }
  .key:hover {
    border-color: var(--text-3);
  }
  .key.sel {
    border-color: var(--accent);
    box-shadow: 0 0 0 2px var(--accent);
    background: var(--accent-soft);
    color: var(--text-1);
  }
  .key.on {
    background: var(--accent);
    color: var(--on-accent);
  }
  .key.lock {
    box-shadow: inset 0 -3px 0 var(--on-accent);
  }
  .key.flash {
    transform: scale(0.94);
    background: var(--accent);
    color: var(--on-accent);
  }
</style>
