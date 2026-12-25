<script lang="ts">
  import { tr } from './i18n'
  import Conflicts from './Conflicts.svelte'
  import DiagnosisSummary from './DiagnosisSummary.svelte'
  import DeviceDetails from './DeviceDetails.svelte'
  import InputTester from './InputTester.svelte'
  import { badgeName, controlName, pressIds } from './labels'
  import { live } from './live.svelte'
  import { snake, type ProfileView } from './tauri'

  let { profile, blockedExe, elevated, locked }: { locked: boolean; profile: ProfileView | null; blockedExe: string | null; elevated: boolean } = $props()
  const tabs = [tr`Übersicht`, tr`Eingabetest`, tr`Konflikte`]
  let selected = $state(0)

  const buttons = $derived([...pressIds(profile).filter((id) => id.startsWith('button.')), 'button.guide'])
  const pressed = $derived(new Set(live.buttons.map((b) => `button.${snake(b)}`)))
  const axes = $derived([
    [`${tr`Linker Stick`} X`, live.leftStick[0]],
    [`${tr`Linker Stick`} Y`, live.leftStick[1]],
    [`${tr`Rechter Stick`} X`, live.rightStick[0]],
    [`${tr`Rechter Stick`} Y`, live.rightStick[1]],
    [controlName('trigger.left', live.family), live.leftTrigger],
    [controlName('trigger.right', live.family), live.rightTrigger],
  ] as const)
</script>

<section aria-label={tr`Diagnose`}>
  <div class="tabs" role="tablist" aria-label={tr`Diagnose`}>
    {#each tabs as name, index}
      <button role="tab" aria-selected={selected === index} onclick={() => (selected = index)}>{name}</button>
    {/each}
  </div>
  {#if live.calibrating}<p>{tr`Kalibrierung läuft – Ausgabe und Navigation mit dem Controller pausieren.`}</p>{/if}
  {#if selected === 1}
    <InputTester />
  {:else if selected === 2}
    <Conflicts {profile} {blockedExe} {elevated} />
  {:else}
  <DiagnosisSummary {profile} {locked} onconflicts={() => (selected = 2)} />
  <h3>{tr`Rohwerte vor der Belegung`}</h3>
  {#if live.device}
    <dl class="axes">
      {#each axes as [label, value] (label)}
        <div><dt>{label}</dt><dd>{value.toFixed(3)}</dd></div>
      {/each}
      {#if live.hasGyro}
        {#each live.gyro as value, i}
          <div><dt>Gyro {'XYZ'[i]}</dt><dd>{value.toFixed(2)}</dd></div>
        {/each}
      {/if}
      {#if live.hasTouchpad}
        {#each live.touch as [down, x, y], i}
          <div><dt>Touch {i + 1}</dt><dd>{down ? `${x.toFixed(2)}, ${y.toFixed(2)}` : '–'}</dd></div>
        {/each}
      {/if}
    </dl>
    <dl class="buttons">
      {#each buttons as id (id)}
        <div class={{ on: pressed.has(id) }} title={controlName(id, live.family)}>
          <dt>{id === 'button.guide' ? 'Guide' : badgeName(id, live.family)}</dt>
          <dd>{pressed.has(id) ? 1 : 0}</dd>
        </div>
      {/each}
    </dl>
  {:else}
    <p>{tr`Kein Controller verbunden`}</p>
  {/if}
  <h3>{tr`Ausgabefehler`}</h3>
  <p class={{ error: live.outputError }}>{live.outputError ?? tr`Keine`}</p>
  <DeviceDetails {profile} />
  {/if}
</section>

<style>
  section {
    display: grid;
    container-type: inline-size;
    gap: var(--sp-2);
    font-size: var(--fs-13);
    overflow-wrap: anywhere;
  }
  h3, dl, dd, p {
    margin: 0;
  }
  h3 {
    margin-top: var(--sp-2);
    font-size: var(--fs-14);
  }
  dl {
    display: grid;
    gap: var(--sp-1);
    grid-template-columns: repeat(auto-fit, minmax(155px, 1fr));
  }
  dl div {
    padding: 6px 8px;
    border-radius: var(--r-sm);
    background: var(--surface-2);
  }
  dt {
    color: var(--text-2);
    font-size: var(--fs-12);
  }
  .axes div, .buttons div {
    display: flex;
    justify-content: space-between;
    align-items: center;
  }
  .axes dd, .buttons dd {
    font-family: var(--font-mono);
    font-size: var(--fs-12);
  }
  .buttons {
    grid-template-columns: repeat(8, 1fr);
  }
  .on {
    background: var(--accent-soft);
    color: var(--accent-text);
    box-shadow: inset 0 0 0 1px var(--accent);
  }
  .error {
    color: var(--danger);
  }
  .tabs {
    display: flex;
    gap: var(--sp-3);
    border-bottom: 1px solid var(--border);
    margin-bottom: var(--sp-2);
  }
  .tabs button {
    padding: var(--sp-2);
    border: 0;
    border-bottom: 2px solid transparent;
    background: transparent;
    color: var(--text-2);
    cursor: pointer;
  }
  .tabs button[aria-selected="true"] {
    color: var(--accent-text);
    border-color: var(--accent);
    font-weight: var(--fw-semibold);
  }
</style>
