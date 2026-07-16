<template>
  <AppShell>
    <header class="topbar">
      <div><h1>{{ t('settings.title') }}</h1><div class="meta">{{ t('settings.subtitle') }}</div></div>
    </header>

    <div class="content">
      <p v-if="!auth.unlocked" class="note warn" style="margin-bottom:16px"><span class="i">🔒</span><span>{{ t('unlock.enterTitle') }}</span></p>
      <p v-if="toast" class="note" style="margin-bottom:16px"><span class="i">✓</span><span>{{ toast }}</span></p>

      <div class="set-wrap">
        <nav class="set-nav">
          <div v-for="p in panels" :key="p.key" class="sn" :class="{ active: panel === p.key }" @click="panel = p.key">
            <span class="ic">{{ p.icon }}</span> {{ p.label }}
          </div>
        </nav>

        <div>
          <!-- GENERAL -->
          <section v-show="panel === 'general'">
            <div class="card">
              <div class="card-h">{{ t('settings.appearance') }}</div>
              <div class="card-b">
                <div class="row">
                  <div><div class="lbl">{{ t('settings.lang') }}</div><div class="d">{{ t('settings.langDesc') }}</div></div>
                  <div class="seg">
                    <button :class="{ on: locale === 'vi' }" @click="setLocale('vi')">{{ t('settings.tiengViet') }}</button>
                    <button :class="{ on: locale === 'ja' }" @click="setLocale('ja')">{{ t('settings.japanese') }}</button>
                    <button disabled title="TODO">{{ t('settings.english') }}</button>
                  </div>
                </div>
                <div class="row">
                  <div><div class="lbl">{{ t('settings.theme') }}</div><div class="d">{{ t('settings.themeDesc') }}</div></div>
                  <div class="seg">
                    <button :class="{ on: settings.settings.theme === 'system' }" @click="onTheme('system')">{{ t('settings.system') }}</button>
                    <button :class="{ on: settings.settings.theme === 'light' }" @click="onTheme('light')">{{ t('settings.light') }}</button>
                    <button :class="{ on: settings.settings.theme === 'dark' }" @click="onTheme('dark')">{{ t('settings.dark') }}</button>
                  </div>
                </div>
                <div class="row">
                  <div><div class="lbl">{{ t('settings.tzDefault') }}</div><div class="d">{{ t('settings.tzDesc') }}</div></div>
                  <input class="input" v-model="tzInput" @change="onTimezone" />
                </div>
              </div>
            </div>

            <div class="card">
              <div class="card-h">{{ t('settings.startup') }}</div>
              <div class="card-b">
                <div class="row"><div><div class="lbl">{{ t('settings.autostart') }}</div><div class="d">{{ t('settings.autostartDesc') }}</div></div><button class="switch" :class="{ off: !autostartOn }" @click="toggleAutostart"></button></div>
                <div class="row"><div><div class="lbl">{{ t('settings.tray') }}</div><div class="d">{{ t('settings.trayDesc') }}</div></div><button class="switch" :class="{ off: !settings.settings.tray_enabled }" @click="onTray"></button></div>
                <!-- Applied on next app start; live cadence reload is out of scope (Plan F / scheduler). -->
                <div class="row"><div><div class="lbl">{{ t('settings.pollLabel') }}</div><div class="d">{{ t('settings.pollDesc') }}</div></div><input class="input" type="number" min="1" v-model.number="pollInput" @change="onPoll" style="min-width:100px" /></div>
              </div>
            </div>

            <!-- Master password (real) -->
            <div class="card">
              <div class="card-h">{{ t('settings.changePw') }}</div>
              <div class="card-b">
                <form class="pw-form" @submit.prevent="onChangePw">
                  <div class="field"><label>{{ t('changePw.current') }}</label><input v-model="pw.current" type="password" required /></div>
                  <div class="field"><label>{{ t('changePw.new') }}</label><input v-model="pw.next" type="password" required /></div>
                  <div class="field"><label>{{ t('changePw.confirm') }}</label><input v-model="pw.confirm" type="password" required /></div>
                  <p v-if="pwError" class="pw-error">{{ pwError }}</p>
                  <button type="submit" class="btn primary">{{ t('changePw.submit') }}</button>
                </form>
              </div>
            </div>
          </section>

          <!-- AI PROVIDER (visual — TODO backend) -->
          <section v-show="panel === 'ai'">
            <!-- TODO(backend): AI provider config, keychain-stored API key, DPA/PII flags, monthly budget — no commands yet. -->
            <div class="card">
              <div class="card-h">{{ t('settings.aiProvider') }}</div>
              <div class="card-b">
                <div class="row"><div><div class="lbl">{{ t('settings.provider') || 'Provider' }}</div><div class="d">{{ t('settings.aiProviderDesc') }}</div></div>
                  <div class="seg"><button class="on">Claude</button><button>OpenAI</button><button>Ollama</button></div></div>
                <div class="row"><div><div class="lbl">{{ t('settings.model') }}</div><div class="d">{{ t('settings.modelDesc') }}</div></div><input class="input mono" value="claude-opus-4-8" /></div>
                <div class="row"><div style="flex:1"><div class="lbl">{{ t('settings.apiKey') }}</div><div class="d">{{ t('settings.apiKeyDesc') }}</div>
                  <div class="secret" style="margin-top:8px"><span>🔐</span> keychain://ai/api-key <span class="ok">{{ t('connectors.cfgSaved') }}</span></div></div>
                  <button class="btn">{{ t('settings.changeKey') }}</button></div>
                <div class="row"><div><div class="lbl">{{ t('settings.dpa') }}</div><div class="d">{{ t('settings.dpaDesc') }}</div></div><button class="switch" :class="{ off: !sw.dpa }" @click="sw.dpa = !sw.dpa"></button></div>
                <div class="row"><div><div class="lbl">{{ t('settings.pii') }}</div><div class="d">{{ t('settings.piiDesc') }}</div></div><button class="switch" :class="{ off: !sw.pii }" @click="sw.pii = !sw.pii"></button></div>
              </div>
            </div>
            <div class="card">
              <div class="card-h">{{ t('settings.budget') }}</div>
              <div class="card-b">
                <div class="row"><div><div class="lbl">{{ t('settings.budgetCap') }}</div><div class="d">{{ t('settings.budgetCapDesc') }}</div></div><input class="input" value="$20.00" style="min-width:120px" /></div>
                <div class="row"><div style="flex:1"><div class="lbl">{{ t('settings.usedThisMonth') }}</div><div class="d">$8.40 / $20.00</div><div class="bar"><i></i></div></div><span class="prov">🤖 Claude</span></div>
              </div>
            </div>
          </section>

          <!-- WORKING CALENDAR (visual — TODO backend) -->
          <section v-show="panel === 'calendar'">
            <!-- TODO(backend): working calendar (business hours + JP/VN holiday sets) feeds reminder business-day math — not implemented. -->
            <div class="card">
              <div class="card-h">{{ t('settings.workingCal') }}</div>
              <div class="card-b">
                <div class="row"><div><div class="lbl">{{ t('settings.workHours') }}</div><div class="d">{{ t('settings.workHoursDesc') }}</div></div>
                  <div style="display:flex;gap:8px"><input class="input" value="09:00" style="min-width:80px" /><span style="align-self:center">→</span><input class="input" value="18:00" style="min-width:80px" /></div></div>
                <div class="row"><div><div class="lbl">{{ t('settings.jpHolidays') }}</div><div class="d">{{ t('settings.jpHolidaysDesc') }}</div></div><button class="switch" :class="{ off: !sw.jp }" @click="sw.jp = !sw.jp"></button></div>
                <div class="row"><div><div class="lbl">{{ t('settings.vnHolidays') }}</div><div class="d">{{ t('settings.vnHolidaysDesc') }}</div></div><button class="switch" :class="{ off: !sw.vn }" @click="sw.vn = !sw.vn"></button></div>
                <div class="row"><div><div class="lbl">{{ t('settings.calRefresh') }}</div><div class="d">{{ t('settings.calRefreshDesc') }}</div></div>
                  <div class="seg"><button>{{ t('settings.manual') }}</button><button class="on">{{ t('settings.yearly') }}</button></div></div>
              </div>
            </div>
          </section>

          <!-- CHANNELS (visual — TODO backend) -->
          <section v-show="panel === 'channels'">
            <!-- TODO(backend): reminder delivery channels (OS toast + Slack webhook) not implemented. -->
            <div class="card">
              <div class="card-h">{{ t('settings.channelsTitle') }}</div>
              <div class="card-b">
                <div class="row"><div><div class="lbl">{{ t('settings.osNotif') }}</div><div class="d">{{ t('settings.osNotifDesc') }}</div></div><button class="switch" :class="{ off: !sw.os }" @click="sw.os = !sw.os"></button></div>
                <div class="row"><div style="flex:1"><div class="lbl">{{ t('settings.slackWebhook') }}</div><div class="d">{{ t('settings.slackWebhookDesc') }}</div>
                  <input class="input mono" style="margin-top:8px;width:100%;min-width:0" value="https://hooks.slack.com/services/•••••••" /></div></div>
                <div class="row"><div><div class="lbl">{{ t('settings.defaultChannel') }}</div><div class="d">{{ t('settings.defaultChannelDesc') }}</div></div><input class="input" value="#proj-alerts" /></div>
              </div>
              <div class="card-b" style="padding-top:0"><div class="note warn"><span class="i">⚠</span><span>{{ t('settings.channelsNote') }}</span></div></div>
            </div>
          </section>

          <!-- DATA -->
          <section v-show="panel === 'data'">
            <div class="card">
              <div class="card-h">{{ t('settings.dataLocal') }}</div>
              <div class="card-b">
                <div class="row"><div><div class="lbl">{{ t('settings.database') }}</div><div class="d mono">{{ settings.dbPath || '—' }}</div><div class="d">{{ t('settings.dbSize') }}: {{ dbSizeLabel }}</div></div><button class="btn" @click="settings.openFolder()">{{ t('settings.openFolder') }}</button></div>
                <div class="row"><div><div class="lbl">{{ t('settings.backupDb') }}</div><div class="d">{{ t('settings.backupDbDesc') }}</div></div><button class="btn" @click="onBackup">{{ t('settings.backupNow') }}</button></div>
                <div class="row"><div><div class="lbl">{{ t('settings.clearCache') }}</div><div class="d">{{ t('settings.clearCacheDesc') }}</div></div><button class="btn danger" @click="onClearCache">{{ t('settings.clearBtn') }}</button></div>
              </div>
            </div>
          </section>

          <!-- ABOUT -->
          <section v-show="panel === 'about'">
            <div class="card">
              <div class="card-h">{{ t('settings.about') }}</div>
              <div class="card-b">
                <div class="row"><div><div class="lbl">{{ t('settings.version') }}</div><div class="d mono">Task Manager Desktop 0.1.0 (MVP) · Tauri</div></div><button class="btn">{{ t('settings.checkUpdate') }}</button></div>
                <div class="row"><div><div class="lbl">{{ t('settings.autoUpdate') }}</div><div class="d">{{ t('settings.autoUpdateDesc') }}</div></div><button class="switch" :class="{ off: !sw.autoUpdate }" @click="sw.autoUpdate = !sw.autoUpdate"></button></div>
                <div class="row"><div><div class="lbl">{{ t('settings.license') }}</div><div class="d">SSV · © 2026</div></div></div>
              </div>
            </div>
          </section>
        </div>
      </div>
    </div>
  </AppShell>
</template>

<script setup lang="ts">
import { ref, reactive, computed, onMounted } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import AppShell from '../components/AppShell.vue'
import { useSourcesStore } from '../stores/sources'
import { useAuthStore } from '../stores/auth'
import { useSettingsStore } from '../stores/settings'
import { changeMasterPassword } from '../api/sources'
import { enable, isEnabled, disable } from '@tauri-apps/plugin-autostart'
import { save, confirm } from '@tauri-apps/plugin-dialog'

const { t, locale } = useI18n()
const router = useRouter()
const sources = useSourcesStore()
const auth = useAuthStore()
const settings = useSettingsStore()

const panel = ref<'general' | 'ai' | 'calendar' | 'channels' | 'data' | 'about'>('general')
const panels = computed(() => [
  { key: 'general' as const, icon: '⚙', label: t('settings.navGeneral') },
  { key: 'ai' as const, icon: '🤖', label: t('settings.navAi') },
  { key: 'calendar' as const, icon: '📅', label: t('settings.navCalendar') },
  { key: 'channels' as const, icon: '📡', label: t('settings.navChannels') },
  { key: 'data' as const, icon: '💾', label: t('settings.navData') },
  { key: 'about' as const, icon: 'ℹ️', label: t('settings.navAbout') },
])

const tzInput = ref('Asia/Tokyo')
const pollInput = ref(15)
const autostartOn = ref(false)
const sw = reactive({
  dpa: true,
  pii: true,
  jp: true,
  vn: false,
  os: true,
  slack: true,
  autoUpdate: true,
})

const toast = ref('')
const pw = reactive({ current: '', next: '', confirm: '' })
const pwError = ref('')

const dbSizeLabel = computed(() => {
  const b = settings.dbSize
  if (b < 1024) return `${b} B`
  if (b < 1024 * 1024) return `${(b / 1024).toFixed(1)} KB`
  if (b < 1024 * 1024 * 1024) return `${(b / (1024 * 1024)).toFixed(1)} MB`
  return `${(b / (1024 * 1024 * 1024)).toFixed(1)} GB`
})

async function setLocale(l: 'vi' | 'ja') {
  await settings.setLanguage(l)
}
function flash(msg: string) {
  toast.value = msg
  setTimeout(() => {
    if (toast.value === msg) toast.value = ''
  }, 3000)
}
async function onTheme(v: 'system' | 'light' | 'dark') {
  await settings.setTheme(v)
  flash(t('settings.saved'))
}
async function onTimezone() {
  await settings.setTimezone(tzInput.value)
  flash(t('settings.saved'))
}
async function onPoll() {
  const n = Math.max(1, Math.floor(Number(pollInput.value) || 15))
  pollInput.value = n
  await settings.setPollMinutes(n)
  flash(t('settings.saved'))
}
async function onTray() {
  await settings.setTrayEnabled(!settings.settings.tray_enabled)
  flash(t('settings.saved'))
}
async function toggleAutostart() {
  try {
    if (autostartOn.value) { await disable(); autostartOn.value = false }
    else { await enable(); autostartOn.value = true }
  } catch (e) { flash(String(e)) }
}

async function onBackup() {
  try {
    const ts = new Date().toISOString().replace(/[:.]/g, '-')
    const path = await save({ defaultPath: `tasks-backup-${ts}.db`, filters: [{ name: 'SQLite', extensions: ['db'] }] })
    if (!path) return
    await settings.backup(path)
    flash(t('settings.backupDone'))
  } catch (e) { flash(String(e)) }
}
async function onClearCache() {
  try {
    if (!(await confirm(t('settings.clearCacheConfirm')))) return
    const n = await settings.runClearCache(90)
    await settings.loadDbInfo()
    flash(t('settings.clearCacheDone', { n }))
  } catch (e) { flash(String(e)) }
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
    if (String(e).toLowerCase().includes('locked')) {
      router.push('/unlock')
      return
    }
    pwError.value = String(e).toLowerCase().includes('crypto') ? t('changePw.wrong') : String(e)
  }
}

onMounted(async () => {
  tzInput.value = settings.settings.timezone
  pollInput.value = settings.settings.poll_minutes
  try { autostartOn.value = await isEnabled() } catch { /* autostart state optional */ }
  await auth.checkState()
  if (auth.unlocked) await sources.load()
  await settings.load()
  try { await settings.loadDbInfo() } catch { /* db info optional */ }
  tzInput.value = settings.settings.timezone
  pollInput.value = settings.settings.poll_minutes
})
</script>

<style scoped>
.set-wrap {
  display: grid;
  grid-template-columns: 212px 1fr;
  gap: 24px;
  max-width: 920px;
}
.set-nav {
  display: flex;
  flex-direction: column;
  gap: 2px;
  position: sticky;
  top: 0;
  height: max-content;
}
.sn {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 12px;
  border-radius: 8px;
  color: var(--text-2);
  font-size: 13.5px;
  font-weight: 550;
  cursor: pointer;
}
.sn:hover {
  background: var(--gray-weak);
  color: var(--text);
}
.sn.active {
  background: var(--brand-weak);
  color: var(--brand);
  font-weight: 650;
}
.sn .ic {
  width: 18px;
  text-align: center;
}
.card .card-b {
  padding: 8px 16px 16px;
}
.row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 16px;
  padding: 13px 0;
  border-bottom: 1px solid var(--border);
}
.row:last-child {
  border-bottom: none;
}
.row .lbl {
  font-weight: 600;
  font-size: 13px;
}
.row .d {
  font-size: 11.5px;
  color: var(--text-3);
  margin-top: 2px;
  max-width: 420px;
}
.secret {
  display: flex;
  align-items: center;
  gap: 8px;
  font-size: 12px;
  color: var(--text-2);
  background: var(--green-weak);
  padding: 8px 11px;
  border-radius: 8px;
}
.secret .ok {
  margin-left: auto;
  color: var(--green);
  font-weight: 600;
}
.prov {
  display: inline-flex;
  align-items: center;
  gap: 7px;
  font-size: 12px;
  font-weight: 600;
  background: var(--purple-weak);
  color: var(--purple);
  padding: 6px 11px;
  border-radius: 8px;
}
.bar {
  height: 8px;
  background: var(--gray-weak);
  border-radius: 20px;
  overflow: hidden;
  max-width: 300px;
  margin-top: 6px;
}
.bar > i {
  display: block;
  height: 100%;
  width: 42%;
  background: linear-gradient(90deg, var(--brand), var(--purple));
  border-radius: 20px;
}
.pw-form {
  display: flex;
  flex-direction: column;
  gap: 1rem;
  max-width: 420px;
  padding-top: 8px;
}
.pw-error {
  color: var(--red);
  margin: 0;
  font-size: var(--fs-sm);
}
</style>
