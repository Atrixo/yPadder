<script lang="ts">
  import { tr } from './i18n'
  import { pressIds, buttonName, controlName, type Activator } from './labels'
  import { family, live } from './live.svelte'
  import type { LayerView } from './tauri'

  const MAX = 8

  let {
    layers,
    selected,
    active,
    onselect,
    onadd,
    onupdate,
    ondelete,
    activators,
    onactivate,
    ondeactivate,
  }: {
    activators: (index: number) => Activator[]
    onactivate: (index: number, control: string, mode: string) => Promise<void>
    ondeactivate: (a: Activator, index: number) => Promise<void>
    layers: LayerView[]
    selected: number
    active: number | null
    onselect: (index: number) => void
    onadd: () => Promise<void>
    onupdate: (index: number, name: string, transparent: boolean) => Promise<void>
    ondelete: (index: number) => Promise<void>
  } = $props()

  let name = $state('')
  let pickControl = $state('button.left_shoulder')
  let pickMode = $state('hold')
  const current = $derived(layers[selected])
  const fam = $derived(family())
  const buttons = $derived(pressIds().filter((id) => id !== 'button.touchpad' || live.hasTouchpad || pickControl === id).map((id) => [id, controlName(id, fam)] as const))
  const short = (a: Activator) => buttonName(a.control, fam)

  $effect(() => {
    name = current?.name ?? ''
  })

  function color(i: number) {
    return `var(--layer-${(i % 6) + 1})`
  }

  function rename() {
    if (current && name.trim() && name !== current.name) void onupdate(selected, name, current.transparent)
  }
</script>

<div class="bar">
  <div class="chips">
    <span class="label">{tr`Ebene`}</span>
    {#each layers as l, i (i)}
      <button class={['lchip', { on: selected === i }]} style:--c={color(i)} onclick={() => onselect(i)}>
        <span class={['cdot', { live: active === i }]}></span>{l.name}
        {#if i > 0}
          {const acts = $derived(activators(i))}
          <span class="via">{acts.length ? acts.map(short).join(', ') : tr`ohne Taste`}</span>
        {/if}
      </button>
    {/each}
    {#if layers.length < MAX}
      <button class="add" onclick={onadd}>{tr`+ Ebene`}</button>
    {/if}
  </div>
  {#if current && selected > 0}
    <div class="edit">
      <input
        aria-label={tr`Name der Ebene`}
        bind:value={name}
        onblur={rename}
        onkeydown={(e) => e.key === 'Enter' && (e.currentTarget as HTMLInputElement).blur()}
      />
      <label class="opt" title={tr`Tasten ohne Belegung auf dieser Ebene verhalten sich wie auf der Basis`}>
        <input type="checkbox" checked={current.transparent} onchange={(e) => onupdate(selected, name, (e.currentTarget as HTMLInputElement).checked)} />
        {tr`Unbelegte Tasten aus der Basis`}
      </label>
      <button class="del" onclick={() => ondelete(selected)} title={tr`Ebene löschen`}>{tr`Löschen`}</button>
    </div>
    <div class="act">
      <span class="lbl">{tr`Aktiviert durch`}</span>
      {#each activators(selected) as a (JSON.stringify([a.control, a.layer, a.trigger, a.mode, a.slot, a.chord]))}
        <span class="tag">{a.label}<button aria-label={`${a.label} entfernen`} onclick={() => ondeactivate(a, selected)}>×</button></span>
      {:else}
        <span class="none">{tr`noch keine Taste`}</span>
      {/each}
      <span class="picker">
        <select aria-label={tr`Taste für den Ebenenwechsel`} bind:value={pickControl}>
          {#each buttons as [id, label] (id)}<option value={id}>{label}</option>{/each}
        </select>
        <select aria-label={tr`Art des Ebenenwechsels`} bind:value={pickMode}>
          <option value="hold">{tr`halten (solange gedrückt)`}</option>
          <option value="toggle">{tr`umschalten (an/aus)`}</option>
          <option value="switch">{tr`wechseln (bleibt)`}</option>
        </select>
        <button class={['btn small', { primary: !activators(selected).length }]} onclick={() => onactivate(selected, pickControl, pickMode)}>{tr`Festlegen`}</button>
      </span>
    </div>
  {/if}
</div>

<style>
  .bar {
    display: grid;
    grid-template-columns: minmax(0, 1fr);
    gap: var(--sp-2);
    padding: var(--sp-3) var(--sp-4);
    border-bottom: 1px solid var(--border);
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--sp-2);
  }
  .lchip {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    height: 26px;
    padding: 0 10px;
    border-radius: var(--r-full);
    border: 1px solid var(--border);
    background: transparent;
    color: var(--text-2);
    font: inherit;
    font-size: var(--fs-12);
    font-weight: var(--fw-medium);
    cursor: pointer;
    transition:
      background var(--dur-fast) var(--ease-out),
      border-color var(--dur-fast) var(--ease-out);
  }
  .lchip:hover {
    border-color: var(--border-strong);
    color: var(--text-1);
  }
  .lchip.on {
    border-color: transparent;
    background: color-mix(in srgb, var(--c) 18%, transparent);
    color: var(--text-1);
  }
  .cdot {
    width: 8px;
    height: 8px;
    border-radius: 50%;
    background: var(--c);
  }
  .cdot.live {
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--c) 35%, transparent);
    animation: pulse 1.4s var(--ease-out) infinite;
  }
  @keyframes pulse {
    50% {
      box-shadow: 0 0 0 5px color-mix(in srgb, var(--c) 10%, transparent);
    }
  }
  .add {
    height: 26px;
    padding: 0 10px;
    border-radius: var(--r-full);
    border: 1px dashed var(--border-strong);
    background: transparent;
    color: var(--text-3);
    font: inherit;
    font-size: var(--fs-12);
    cursor: pointer;
  }
  .add:hover {
    color: var(--text-1);
    border-color: var(--text-3);
  }
  .via {
    font-size: var(--fs-11);
    font-weight: var(--fw-regular);
    color: var(--text-3);
  }
  .act {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px 8px;
    font-size: var(--fs-12);
    color: var(--text-2);
  }
  .lbl {
    color: var(--text-3);
  }
  .tag {
    display: inline-flex;
    align-items: center;
    gap: 4px;
    height: 24px;
    padding: 0 4px 0 8px;
    border-radius: var(--r-full);
    background: var(--surface-3);
    color: var(--text-1);
  }
  .tag button {
    border: 0;
    background: transparent;
    color: var(--text-3);
    cursor: pointer;
    font-size: 14px;
  }
  .tag button:hover {
    color: var(--danger);
  }
  .none {
    color: var(--text-2);
  }
  .picker {
    display: inline-flex;
    flex-wrap: wrap;
    gap: 6px;
    margin-left: auto;
    min-width: 0;
  }
  .picker select {
    min-width: 0;
    max-width: 100%;
    height: 26px;
    border-radius: var(--r-sm);
    border: 1px solid var(--border-strong);
    background: var(--surface-1);
    color: var(--text-1);
    font: inherit;
    font-size: var(--fs-12);
    padding: 0 6px;
  }
  .edit {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--sp-3);
    font-size: var(--fs-12);
    color: var(--text-2);
  }
  .edit > input {
    height: 26px;
    width: 60px;
    min-width: 0;
    flex: 1 1 60px;
    max-width: 180px;
    border-radius: var(--r-sm);
    border: 1px solid var(--border-strong);
    background: var(--surface-1);
    color: var(--text-1);
    font: inherit;
    font-size: var(--fs-12);
    padding: 0 8px;
  }
  .opt {
    display: inline-flex;
    align-items: center;
    gap: 6px;
    cursor: pointer;
  }
  .opt input {
    accent-color: var(--accent);
  }
  .del {
    margin-left: auto;
    white-space: nowrap;
    border: 0;
    background: transparent;
    color: var(--text-3);
    font: inherit;
    font-size: var(--fs-12);
    cursor: pointer;
  }
  .del:hover {
    color: var(--danger);
  }
</style>
