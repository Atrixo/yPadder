<script lang="ts">
  let { size }: { size: number } = $props()
</script>

<svg viewBox="0 0 64 64" width={size} height={size} aria-hidden="true">
  <rect width="64" height="64" rx="15" fill="#6d5cff" />
  <path d="M21 21 L32 34 L43 21 M32 34 V42" fill="none" stroke="#fff" stroke-opacity="0.55" stroke-width="4" stroke-linecap="round" stroke-linejoin="round" />
  <path d="M21 14 V28 M14 21 H28" fill="none" stroke="#fff" stroke-width="6" stroke-linecap="round" />
  <circle cx="43" cy="21" r="7.5" fill="#3ee0ff" />
  <rect x="23" y="40" width="18" height="14" rx="4.5" fill="#fff" />
</svg>
