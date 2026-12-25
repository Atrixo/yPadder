<script lang="ts">
  import { onMount } from 'svelte'
  import { api } from './api'
  import { tr, lang } from './i18n'
  import { confirm } from './confirm.svelte'
  import { fail } from './toasts.svelte'
  import { inTauri, type Backup, type ProfileInfo, type ProfileView } from './tauri'

  let { profile, profiles, onrestore }: {
    profile: ProfileView | null
    profiles: ProfileInfo[]
    onrestore: (backup: Backup, original: ProfileView | null) => Promise<void>
  } = $props()

  let entries = $state.raw<Backup[]>([])
  let selected = $state('')
  let busy = $state(false)
  let error = $state('')
  const ids = $derived([...new Set(entries.map((b) => b.id))])
  const versions = $derived(entries.filter((b) => b.id === selected))
  const date = new Intl.DateTimeFormat(lang, { dateStyle: 'medium', timeStyle: 'medium' })

  function title(id: string) {
    const current = profiles.find((p) => p.id === id)
    if (current) return current.name
    const name = entries.find((b) => b.id === id && b.name)?.name ?? id
    return tr`${name} (gelöscht)`
  }

  async function load() {
    busy = true
    error = ''
    try {
      entries = await api.listBackups()
      if (!ids.includes(selected)) selected = profile && ids.includes(profile.id) ? profile.id : ids[0] ?? ''
    } catch (e) {
      error = String(e)
    } finally {
      busy = false
    }
  }

  async function restore(b: Backup, original: ProfileView | null) {
    if (busy || !b.name) return
    busy = true
    try {
      if (original && !(await confirm(tr`Profil wiederherstellen?`, tr`„${original.name}“ wird durch die Version vom ${date.format(b.stamp)} ersetzt. Der aktuelle Stand wird vorher gesichert.`, tr`Wiederherstellen`, tr`Abbrechen`, false))) return
      await onrestore(b, original)
    } catch (e) {
      fail(e)
      await load()
    } finally {
      busy = false
    }
  }

  onMount(() => { void load() })
</script>

<section aria-label={tr`Profilsicherungen`}>
  <h3>{tr`Profilsicherungen`}</h3>
  <p>{tr`Vor Änderungen und vor dem Löschen sichert yPadder die bisherige Version. Pro Profil bleiben die letzten 30 Stände erhalten.`}</p>
  {#if !inTauri}<p>{tr`In der Browser-Demo bleiben Sicherungen nur bis zum Neuladen erhalten.`}</p>{/if}
  <div class="tools">
    {#if ids.length}
      <select aria-label={tr`Gesichertes Profil`} bind:value={selected} disabled={busy}>
        {#each ids as id (id)}<option value={id}>{title(id)} · {id}</option>{/each}
      </select>
    {/if}
    <button class="btn small" disabled={busy} onclick={load}>{tr`Aktualisieren`}</button>
  </div>
  {#if error}
    <p class="error" role="alert">{error}</p>
  {:else if !entries.length && !busy}
    <p>{tr`Noch keine Sicherungen. Ändere eine Belegung, um die erste Version zu sichern.`}</p>
  {/if}
  {#each versions as b (b.stamp)}
    <div class="version">
      <div class="info">
        <b>{b.name ?? tr`Sicherung nicht lesbar`}</b>
        <time datetime={new Date(b.stamp).toISOString()}>{date.format(b.stamp)}</time>
        {#if b.name}
          <small>{tr`Belegungen`} {b.bindings} · {tr`Ebenen`} {b.layers} · {tr`Makros`} {b.macros}</small>
        {/if}
      </div>
      {#if b.name}
        <div class="tools">
          <button class="btn small" disabled={busy} onclick={() => restore(b, null)}>{tr`Als Kopie öffnen`}</button>
          {#if profile?.id === b.id}
            <button class="btn small primary" disabled={busy} onclick={() => restore(b, profile)}>{tr`Wiederherstellen`}</button>
          {/if}
        </div>
      {/if}
    </div>
  {/each}
</section>

<style>
  section, .info { display: grid; gap: var(--sp-2); min-width: 0; }
  section { font-size: var(--fs-13); }
  h3, p { margin: 0; }
  h3 { font-size: var(--fs-14); }
  p, small, time { color: var(--text-2); }
  small, time { font-size: var(--fs-12); }
  .error { color: var(--danger); }
  .tools, .version { display: flex; flex-wrap: wrap; align-items: center; gap: var(--sp-2); }
  .version { padding: var(--sp-3); background: var(--surface-2); border-radius: var(--r-md); justify-content: space-between; }
  .info { gap: 3px; overflow-wrap: anywhere; }
  .tools { min-width: 0; }
  select { min-width: 0; max-width: 100%; padding: 6px; background: var(--surface-1); border-radius: var(--r-sm); border: 1px solid var(--border-strong); color: inherit; font: inherit; }
</style>
