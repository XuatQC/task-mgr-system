<template>
  <main class="settings">
    <header class="settings-head">
      <button type="button" class="btn btn-ghost" @click="router.push('/')">
        ← {{ t('settings.back') }}
      </button>
      <h1>{{ t('settings.title') }}</h1>
      <div class="spacer"></div>
      <LangSwitch />
    </header>

    <p v-if="!auth.unlocked" class="locked-banner">
      🔒 {{ t('unlock.enterTitle') }}
    </p>

    <p v-if="toast" class="toast">{{ toast }}</p>

    <section class="cards">
      <SourceCard
        v-for="s in SOURCES"
        :key="s"
        :source="s"
        :config="sources.configs[s] || {}"
        :has-secret="sources.hasSecret[s] ?? false"
        :enabled="sources.statusFor(s)?.enabled ?? false"
        :last-synced="sources.statusFor(s)?.last_synced_at ?? null"
        :last-error="sources.statusFor(s)?.last_error ?? null"
        :test-result="sources.testResult[s] ?? null"
        :error="sources.errors[s] ?? ''"
        @save="onSave"
        @test="onTest(s)"
        @connect-google="onConnectGoogle"
      />
    </section>

    <section class="pw-section">
      <h2>{{ t('settings.changePw') }}</h2>
      <form class="pw-form" @submit.prevent="onChangePw">
        <div class="field">
          <span class="field-label">{{ t('changePw.current') }}</span>
          <input v-model="pw.current" type="password" required />
        </div>
        <div class="field">
          <span class="field-label">{{ t('changePw.new') }}</span>
          <input v-model="pw.next" type="password" required />
        </div>
        <div class="field">
          <span class="field-label">{{ t('changePw.confirm') }}</span>
          <input v-model="pw.confirm" type="password" required />
        </div>
        <p v-if="pwError" class="pw-error">{{ pwError }}</p>
        <button type="submit" class="btn btn-primary">{{ t('changePw.submit') }}</button>
      </form>
    </section>
  </main>
</template>

<script setup lang="ts">
import { ref, reactive, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import { useSourcesStore, SOURCES } from '../stores/sources'
import { useAuthStore } from '../stores/auth'
import { changeMasterPassword, connectGoogle, type SaveSourcePayload } from '../api/sources'
import SourceCard from '../components/SourceCard.vue'
import LangSwitch from '../components/LangSwitch.vue'

const { t } = useI18n()
const router = useRouter()
const sources = useSourcesStore()
const auth = useAuthStore()

const toast = ref('')
const pw = reactive({ current: '', next: '', confirm: '' })
const pwError = ref('')

function flash(msg: string) {
  toast.value = msg
  setTimeout(() => {
    if (toast.value === msg) toast.value = ''
  }, 3000)
}

async function onSave(payload: SaveSourcePayload) {
  try {
    await sources.save(payload)
    flash(t('settings.tested'))
  } catch (e) {
    handleErr(e)
  }
}

async function onTest(source: string) {
  try {
    await sources.test(source)
    flash(t('settings.tested'))
  } catch (e) {
    handleErr(e)
  }
}

async function onConnectGoogle(clientId: string, clientSecret: string) {
  try {
    await connectGoogle(clientId, clientSecret)
    await sources.load()
    flash(t('settings.tested'))
  } catch (e) {
    handleErr(e)
  }
}

async function onChangePw() {
  pwError.value = ''
  if (pw.next !== pw.confirm) {
    pwError.value = t('changePw.mismatch')
    return
  }
  try {
    await changeMasterPassword(pw.current, pw.next)
    pw.current = pw.next = pw.confirm = ''
    flash(t('changePw.success'))
  } catch (e) {
    pwError.value = String(e).toLowerCase().includes('crypto')
      ? t('changePw.wrong')
      : String(e)
  }
}

function handleErr(e: unknown) {
  if (String(e).toLowerCase().includes('locked')) {
    router.push('/unlock')
  } else {
    flash(String(e))
  }
}

onMounted(async () => {
  await auth.checkState()
  if (auth.unlocked) await sources.load()
})
</script>

<style scoped>
.settings {
  max-width: 820px;
  margin: 0 auto;
  padding: 2rem 1.5rem 4rem;
}
.settings-head {
  display: flex;
  align-items: center;
  gap: 1rem;
  margin-bottom: 1.5rem;
}
.settings-head h1 {
  font-size: var(--fs-xl);
}
.spacer {
  flex: 1;
}
.locked-banner {
  background: var(--warn-weak);
  color: var(--warn-weak-text);
  padding: 0.75rem 1rem;
  border-radius: var(--radius);
  font-weight: 600;
}
.toast {
  background: var(--primary-weak);
  color: var(--primary-weak-text);
  padding: 0.75rem 1rem;
  border-radius: var(--radius);
  font-weight: 600;
}
.cards {
  display: flex;
  flex-direction: column;
  gap: 1.25rem;
}
.pw-section {
  margin-top: 2.5rem;
}
.pw-section h2 {
  font-size: var(--fs-lg);
  margin-bottom: 1rem;
}
.pw-form {
  display: flex;
  flex-direction: column;
  gap: 1rem;
  max-width: 420px;
}
.pw-error {
  color: var(--danger);
  margin: 0;
  font-size: var(--fs-sm);
}
</style>
