<script lang="ts">
  import type { Snippet } from 'svelte'
  import { trap } from './a11y'
  import { tr } from './i18n'
  let { title, onclose, children, busy = false }: { title: string; onclose: () => void; children: Snippet; busy?: boolean } = $props()
</script>

<div class="backdrop" role="presentation" onkeydown={(e) => {
  if (e.key === 'Escape') {
    e.preventDefault()
    e.stopPropagation()
    if (!busy) onclose()
  }
}}>
  <div class="dialog" role="dialog" aria-modal="true" aria-label={title} {@attach trap}>
    <header>
      <h2>{title}</h2>
      <button class="btn small" disabled={busy} onclick={onclose}>{tr`Schließen`}</button>
    </header>
    {@render children()}
  </div>
</div>

<style>
  .backdrop { position: fixed; inset: 0; z-index: 70; display: grid; place-items: center; background: rgb(8 9 12 / 55%); backdrop-filter: blur(2px); }
  .dialog {
    width: min(880px, 96vw); height: min(710px, 94vh); display: flex; flex-direction: column; overflow: hidden;
    background: var(--surface-1); color: var(--text-1); border-radius: var(--r-lg); border: 1px solid var(--border);
    box-shadow: var(--shadow-1); font-size: var(--fs-13);
  }
  header { display: flex; align-items: center; justify-content: space-between; padding: 12px 16px; gap: 12px; border-bottom: 1px solid var(--border); }
  h2 { margin: 0; font-size: var(--fs-16); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
</style>
