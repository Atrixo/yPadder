import { defineConfig } from 'vite'
import { svelte } from '@sveltejs/vite-plugin-svelte'

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: {
    port: 5173,
    strictPort: true,
    fs: { allow: ['.', '../library', '../design/tokens.css', '../LICENSE-MIT', '../LICENSE-APACHE', '../THIRD-PARTY-NOTICES.txt'] },
  },
  build: {
    target: 'es2022',
  },
})
