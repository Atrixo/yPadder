<script lang="ts">
  import { backendLabel } from './labels'
  import RadialWheel from './RadialWheel.svelte'
  import type { MenuView } from './radial'

  let { menu }: { menu: MenuView | null } = $props()
</script>

{#if menu}
  <div class="radial">
    <RadialWheel menu={{ ...menu, labels: menu.labels.map(backendLabel) }} />
  </div>
{/if}

<style>
  .radial {
    position: fixed;
    top: 50%;
    left: 50%;
    transform: translate(-50%, -50%);
    width: min(60vmin, 520px);
    filter: drop-shadow(0 10px 24px #0007);
    pointer-events: none;
  }
</style>
