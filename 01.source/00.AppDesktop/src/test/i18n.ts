import { createI18n } from 'vue-i18n'
import ja from '../i18n/ja'
import vi from '../i18n/vi'

/** Shared vue-i18n instance for component tests. */
export const i18n = createI18n({
  legacy: false,
  locale: 'vi',
  fallbackLocale: 'ja',
  messages: { ja, vi },
})

export default i18n
