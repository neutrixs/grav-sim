import { mount } from 'svelte'
import '@fontsource-variable/space-grotesk'
import '@fontsource-variable/inter'
import './styles/tokens.css'
import './styles/base.css'
import './styles/ui.css'
import App from './App.svelte'
import init from '../pkg'

// load + instantiate the .wasm before any component calls into Rust
await init()

const app = mount(App, {
  target: document.getElementById('app')!,
})

export default app
