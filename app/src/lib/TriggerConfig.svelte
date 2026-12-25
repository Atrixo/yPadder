<script lang="ts">
  import { tr } from './i18n'
  import { buttonName, controlName, pressIds } from './labels'
  import { family, live } from './live.svelte'
  import type { BindingView, TriggerOptions } from './tauri'

  let { binding, onchange }: {
    binding: BindingView
    onchange: (options: TriggerOptions) => void
  } = $props()

  const fam = $derived(family())
  const options = $derived(binding.options ?? {})
  const prefix = $derived(options.prefix ?? [])
  const buttons = $derived(pressIds().filter((id) => id.startsWith('button.') && (id !== 'button.touchpad' || live.hasTouchpad || prefix.includes(id))))
  const axis = $derived(binding.trigger === 'axis')
  const limit = $derived(axis ? 100 : 30000)

  function setNumber(e: Event, field: 'min' | 'max' | 'gap') {
    const input = e.currentTarget as HTMLInputElement
    if (!input.validity.valid || !Number.isInteger(input.valueAsNumber)) {
      input.value = String(options[field])
      return
    }
    onchange({ [field]: input.valueAsNumber })
  }
</script>

{#if binding.trigger === 'duration' || axis}
  <div class="range">
    <label>{tr`ab`}
      <input type="number" min="0" max={(options.max ?? limit) - 1} value={options.min} aria-label={tr`Untergrenze`} onchange={(e) => setNumber(e, 'min')} />
    </label>
    <label>{tr`bis`}
      <input type="number" min={(options.min ?? 0) + 1} max={limit} value={options.max} aria-label={tr`Obergrenze`} onchange={(e) => setNumber(e, 'max')} />
    </label>
    {axis ? '%' : 'ms'}
  </div>
  <small>{axis ? tr`Die Obergrenze gehört zum nächsten Bereich. 100 % zählt mit.` : tr`Beim Loslassen zählt die Dauer bis knapp vor die Obergrenze.`}</small>
{:else if binding.trigger === 'sequence'}
  <div class="sequence">
    {#each prefix as id, i}
      <label>
        <span>{i + 1}.</span>
        <select value={id} aria-label={tr`Taste ${i + 1} der Folge`} onchange={(e) => onchange({ prefix: prefix.map((b, j) => i === j ? e.currentTarget.value : b) })}>
          {#each buttons as button}<option value={button}>{controlName(button, fam)}</option>{/each}
        </select>
        {#if prefix.length > 1}
          <button type="button" aria-label={tr`Taste ${i + 1} entfernen`} onclick={() => onchange({ prefix: prefix.filter((_, j) => j !== i) })}>×</button>
        {/if}
      </label>
    {/each}
    <div class="tail">
      {#if prefix.length < 3}
        <button type="button" onclick={() => onchange({ prefix: [...prefix, 'button.west'] })}>{tr`+ Zwischenschritt`}</button>
      {/if}
      <b>→ {buttonName(binding.control, fam)}</b>
    </div>
    <label>{tr`Max. Abstand`}
      <input type="number" min="50" max="5000" value={options.gap} aria-label={tr`Maximaler Tastenabstand in Millisekunden`} onchange={(e) => setNumber(e, 'gap')} /> ms
    </label>
    <small>{tr`Andere Belegungen dieser Tasten bleiben aktiv.`}</small>
  </div>
{/if}

<style>
  .range, label, .tail { display: flex; align-items: center; gap: 5px; font-size: var(--fs-12); }
  .range, .tail { flex-wrap: wrap; }
  .sequence { display: grid; gap: 6px; min-width: 0; }
  input, select {
    border: 1px solid var(--border-strong);
    background: var(--surface-1);
    color: var(--text-1);
    border-radius: var(--r-sm);
    font: inherit;
    min-width: 0;
    height: 26px;
    padding: 0 4px;
  }
  input { width: 68px; }
  select { flex: 1; }
  button { border: 0; background: transparent; padding: 2px 4px; cursor: pointer; color: var(--accent-text); font-size: var(--fs-12); }
  small { font-size: var(--fs-11); color: var(--text-2); }
</style>
