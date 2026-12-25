<script lang="ts">
  import { invoke } from '@tauri-apps/api/core'
  import mit from '../../../LICENSE-MIT?raw'
  import apache from '../../../LICENSE-APACHE?raw'
  import notices from '../../../THIRD-PARTY-NOTICES.txt?raw'
  import { lang, tr } from './i18n'
  import { inTauri } from './tauri'
  import { appVersion } from './version'
  import Logo from './Logo.svelte'

  const repo = 'https://github.com/Atrixo/yPadder'
  const links = [
    { page: lang === 'de' ? 'germanGuide' : 'guide', label: tr`Dokumentation`, href: repo + (lang === 'de' ? '/blob/main/docs/Handbuch.md' : '/blob/main/docs/Guide.md') },
    { page: 'report', label: tr`Fehler melden`, href: repo + '/issues/new/choose' },
    { page: 'repository', label: tr`Quellcode auf GitHub`, href: repo },
  ]
  const licenses = [
    { label: 'MIT', text: mit },
    { label: 'Apache 2.0', text: apache },
    { label: tr`Hinweise zu Drittanbietern`, text: notices },
  ]
  let expanded = $state('')
  let error = $state('')

  async function openPage(page: string) {
    error = ''
    try {
      await invoke('open_project_page', { page })
    } catch (e) {
      error = String(e)
    }
  }
</script>

<div class="about">
  <header>
    <Logo size={56} />
    <div>
      <h3>yPadder <span>v{appVersion}</span></h3>
      <p>{tr`Steuere Tastatur und Maus unter Windows mit deinem Controller.`}</p>
    </div>
  </header>
  <nav aria-label={tr`Projektlinks`}>
    {#each links as link (link.page)}
      {#snippet content()}
        {link.label}
        <svg aria-hidden="true" width="15" height="15" viewBox="0 0 16 16" stroke="currentColor" stroke-width="1.6" fill="none" stroke-linecap="round" stroke-linejoin="round">
          <path d="M4 12 12 4M4.5 4H12v7.5" />
        </svg>
      {/snippet}
      {#if inTauri}
        <button title={link.href} onclick={() => openPage(link.page)}>{@render content()}</button>
      {:else}
        <a href={link.href} target="_blank" rel="noopener noreferrer">{@render content()}</a>
      {/if}
    {/each}
  </nav>
  {#if error}<p role="alert">{error}</p>{/if}
  <section>
    <h4>{tr`Neu in ${appVersion}`}</h4>
    <ul>
      <li>{tr`yPadder startet standardmäßig auf Englisch. Deine gespeicherte Sprachwahl bleibt erhalten.`}</li>
      <li>{tr`Lies die Versionshinweise unter „Allgemein“ vor der Installation eines Updates.`}</li>
      <li>{tr`Öffne hier das Handbuch, melde Fehler oder lies die Lizenzen offline.`}</li>
    </ul>
  </section>
  <section>
    <h4>{tr`Lizenzen`}</h4>
    <p>{tr`Du kannst yPadder wahlweise unter der MIT-Lizenz oder der Apache-Lizenz 2.0 nutzen.`}</p>
    {#each licenses as license (license.label)}
      {const open = $derived(expanded === license.label)}
      <button class="license" aria-expanded={open} onclick={() => (expanded = open ? '' : license.label)}>
        {license.label}<span aria-hidden="true">{open ? '−' : '+'}</span>
      </button>
      {#if open}<pre lang="en">{license.text}</pre>{/if}
    {/each}
  </section>
</div>

<style>
  .about { display: grid; gap: var(--sp-4); grid-template-columns: minmax(0, 1fr); font-size: var(--fs-13); }
  header { display: flex; align-items: center; gap: var(--sp-4); padding: var(--sp-5); border-radius: var(--r-lg); background: linear-gradient(110deg, var(--accent-soft), var(--signal-soft)); }
  h3, h4, p, ul, pre { margin: 0; }
  h3 { display: flex; align-items: center; gap: var(--sp-3); font-size: var(--fs-24); letter-spacing: -.03em; }
  h3 span { font: var(--fw-medium) var(--fs-12) var(--font-mono); color: var(--accent-text); letter-spacing: 0; background: var(--surface-1); padding: 2px 8px; border-radius: var(--r-full); user-select: text; }
  nav { display: grid; grid-template-columns: repeat(auto-fit, minmax(170px, 1fr)); gap: var(--sp-2); }
  button, a { display: flex; justify-content: space-between; align-items: center; font-weight: var(--fw-medium); cursor: pointer; }
  nav button, a { color: var(--accent-text); text-decoration: none; background: var(--surface-1); border: 1px solid var(--border-strong); border-radius: var(--r-md); padding: 10px 12px; }
  nav button:hover, a:hover { background: var(--accent-soft); border-color: var(--accent); }
  section { display: grid; gap: var(--sp-2); }
  h4 { font-size: var(--fs-16); font-weight: var(--fw-semibold); }
  p, ul { color: var(--text-2); }
  ul { display: grid; gap: var(--sp-1); padding-left: var(--sp-5); }
  li::marker { color: var(--accent); }
  .license { border: 0; border-radius: var(--r-sm); padding: 7px 12px; background: var(--surface-2); }
  .license:hover, .license[aria-expanded=true] { background: var(--surface-3); }
  .license span { font-size: var(--fs-16); color: var(--accent-text); }
  pre { font: var(--fs-12)/1.6 var(--font-mono); max-height: 36vh; overflow: auto; white-space: pre-wrap; overflow-wrap: anywhere; padding: var(--sp-3); color: var(--text-2); }
  pre, [role=alert] { user-select: text; }
  [role=alert] { color: var(--danger); }
  @media (max-height: 680px) {
    .about { gap: var(--sp-3); }
    header { padding: var(--sp-3) var(--sp-4); }
  }
</style>
