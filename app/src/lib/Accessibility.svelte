<script lang="ts">
  import { untrack } from 'svelte'
  import { tr } from './i18n'
  import { family, live } from './live.svelte'
  import { pressIds } from './labels'
  import { controlLabel } from './templates'
  import { bindingLabel, sourceLabel } from './comparison'
  import { input, triggerName } from './triggers.svelte'
  import ProfileTool from './ProfileTool.svelte'
  import type { BindingInput, ProfileView } from './tauri'

  let { profile, onclose, onsetting, onchange }: {
    profile: ProfileView
    onclose: () => void
    onsetting: (windowMs: number | null, source: ProfileView) => Promise<void>
    onchange: (binding: BindingInput, source: ProfileView) => Promise<void>
  } = $props()

  let single = $state(false)
  let follow = $state(false)
  let latch = $state(0)
  let held = $state(-1)
  let modifier = $state('')
  let timeout = $state(untrack(() => profile.oneHandedMs ?? 1200))
  let enabled = $state(untrack(() => !!profile.oneHandedMs))
  let saving = $state(false)
  let error = $state('')
  let combo = $state(0)
  let destination = $state('')
  let added = $state('')
  let table = $state<HTMLDivElement>()
  function scroll(step: number) {
    table?.scrollBy({ top: step * Math.max(50, table.clientHeight - 60) })
  }
  const fam = $derived(family())
  const name = (id: string) => controlLabel(id, fam)
  const buttons = $derived(pressIds(profile).filter((id) => !id.startsWith('button.touchpad') || live.hasTouchpad || profile.bindings.some((b) => b.control === id)))
  const modifiers = $derived([...new Set(profile.bindings.flatMap((b) => b.chord ? [b.chord] : []))])
  const combos = $derived(profile.bindings.filter((b) => !b.snippet && (b.chord || b.trigger === 'sequence' || b.trigger === 'double_tap' || b.trigger === 'triple_tap')))
  const source = $derived(combos[combo])
  const choices = $derived(buttons.filter((id) => id.startsWith('button.') && id !== source?.chord && id !== source?.control
    && !profile.bindings.some((b) => b.control === id && (b.layer === source?.layer || b.layer === 0))
    && !profile.radial?.some((m) => m.activation === id)))
  const target = $derived(choices.includes(destination) ? destination : choices[0])
  const previewLive = $derived(!live.osk && live.mappingName === profile.name && !!live.layerOrder?.length)

  const order = $derived.by(() => {
    if (follow && previewLive) return live.layerOrder!
    const entries: number[] = []
    for (const index of new Set([held, latch, 0])) {
      if (!profile.layers[index]) continue
      entries.push(index)
      if (!profile.layers[index].transparent) break
    }
    return entries
  })

  const rows = $derived.by(() => {
    const controls = new Set([...buttons, ...profile.bindings.map((b) => b.control)])
    return [...controls].map((id) => {
      if (id.startsWith('stick.') && profile.sticks[id.startsWith('stick.left.') ? 0 : 1].mouse) {
        return { id, layer: '—', result: tr`Maus` }
      }
      for (const index of order) {
        const options = profile.bindings.filter((b) => b.layer === index && b.control === id)
        const chord = options.find((b) => b.chord && b.chord === modifier)?.chord
        const bindings = options.filter((b) => (b.chord || '') === (chord || ''))
        if (bindings.length) return {
          id, layer: profile.layers[index]?.name ?? '—',
          result: bindings.map((b) => triggerName(b.trigger) + ' · ' + bindingLabel(profile, b, fam)).join(' / '),
        }
      }
      return { id, layer: '—', result: tr`nicht belegt` }
    })
  })

  async function save() {
    saving = true
    error = ''
    try {
      await onsetting(enabled ? timeout : null, profile)
    } catch (e) { error = String(e) }
    finally { saving = false }
  }

  async function alternative() {
    if (!source || !target || saving) return
    saving = true
    error = ''
    const id = target
    try {
      await onchange(input(source, {
        control: id, trigger: 'press', holdMs: null, options: {}, chord: null,
        toggle: false, turboHz: null, turboDuty: null,
      }), profile)
      added = tr`Ausweichbelegung für ${name(id)} hinzugefügt.`
    } catch (e) { error = String(e) }
    finally { saving = false }
  }
</script>

<ProfileTool title={tr`Ebenen und Einhandmodus` + ' · ' + profile.name} {onclose} busy={saving}>
  <div class="tabs">
    <button class={['btn small', { primary: !single }]} aria-pressed={!single} onclick={() => single = false}>{tr`Ebenenvorschau`}</button>
    <button class={['btn small', { primary: single }]} aria-pressed={single} onclick={() => single = true}>{tr`Einhandmodus`}</button>
  </div>
  {#if error}<p role="alert">{error}</p>{/if}
  {#if single}
    <section>
      <label class="line"><input type="checkbox" disabled={saving} bind:checked={enabled} />{tr`Einhandmodus für dieses Profil`}</label>
      <p>{tr`Drücke die Zusatztaste und danach die Haupttaste. Strg, Alt und Umschalt lassen sich einzeln vormerken. Erneutes Drücken hebt die Vormerkung auf.`}</p>
      <label class="line">
        {tr`Zeitfenster`}
        <input type="range" min="500" max="5000" step="100" disabled={!enabled || saving} bind:value={timeout} />
        <output>{timeout} ms</output>
      </label>
      <p>{tr`Gilt auch für die Abstände zwischen Mehrfachtipps und Tastenfolgen. Ein einzelner Tipp darf bis zu 800 ms dauern. Der Not-Aus löst alle Modifikatoren.`}</p>
      <button class="btn primary" onclick={save} disabled={saving || (enabled ? timeout : null) === (profile.oneHandedMs ?? null)}>{tr`Speichern`}</button>
      <h3>{tr`Ausweichbelegung`}</h3>
      {#if source}
        <p>{tr`Lege die Ausgaben einer Kombination zusätzlich auf eine freie Taste derselben Ebene. Die Kopie bleibt auch ohne Einhandmodus aktiv. Sie lässt sich im Editor entfernen.`}</p>
        <label>{tr`Kombination oder Mehrfachtipp`}
          <select bind:value={combo} disabled={saving}>
            {#each combos as b, i}
              <option value={i}>{profile.layers[b.layer].name} · {sourceLabel(b, fam)} · {triggerName(b.trigger)} · {bindingLabel(profile, b, fam)}</option>
            {/each}
          </select>
        </label>
        <label>{tr`Freie Taste`}
          <select value={target} disabled={!choices.length || saving} onchange={(e) => destination = e.currentTarget.value}>
            {#each choices as id}<option value={id}>{name(id)}</option>{/each}
          </select>
        </label>
        <button class="btn" disabled={!target || saving} onclick={alternative}>{tr`Ausweichbelegung hinzufügen`}</button>
        {#if added}<p role="status">{added}</p>{/if}
      {:else}
        <p>{tr`Lege im Editor zuerst eine Kombination, Tastenfolge oder einen Mehrfachtipp an.`}</p>
      {/if}
    </section>
  {:else}
    <div class="filters">
      <label>{tr`Eingerastet`}
        <select bind:value={latch} disabled={follow && previewLive}>
          {#each profile.layers as layer, index}<option value={index}>{layer.name}</option>{/each}
        </select>
      </label>
      <label>{tr`Darüber gehalten`}
        <select bind:value={held} disabled={follow && previewLive}>
          <option value={-1}>{tr`Keine`}</option>
          {#each profile.layers as layer, index}
            {#if index > 0}<option value={index}>{layer.name}</option>{/if}
          {/each}
        </select>
      </label>
      <label>{tr`Zusatztaste`}
        <select bind:value={modifier}>
          <option value="">{tr`Keine`}</option>
          {#each modifiers as id}<option value={id}>{name(id)}</option>{/each}
        </select>
      </label>
    </div>
    <div class="tabs">
      <label class="line"><input type="checkbox" disabled={!previewLive} bind:checked={follow} />{tr`Aktiven Ebenen folgen`}</label>
      <b>{order.map((i) => profile.layers[i]?.name).join(' → ')}</b>
      <button class="btn small" aria-label={tr`Belegungen nach oben`} onclick={() => scroll(-1)}>↑</button>
      <button class="btn small" aria-label={tr`Belegungen nach unten`} onclick={() => scroll(1)}>↓</button>
    </div>
    <div class="scroll" bind:this={table}>
      <table>
        <thead><tr><th>{tr`Taste`}</th><th>{tr`Gewinnende Ebene`}</th><th>{tr`Belegung`}</th></tr></thead>
        <tbody>
          {#each rows as row}
            <tr><th>{name(row.id)}</th><td>{row.layer}</td><td>{row.result}</td></tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</ProfileTool>

<style>
  .tabs, .line { display: flex; align-items: center; gap: 10px; }
  .tabs { padding: 10px 16px; }
  .tabs b { flex: 1; text-overflow: ellipsis; overflow: hidden; white-space: nowrap; }
  .filters { display: grid; grid-template-columns: repeat(3,minmax(0,1fr)); gap: 12px; padding: 0 16px; }
  label { display: grid; gap: 5px; font-size: var(--fs-13); }
  select { min-width: 0; max-width: 100%; padding: 6px; background: var(--surface-1); color: var(--text-1); border-radius: var(--r-sm); border: 1px solid var(--border-strong); }
  input { accent-color: var(--accent); }
  input[type=range] { width: min(250px,40vw); }
  section, .scroll { min-height: 0; overflow: auto; }
  section { display: grid; grid-template-columns: minmax(0, 1fr); gap: 12px; padding: 12px 16px; }
  section button { justify-self: start; }
  table { width: 100%; table-layout: fixed; border-collapse: collapse; text-align: left; }
  th, td { padding: 9px 16px; border-bottom: 1px solid var(--border); overflow-wrap: anywhere; }
  thead th { position: sticky; top: 0; background: var(--surface-2); }
  th:first-child, th:nth-child(2) { width: 25%; }
  h3, p { margin: 0; }
  h3 { margin-top: 6px; font-size: var(--fs-14); }
  p { color: var(--text-2); line-height: 1.5; }
  [role=alert] { color: var(--danger); padding: 0 16px; }
</style>
