import { createI18n } from 'vue-i18n'
import ja from './ja'
import vi from './vi'

function savedLocale(): 'ja' | 'vi' {
  try {
    const l = localStorage.getItem('locale')
    if (l === 'ja' || l === 'vi') return l
  } catch {
    // ignore — localStorage unavailable
  }
  return 'ja'
}

export const i18n = createI18n({
  legacy: false,
  locale: savedLocale(),
  fallbackLocale: 'ja',
  messages: { ja, vi },
})

export default i18n
