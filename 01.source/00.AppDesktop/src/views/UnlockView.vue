<template>
  <main class="unlock">
    <div class="card">
      <div class="lock-mark" aria-hidden="true">🔒</div>
      <h1>{{ store.initialized ? t('unlock.enterTitle') : t('unlock.setupTitle') }}</h1>
      <p class="subtitle">
        {{ store.initialized ? app : t('unlock.setupDesc') }}
      </p>

      <form @submit.prevent="onSubmit">
        <div class="field">
          <span class="field-label">{{ t('unlock.password') }}</span>
          <input v-model="password" type="password" required />
        </div>

        <div v-if="!store.initialized" class="field">
          <span class="field-label">{{ t('unlock.confirm') }}</span>
          <input v-model="confirm" type="password" required />
        </div>

        <p v-if="error" class="error">{{ error }}</p>

        <button type="submit" class="btn btn-primary submit" :disabled="!password">
          {{ store.initialized ? t('unlock.unlock') : t('unlock.create') }}
        </button>
      </form>
    </div>
  </main>
</template>

<script setup lang="ts">
import { ref, computed, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import { useAuthStore } from '../stores/auth'

const { t } = useI18n()
const router = useRouter()
const store = useAuthStore()

const password = ref('')
const confirm = ref('')
const error = ref('')
const app = computed(() => t('app.name'))

onMounted(() => {
  store.checkState()
})

async function onSubmit() {
  error.value = ''
  try {
    if (store.initialized) {
      await store.doUnlock(password.value)
    } else {
      if (password.value.length < 8) {
        error.value = t('unlock.tooShort')
        return
      }
      if (password.value !== confirm.value) {
        error.value = t('changePw.mismatch')
        return
      }
      await store.doSetup(password.value)
    }
    router.push('/')
  } catch {
    error.value = t('unlock.wrong')
  }
}
</script>

<style scoped>
.unlock {
  min-height: 100vh;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 1.5rem;
  background: var(--bg);
}
.card {
  width: 400px;
  max-width: 100%;
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius-lg);
  box-shadow: var(--shadow-md);
  padding: 2.5rem 2rem;
  text-align: center;
}
.lock-mark {
  width: 68px;
  height: 68px;
  margin: 0 auto 1.25rem;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 1.9rem;
  background: var(--primary-weak);
  border-radius: 50%;
}
.card h1 {
  font-size: var(--fs-xl);
}
.subtitle {
  margin: 0.4rem 0 1.75rem;
  color: var(--text-muted);
  font-size: var(--fs-base);
}
form {
  display: flex;
  flex-direction: column;
  gap: 1.1rem;
  text-align: left;
}
.error {
  color: var(--danger);
  margin: 0;
  font-size: var(--fs-sm);
}
.submit {
  margin-top: 0.25rem;
  width: 100%;
}
</style>
