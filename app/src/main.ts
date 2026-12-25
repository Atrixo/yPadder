import { mount } from 'svelte'
import '@fontsource-variable/inter'
import '@fontsource/jetbrains-mono/400.css'
import '@fontsource/jetbrains-mono/500.css'
import '../../design/tokens.css'
import './app.css'
import App from './App.svelte'
import Osk from './lib/Osk.svelte'
import Overlay from './lib/Overlay.svelte'
import { applyTheme } from './lib/theme'

document.documentElement.classList.toggle('game-overlay', location.hash === '#overlay')
applyTheme()
window.addEventListener('storage', () => applyTheme())

const app = mount(location.hash === '#overlay' ? Overlay : location.hash === '#osk' ? Osk : App, {
  target: document.getElementById('app')!,
})

export default app
