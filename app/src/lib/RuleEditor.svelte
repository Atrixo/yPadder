<script lang="ts">
  import { api } from './api'
  import { tr } from './i18n'
  import { impossible, shadowed } from './rules'
  import { fail } from './toasts.svelte'
  import type { ProfileInfo, Rule, RuleWindow, Settings } from './tauri'

  let { rules = $bindable(), profiles, settings, add, remove, save, locked }: {
    rules: Rule[]
    profiles: ProfileInfo[]
    settings: Settings
    add: (exe?: string) => void
    remove: (i: number) => void
    save: () => Promise<void>
    locked: boolean
  } = $props()

  let windows = $state.raw<RuleWindow[]>([])
  let index = $state(0)
  let loading = $state(false)
  let loaded = $state(false)
  let saving = $state(false)
  let matches = $state.raw<number[] | null>(null)
  const target = $derived(windows[index])
  const blocked = $derived(shadowed(rules))
  const signature = (list: Rule[]) => JSON.stringify(list.map((r) =>
    [r.enabled, r.exe, r.profile, r.titleContains, r.windowClass ?? '', r.excludeTitle ?? '', r.excludeClass ?? '']))
  const dirty = $derived(signature(rules) !== signature(settings.rules))
  const name = (id: string) => profiles.find((p) => p.id === id)?.name ?? tr`unbekanntes Profil`
  const basename = (path: string) => path.split(/[\\/]/).pop() ?? ''
  const ignored = $derived(target && settings.ignoreApps.some((exe) => exe.trim().toLowerCase() === basename(target.path).toLowerCase()))

  async function load() {
    loading = true
    try {
      windows = await api.ruleWindows()
      index = 0
      loaded = true
    } catch (e) {
      fail(e)
    } finally {
      loading = false
    }
  }

  $effect(() => {
    matches = null
    if (!target) return
    let stale = false
    const entries = $state.snapshot(rules)
    const window = target
    const timer = setTimeout(() => {
      void api.previewRules(entries, window).then((ids) => {
        if (!stale) matches = ids
      }).catch((e) => { if (!stale) fail(e) })
    }, 100)
    return () => { stale = true; clearTimeout(timer) }
  })

  function move(i: number, step: number) {
    const list = [...rules]
    list.splice(i + step, 0, ...list.splice(i, 1))
    rules = list
  }

  async function apply() {
    saving = true
    try { await save() } finally { saving = false }
  }
</script>

<div class="rules">
  <strong>{tr`Die erste passende Regel gewinnt.`}</strong>
  <div class="tools">
    <button class="btn small" disabled={loading} onclick={load}>{loaded ? tr`Fenster aktualisieren` : tr`Fenster auswählen`}</button>
    <small>{tr`Nur für diese Vorschau. Fenstertitel und Pfade werden hier nicht gespeichert.`}</small>
  </div>
  {#if target}
    <select aria-label={tr`Fenster für Vorschau`} bind:value={index}>
      {#each windows as w, i}
        <option value={i}>{basename(w.path)} · {w.class} · {w.title}</option>
      {/each}
    </select>
    <small>{target.path} · {target.class} · {target.title}</small>
    <div class="result" aria-live="polite">
      {#if ignored}
        {tr`Dieses Programm wird ignoriert.`}
      {:else if matches?.length}
        {#each matches as i, order}
          {#if rules[i]}
            <span class={{ winner: !order }}>{order ? tr`Überstimmt` : tr`Gewinnt`} · {tr`Regel ${i + 1}`} → {name(rules[i].profile)}</span>
          {/if}
        {/each}
      {:else if matches}
        {#if target.steamProfile}Steam → {name(target.steamProfile)}
        {:else if settings.defaultProfile}{tr`Standardprofil`} → {name(settings.defaultProfile)}
        {:else}{tr`Profil nicht wechseln`}{/if}
      {/if}
      {#if locked}<small>{tr`Gerade pausiert (Profil fixiert)`}</small>{/if}
    </div>
  {:else if loaded}
    <small>{tr`Keine passenden Fenster geöffnet.`}</small>
  {/if}
  {#each rules as rule, i (rule)}
    {const hidden = $derived(blocked.flatMap((first, n) => first === i ? [n + 1] : []))}
    <fieldset class={{ warning: hidden.length > 0 || blocked[i] >= 0 || impossible(rule) }} disabled={saving}>
      <div class="tools">
        <label class="active"><input type="checkbox" bind:checked={rule.enabled} aria-label={tr`Regel aktiv`} />{tr`Regel ${i + 1}`}</label>
        <button class="btn small" disabled={i === 0} aria-label={tr`Regel nach oben`} onclick={() => move(i, -1)}>↑</button>
        <button class="btn small" disabled={i === rules.length - 1} aria-label={tr`Regel nach unten`} onclick={() => move(i, 1)}>↓</button>
        <button class="btn small" aria-label={tr`Regel löschen`} onclick={() => remove(i)}>×</button>
      </div>
      <div class="fields">
        <label>{tr`Programm oder Pfad`}<input bind:value={rule.exe} placeholder="spiel.exe" /></label>
        <label>{tr`Profil`}<select bind:value={rule.profile}>
          {#each profiles as p (p.id)}<option value={p.id}>{p.name}</option>{/each}
        </select></label>
        <label>{tr`Fenstertitel enthält`}<input bind:value={rule.titleContains} placeholder={tr`optional`} /></label>
        <label>{tr`Fensterklasse`}<input bind:value={rule.windowClass} placeholder={tr`optional`} /></label>
        <label>{tr`Titel enthält nicht`}<input bind:value={rule.excludeTitle} placeholder={tr`optional`} /></label>
        <label>{tr`Klasse ausschließen`}<input bind:value={rule.excludeClass} placeholder={tr`optional`} /></label>
      </div>
      {#if impossible(rule)}<small role="alert">{tr`Die Filter schließen sich gegenseitig aus.`}</small>{/if}
      {#if hidden.length}<small role="alert">{tr`Verdeckt nachfolgende Regeln (${hidden.join(', ')}). Ziehe spezifische Regeln nach oben.`}</small>{/if}
      {#if blocked[i] >= 0}<small role="alert">{tr`Regel ${blocked[i] + 1} hat immer Vorrang.`}</small>{/if}
    </fieldset>
  {:else}
    <small>{tr`Noch keine Regeln. Wähle unten ein Programm oder lege eine Regel an.`}</small>
  {/each}
  <div class="tools">
    <button class="btn small" onclick={() => add()} disabled={saving || !profiles.length}>{tr`+ Regel`}</button>
    {#if dirty}
      <button class="btn small" disabled={saving} onclick={() => rules = $state.snapshot(settings.rules)}>{tr`Verwerfen`}</button>
      <button class="btn small primary" onclick={apply} disabled={saving || rules.some((r) => !r.exe.trim() || impossible(r))}>{tr`Regeln speichern`}</button>
    {/if}
  </div>
</div>

<style>
  .rules, .fields, .fields label, .result { display: grid; gap: 8px; grid-template-columns: minmax(0, 1fr); min-width: 0; overflow-wrap: anywhere; }
  .fields { grid-template-columns: repeat(2, minmax(0, 1fr)); margin: 8px 0 2px; }
  fieldset, .result { border: 1px solid var(--border-strong); min-width: 0; padding: 10px; margin: 0; border-radius: var(--r-md); }
  .warning { border-color: var(--danger); }
  .warning small { color: var(--danger); }
  .tools, .active { display: flex; align-items: center; gap: 6px; }
  .active { margin-right: auto; }
  .fields label, small { color: var(--text-2); font-size: var(--fs-12); gap: 4px; }
  select, .fields input { min-width: 0; height: 30px; border-radius: var(--r-sm); border: 1px solid var(--border-strong); background: var(--surface-1); color: var(--text-1); font: inherit; padding: 0 8px; }
  .winner { color: var(--accent); font-weight: var(--fw-medium); }
  .tools button { flex-shrink: 0; }
  input[type='checkbox'] { accent-color: var(--accent); }
</style>
