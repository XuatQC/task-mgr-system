<template>
  <div class="lang-switch" role="group" :aria-label="t('settings.lang')">
    <button
      type="button"
      :class="{ active: locale === 'ja' }"
      @click="setLocale('ja')"
    >
      JP
    </button>
    <button
      type="button"
      :class="{ active: locale === 'vi' }"
      @click="setLocale('vi')"
    >
      VN
    </button>
  </div>
</template>

<script setup lang="ts">
import { useI18n } from 'vue-i18n'

const { locale, t } = useI18n()

function setLocale(l: 'ja' | 'vi') {
  locale.value = l
  try {
    localStorage.setItem('locale', l)
  } catch {
    // localStorage may be unavailable (e.g. tests) — ignore.
  }
}
</script>

<style scoped>
.lang-switch {
  display: inline-flex;
  border: 1px solid var(--border-strong);
  border-radius: var(--radius-sm);
  overflow: hidden;
}
.lang-switch button {
  border: none;
  background: var(--surface);
  color: var(--text-muted);
  padding: 0.4rem 0.7rem;
  font-size: var(--fs-sm);
  font-weight: 600;
  cursor: pointer;
  border-radius: 0;
}
.lang-switch button + button {
  border-left: 1px solid var(--border);
}
.lang-switch button.active {
  background: var(--primary);
  color: #fff;
}
</style>
