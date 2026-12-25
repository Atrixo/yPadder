<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import { onMount } from 'svelte'
  import { trap } from './a11y'
  import { tr } from './i18n'
  import { REPEATS, stepLabel } from './macro'
  import { outputText } from './labels'
  import { family } from './live.svelte'
  import { inTauri, type ProfileInfo, type ProfileView } from './tauri'
  import { controlLabel, suggestName } from './templates'
  import { toast } from './toasts.svelte'
  import { triggerName } from './triggers.svelte'

  interface Preview {
    profile: ProfileView
    text: string
    warnings: string[]
  }

  let { source, profiles, oncopied, onclose }: {
    source: File | ProfileView
    profiles: ProfileInfo[]
    oncopied: (name: string) => Promise<void>
    onclose: () => void
  } = $props()

  const file = $derived(source instanceof File ? source : null)
  const expected = $derived(source instanceof File ? null : { id: source.id, revision: source.revision })
  let preview = $state.raw<Preview>()
  let text = ''
  let name = $state('')
  let keepNames = $state(false)
  let keepText = $state(false)
  let reviewed = $state(false)
  let busy = $state(false)
  let loading = $state(true)
  let error = $state('')
  let raw = $state(false)
  let detail = $state<HTMLDivElement>()

  function scroll(direction: number) {
    detail?.scrollBy({ top: direction * Math.max(50, detail.clientHeight - 42) })
  }
  const ready = $derived(!busy && !loading && preview && (!preview.warnings.length || reviewed) && (!file || name.trim().length > 0))

  async function load() {
    loading = true
    reviewed = false
    error = ''
    preview = undefined
    try {
      if (!inTauri) throw new Error(tr`Online-Aktualisierung und TOML-Dateien sind in der Desktop-App verfügbar.`)
      if (file) {
        if (!/\.toml$/i.test(file.name)) throw new Error(tr`Wähle ein yPadder-Profil im TOML-Format.`)
        if (file.size > 1024 * 1024) throw new Error(tr`Das Profil ist größer als 1 MiB.`)
        const bytes = await file.arrayBuffer()
        try {
          text = new TextDecoder('utf-8', { fatal: true }).decode(bytes)
        } catch {
          throw new Error(tr`Das Profil muss als UTF-8 gespeichert sein.`)
        }
        preview = await invoke<Preview>('preview_shared_profile', { text })
        name = suggestName(preview.profile.name, profiles)
      } else preview = await invoke<Preview>('preview_profile_share', { expected, keepNames, ...(keepText ? { keepText } : {}) })
    } catch (e) {
      error = String(e)
    } finally {
      loading = false
    }
  }

  onMount(() => { void load() })

  async function save() {
    if (!ready) return
    busy = true
    error = ''
    try {
      if (file) {
        await invoke<string>('save_shared_profile', { text, name: name.trim(), reviewed })
        await oncopied(name.trim())
      } else if (await invoke<boolean>('export_shared_profile', { expected, keepNames, reviewed, ...(keepText ? { keepText } : {}) })) {
        toast(tr`Profil als TOML-Datei gespeichert`)
        onclose()
      }
    } catch (e) {
      error = String(e)
    } finally {
      busy = false
    }
  }
</script>

<div class="backdrop" role="presentation" onkeydown={(e) => {
  if (e.key === 'Escape' && !busy) {
    e.stopPropagation()
    onclose()
  }
}}>
  <div class="dialog" role="dialog" aria-modal="true" aria-labelledby="share-title" {@attach trap}>
    <header>
      <h2 id="share-title">{file ? tr`Profil importieren` : tr`Profil teilen …`}</h2>
      <p>{file ? file.name : source.name}</p>
    </header>
    {#if file}
      <p>{tr`Prüfe die Belegungen und Makros. Die Kopie bleibt inaktiv, bis du sie öffnest.`}</p>
    {:else if inTauri}
      <p>{tr`Die TOML-Datei enthält nur Profilinhalte. Geräte, Programmregeln und App-Einstellungen bleiben lokal. Es erfolgt kein Upload.`}</p>
      <label>
        <input type="checkbox" checked={keepNames} disabled={loading || busy} onchange={(e) => {
          keepNames = e.currentTarget.checked
          void load()
        }} />
        {tr`Eigene Namen und Beschriftungen beibehalten`}
      </label>
      {#if !(source instanceof File) && source.bindings.some((binding) => binding.snippet)}
        <label><input type="checkbox" checked={keepText} disabled={loading || busy} onchange={(e) => {
          keepText = e.currentTarget.checked
          void load()
        }} />{tr`Textbausteine und ihre Belegungen mitgeben`}</label>
      {/if}
      <p>{tr`Für die Bibliothek die TOML-Datei prüfen und freiwillig mit Spielversion, Gerät und Teststand an das Projekt weitergeben.`}</p>
      <p>{tr`Prüfe Namen und Makros auf persönliche Angaben. Auch einzelne Tastenfolgen können vertrauliche Informationen enthalten.`}</p>
    {/if}
    {#if loading}<p role="status">{tr`Profil wird geprüft …`}</p>{/if}
    {#if error}<p role="alert">{error}</p>{/if}
    {#if preview}
      {const p = $derived(preview.profile)}
      {#if preview.warnings.length}
        <div class="warnings">
          {#each preview.warnings as warning}<p>{warning}</p>{/each}
        </div>
      {/if}
      <div class="summary">
        <b>{p.name}</b>
        <span>{tr`Belegungen · ${p.bindings.length}`}</span>
        <span>{tr`Ebenen · ${p.layers.length}`}</span>
        <span>{tr`Makros · ${p.macros.length}`}</span>
        <button class="btn" aria-pressed={raw} onclick={() => {
          raw = !raw
          detail?.scrollTo(0, 0)
        }}>{raw ? tr`Vorschau` : tr`TOML anzeigen`}</button>
        <button class="btn" aria-label={tr`Belegungen nach oben`} onclick={() => scroll(-1)}>↑</button>
        <button class="btn" aria-label={tr`Belegungen nach unten`} onclick={() => scroll(1)}>↓</button>
      </div>
      <div class="scroll" bind:this={detail}>
        {#if raw}
          <pre>{preview.text}</pre>
        {:else}
          {#each p.macros as macro, index}
            <h3>{tr`Makro ${index + 1}`} · {macro.name}</h3>
            <p>{REPEATS.find(([id]) => id === macro.repeat)?.[1]} · {macro.durationMs} ms</p>
            <code>{macro.steps.map((s) => stepLabel(s.id)).join(' → ')}</code>
          {/each}
          {#each p.radial ?? [] as menu}
            <h3>{menu.name} · {controlLabel(menu.activation, family())}</h3>
            {#each menu.sectors as sector}
              <p>{sector.label} · {sector.outputs.join(' + ')}</p>
            {/each}
          {/each}
          {#each p.sticks as stick, i}
            {#if stick.mouse}
              <p>{controlLabel(i ? 'stick.right' : 'stick.left', family())} · {tr`Maus`} · {stick.mouse.speed} px/s</p>
            {/if}
          {/each}
          {#if p.gyro.enabled}<p>{tr`Gyro (Bewegungssensor)`} · {p.gyro.activation}</p>{/if}
          {#if p.touchpad.enabled}<p>Touchpad · {p.touchpad.speed} px/s</p>{/if}
          {#each p.layers as layer, index}
            <h3>{layer.name}</h3>
            {#each p.bindings.filter((b) => b.layer === index) as b}
              <div class="row">
                <b>{b.chord ? controlLabel(b.chord, family()) + ' + ' : ''}{controlLabel(b.control, family())}</b>
                <span>{b.actionName ? b.actionName + ' · ' : ''}{triggerName(b.trigger)}{b.holdMs ? ' · ' + b.holdMs + ' ms' : ''}{b.turboHz ? ' · ' + b.turboHz + ' Hz' : ''}</span>
                <span>{b.outputs.map((o) => outputText(p, o)).join(' + ')}{b.snippet ? ' · ' + b.snippet : ''}</span>
              </div>
            {/each}
          {/each}
        {/if}
      </div>
      {#if preview.warnings.length}
        <label><input type="checkbox" bind:checked={reviewed} disabled={busy} />{tr`Ich habe die Hinweise und Tastenfolgen geprüft.`}</label>
      {/if}
    {/if}
    <form onsubmit={(e) => { e.preventDefault(); void save() }}>
      {#if file && preview}
        <label class="name">{tr`Profilname`}<input maxlength="60" bind:value={name} disabled={busy} /></label>
      {/if}
      <button type="button" class="btn" disabled={busy} onclick={onclose}>{tr`Abbrechen`}</button>
      {#if preview}
        <button type="submit" class="btn primary" disabled={!ready}>{file ? tr`Als Kopie speichern` : tr`TOML speichern …`}</button>
      {/if}
    </form>
  </div>
</div>

<style>
  .backdrop {
    display: grid;
    place-items: center;
    position: fixed;
    inset: 0;
    z-index: 70;
    background: rgb(8 9 12 / 55%);
    backdrop-filter: blur(2px);
  }
  .dialog {
    width: min(760px, 96vw);
    max-height: 94vh;
    display: flex;
    flex-direction: column;
    gap: var(--sp-3);
    padding: var(--sp-4);
    overflow: auto;
    border-radius: var(--r-lg);
    background: var(--surface-1);
    border: 1px solid var(--border);
    box-shadow: var(--shadow-1);
    font-size: var(--fs-13);
    overflow-wrap: anywhere;
  }
  header, form, label, .summary {
    display: flex;
    align-items: center;
    flex-wrap: wrap;
    gap: var(--sp-2);
  }
  header, form { justify-content: flex-end; }
  h2, h3, p, pre { margin: 0; }
  h2, .name, .summary b { margin-right: auto; }
  h2 { font-size: var(--fs-16); }
  h3 { font-size: inherit; margin: var(--sp-2) 0; }
  p, .summary span, .row span { color: var(--text-2); }
  .summary span { font-size: var(--fs-12); }
  .summary button { padding: 0 10px; }
  .warnings, .scroll {
    padding: var(--sp-3);
    border-radius: var(--r-md);
    background: var(--surface-2);
  }
  .warnings { background: var(--warning-soft); border-left: 3px solid var(--warning); }
  .warnings p + p { margin-top: var(--sp-1); }
  .scroll { overflow: auto; min-height: 100px; max-height: 42vh; user-select: text; }
  .row { display: grid; grid-template-columns: repeat(3, minmax(0, 1fr)); gap: var(--sp-2); border-top: 1px solid var(--border); padding: 6px 0; }
  .name input {
    color: var(--text-1);
    background: var(--surface-2);
    border: 1px solid var(--border-strong);
    border-radius: var(--r-sm);
    font: inherit;
    padding: 0 var(--sp-2);
    height: 32px;
  }
  input[type='checkbox'] { accent-color: var(--accent); }
  pre, code { white-space: pre-wrap; font-family: var(--font-mono); }
  [role='alert'] { color: var(--danger); }
</style>
