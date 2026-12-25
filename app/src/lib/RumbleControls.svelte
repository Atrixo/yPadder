<script lang="ts">
  import { tr } from './i18n'

  let { id, supported, onchange }: {
    id: string
    supported?: boolean
    onchange: (next: string) => Promise<void>
  } = $props()

  const strength = $derived(Number(id.split(':')[2]))
  const duration = $derived(Number(id.split(':')[3]))

  async function change(input: HTMLInputElement, strengthField: boolean) {
    const next = input.valueAsNumber
    if (input.validity.valid && Number.isInteger(next)) {
      await onchange(`action:rumble:${strengthField ? next : strength}:${strengthField ? duration : next}`)
    }
    input.value = String(strengthField ? strength : duration)
  }
</script>

<div class="vibration">
  <label>
    {tr`Stärke`}
    <span><input type="number" aria-label={tr`Vibrationsstärke in Prozent`} value={strength} min="1" max="100" step="1" required onchange={(e) => change(e.currentTarget, true)} /> %</span>
  </label>
  <label>
    {tr`Dauer`}
    <span><input type="number" aria-label={tr`Vibrationsdauer in Millisekunden`} value={duration} min="20" max="2000" step="1" required onchange={(e) => change(e.currentTarget, false)} /> ms</span>
  </label>
</div>
{#if supported === false}
  <small>{tr`Der aktive Controller unterstützt keine Vibration.`}</small>
{/if}

<style>
  .vibration {
    display: grid;
    grid-template-columns: repeat(auto-fit, minmax(94px, 1fr));
    gap: 6px;
  }
  label, small {
    font-size: var(--fs-12);
    color: var(--text-2);
  }
  span {
    display: flex;
    align-items: center;
    gap: 5px;
  }
  input {
    width: 68px;
    padding: 4px 5px;
    background: var(--surface-1);
    color: var(--text-1);
    border: 1px solid var(--border-strong);
    border-radius: var(--r-sm);
    font: var(--fs-12) var(--font-mono);
  }
  input:invalid { border-color: var(--danger); }
</style>
