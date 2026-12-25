import { test as base } from '@playwright/test'
export { expect, type Locator, type Page } from '@playwright/test'

export const test = base.extend({
  locale: 'de-DE',
  storageState: async ({ baseURL }, use) => {
    if (!baseURL) throw new Error('The German language fixture requires a base URL.')
    await use({
      cookies: [],
      origins: [{ origin: new URL(baseURL).origin, localStorage: [{ name: 'ypadder.lang', value: 'de' }] }],
    })
  },
})
