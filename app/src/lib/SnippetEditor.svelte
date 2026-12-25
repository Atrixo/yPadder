<script lang="ts">
  import { tr } from './i18n'
  import type { BindingView, BindingInput, ProfileView } from './tauri'
  import { input } from './triggers.svelte'

  let { binding, profile, onchange }: {
    binding: BindingView
    profile: ProfileView
    onchange: (binding: BindingInput, source: ProfileView) => Promise<void>
  } = $props()

  let draft = $state<string | null>(null)
  let saving = $state(false)
  let error = $state('')
  const value = $derived(draft ?? binding.snippet ?? '')

  async function save() {
    if (!value.trim() || saving || value === binding.snippet) return
    saving = true
    error = ''
    try {
      await onchange(input(binding, { outputs: ['action:text'], snippet: value }), profile)
      draft = null
    } catch (e) {
      error = String(e)
    } finally { saving = false }
  }
</script>

<details>
  <summary tabindex="0">{binding.snippet ? tr`Textbaustein bearbeiten` : tr`+ Textbaustein`}</summary>
  <form onsubmit={(e) => { e.preventDefault(); void save() }}>
    <small>{tr`Ein Tastendruck schreibt den Text einmal ins aktive Fenster. Beim Teilen bleibt er standardmäßig privat.`}</small>
    <input aria-label={tr`Textbaustein`} maxlength="200" autocomplete="off" spellcheck="false" disabled={saving}
      {value} oninput={(e) => draft = e.currentTarget.value} />
    {#if error}<small role="alert">{error}</small>{/if}
    <button class="btn small" disabled={saving || !value.trim() || value === binding.snippet}>{tr`Text speichern`}</button>
  </form>
</details>

<style>
  details { color: var(--text-2); font-size: var(--fs-12); }
  summary { cursor: pointer; }
  form { margin-top: 6px; display: grid; grid-template-columns: minmax(0, 1fr); gap: 6px; }
  small { font-size: inherit; line-height: 1.4; }
  input { min-width: 0; padding: 6px; font-size: inherit; }
  button { justify-self: start; }
  [role=alert] { color: var(--danger); }
</style>
