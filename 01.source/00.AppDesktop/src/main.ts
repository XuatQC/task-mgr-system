import './styles/theme.css'
import { createApp } from 'vue'
import { createPinia } from 'pinia'
import App from './App.vue'
import router from './router'
import i18n from './i18n'
import { useSettingsStore } from './stores/settings'

const app = createApp(App)
const pinia = createPinia()

app.use(pinia)
app.use(i18n)
app.use(router)

// Load persisted settings and apply theme/locale/timezone before mount.
useSettingsStore(pinia).load().finally(() => {
  app.mount('#app')
})
