<script lang="ts">
  import ProfileTool from './ProfileTool.svelte'
  import { bindingConflicts } from './conflicts'
  import { sourceLabel, bindingLabel } from './comparison'
  import { tr } from './i18n'
  import { family } from './live.svelte'
  import { outputText, shortName } from './labels'
  import { stepLabel } from './macro'
  import { controlLabel } from './templates'
  import { triggerName } from './triggers.svelte'
  import type { BindingView, ProfileView } from './tauri'

  let { profile, onclose, onselect }: {
    profile: ProfileView
    onclose: () => void
    onselect: (control: string, layer: number) => void
  } = $props()

  let query = $state('')
  let conflictsOnly = $state(false)
  const search = $derived(query.trim().toLowerCase())
  const fam = $derived(family())
  const conflicts = $derived(bindingConflicts(profile, fam))

  function fields(b: BindingView) {
    const values = [b.actionName, b.note, triggerName(b.trigger)]
    for (const id of [b.control, b.chord, ...(b.options?.prefix ?? [])]) {
      if (id) values.push(id, controlLabel(id, fam), shortName(id, fam) ?? '')
    }
    for (const o of b.outputs) {
      values.push(o.id, outputText(profile, o))
      const [kind, index] = o.id.split(':')
      if (kind === 'macro') {
        const macro = profile.macros[Number(index)]
        for (const step of macro?.steps ?? []) values.push(step.id, stepLabel(step.id))
      }
    }
    return values.map((s) => s?.toLowerCase() ?? '')
  }

  const groups = $derived.by(() => {
    const base = profile.bindings.filter((b) => b.layer === 0)
    return profile.layers.map((layer, i) => {
      const own = profile.bindings.filter((b) => b.layer === i)
      const inherited = i && layer.transparent
        ? base.filter((b) => !own.some((x) => x.control === b.control && (!x.chord || x.chord === b.chord)))
        : []
      const items = [...own, ...inherited].map((binding) => ({
        binding, inherited: binding.layer !== i,
        values: fields(binding),
        issues: conflicts.filter((f) => f.layer === i && f.bindings?.includes(binding)),
      }))
      return { title: layer.name, i, items }
    })
  })

  const filtered = $derived(groups.map((group) => ({
    ...group,
    items: group.items.filter((row) => (!conflictsOnly || row.issues.length)
      && (!search || row.values.some((s) => search.length === 1 ? s.split(/\s+/).includes(search) : s.includes(search)))),
  })).filter((group) => group.items.length))
</script>

<ProfileTool title={tr`Belegungen suchen` + ' · ' + profile.name} {onclose}>
  <div class="tools">
    <input data-autofocus type="search" aria-label={tr`Belegungen suchen`} placeholder={tr`Taste, Ausgabe, Aktionsname oder Notiz`} bind:value={query} />
    <label><input type="checkbox" bind:checked={conflictsOnly} /> {tr`Nur mögliche Konflikte`}</label>
  </div>
  <div class="scroll">
    {#each filtered as group}
      <h3>{tr`Ebene ${group.i + 1}`} · {group.title}</h3>
      {#each group.items as row}
        {const b = $derived(row.binding)}
        <button class="result" onclick={() => onselect(b.control, group.i)}>
          <span>{sourceLabel(b, fam)} · {triggerName(b.trigger)}{row.inherited ? ' · ' + tr`Übernimmt von der Basis` : ''}</span>
          <b>{bindingLabel(profile, b, fam)}</b>
          {#each row.issues as issue}
            <small>{issue.fact} {issue.advice}</small>
          {/each}
        </button>
      {/each}
    {:else}
      <p>{tr`Keine Treffer`}</p>
    {/each}
  </div>
</ProfileTool>

<style>
  .tools { display: flex; padding: 12px 16px; gap: 12px; align-items: center; }
  .tools input[type=search] { flex: 1; min-width: 0; padding: 7px 10px; font: inherit; }
  input { accent-color: var(--accent); }
  .scroll { flex: 1; overflow: auto; min-height: 0; }
  .result {
    display: grid; width: 100%; gap: 6px 12px; align-items: baseline; grid-template-columns: minmax(0, 2fr) minmax(0, 3fr);
    cursor: pointer; font: inherit; background: transparent; padding: 10px 16px; border: 0; border-bottom: 1px solid var(--border);
    color: var(--text-1); text-align: left; overflow-wrap: anywhere;
  }
  .result:hover, .result:focus-visible { background: var(--surface-3); }
  h3 { margin: 0; padding: 7px 16px; background: var(--surface-2); font-size: var(--fs-12); color: var(--text-2); }
  small { grid-column: 1 / -1; color: var(--text-2); font-size: var(--fs-12); border-left: 2px solid var(--accent); padding-left: 8px; }
  p { padding: 0 16px; }
</style>
