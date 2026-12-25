import { defineConfig } from '@playwright/test'

declare const process: { env: Record<string, string | undefined> }
const port = Number(process.env.YPADDER_TEST_PORT ?? 5187)
const baseURL = `http://127.0.0.1:${port}`

export default defineConfig({
  testDir: './tests',
  use: { baseURL, locale: 'en-US' },
  webServer: {
    command: `npm run dev -- --host 127.0.0.1 --port ${port} --strictPort`,
    url: baseURL,
  },
})
