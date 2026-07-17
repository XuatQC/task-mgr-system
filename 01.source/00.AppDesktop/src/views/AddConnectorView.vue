<script setup lang="ts">
import { ref, reactive, computed } from 'vue'
import { RouterLink, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { useSourcesStore, type SourceId } from '../stores/sources'
import { syncNow } from '../api/sync'
import { connectGoogle, type SaveSourcePayload } from '../api/sources'
import { formatDateTime } from '../utils/datetime'

const { t } = useI18n()
const router = useRouter()
const sources = useSourcesStore()

const MAX = 5
const cur = ref(1)
const busy = ref(false)

// Step 1 — source picker
const selectedSrc = ref<SourceId>('backlog')

// Step 2 — per-source credential fields (no defaults; nothing persisted locally)
const fields = reactive({
  space_url: '',
  api_token: '',
  github_token: '',
  client_id: '',
  client_secret: '',
})

// Step 5
const syncing = ref(false)
const syncError = ref('')

function pollMinutes(): number {
  const n = Number(poll.value)
  return Number.isFinite(n) && n > 0 ? n : 15
}

// Build the backend payload for the selected source.
function buildPayload(enabled: boolean): SaveSourcePayload {
  const src = selectedSrc.value
  if (src === 'backlog') {
    return {
      source: 'backlog',
      enabled,
      config_json: JSON.stringify({ space_url: fields.space_url, poll_minutes: pollMinutes() }),
      secret: fields.api_token || null,
    }
  }
  if (src === 'github') {
    return {
      source: 'github',
      enabled,
      config_json: JSON.stringify({ poll_minutes: pollMinutes() }),
      secret: fields.github_token || null,
    }
  }
  // google — token provisioned by connect_google_cmd; keep it with secret:null
  return {
    source: 'google',
    enabled,
    config_json: JSON.stringify({ client_id: fields.client_id, poll_minutes: pollMinutes() }),
    secret: null,
  }
}

function routeIfLocked(e: unknown): boolean {
  if (String(e).toLowerCase().includes('locked')) {
    router.push('/unlock')
    return true
  }
  return false
}

const connResult = computed(() => sources.testResult[selectedSrc.value] ?? null)
const connError = computed(() => sources.errors[selectedSrc.value] ?? '')

// Cannot leave step 2 until the source's connection test has passed
// (Google passes once connect_google_cmd succeeds — see Task 5).
const canNext = computed(() => {
  if (cur.value === 2) return sources.testResult[selectedSrc.value] === 'ok'
  return true
})

// Persist creds (backend test reads saved config/secret) then run the test.
async function testConnection() {
  if (busy.value) return
  busy.value = true
  try {
    await sources.save(buildPayload(false))
    await sources.test(selectedSrc.value) // sets testResult/errors; rethrows on fail
  } catch (e) {
    // test() populates testResult/errors itself, but a save() failure (before
    // test runs) leaves testResult null so the error span wouldn't render.
    // Surface any non-locked failure as an explicit 'error' result.
    if (!routeIfLocked(e)) {
      sources.testResult[selectedSrc.value] = 'error'
      sources.errors[selectedSrc.value] = String(e)
    }
  } finally {
    busy.value = false
  }
}

// Google OAuth: connect_google_cmd runs the OAuth flow in the Rust core and
// persists the refresh/access token as the source secret. On success we mark
// the source's testResult 'ok' so step-2 gating (canNext) passes; the later
// step-5 save uses secret:null to keep that stored token.
async function onConnectGoogle() {
  if (busy.value) return
  busy.value = true
  try {
    await connectGoogle(fields.client_id.trim(), fields.client_secret.trim())
    await sources.load()
    sources.testResult['google'] = 'ok'
    sources.errors['google'] = ''
  } catch (e) {
    if (!routeIfLocked(e)) sources.errors['google'] = String(e)
  } finally {
    busy.value = false
  }
}

// Step 3 — projects
// Informational only — project selection is not yet persisted (no backend command to enumerate/persist projects).
const projects = ref([
  { on: true, name: 'PROJ_A — Core Platform', key: 'CORE', cnt: '~420 task' },
  { on: true, name: 'PROJ_B — Mobile App', key: 'MOB', cnt: '~260 task' },
  { on: false, name: 'PROJ_C — Internal Tools', key: 'TOOL', cnt: '~158 task' },
])

// Step 4 — options
const poll = ref('5')
const saveRaw = ref(true)
const redaction = ref(true)
const notifyNew = ref(true)

// Step 5 — progress
const done = ref(false)

const lastSyncedAt = computed(() => sources.statusFor(selectedSrc.value)?.last_synced_at ?? null)

// Real initial sync: commit enabled config, sync, then read back status.
async function startSync() {
  done.value = false
  syncError.value = ''
  syncing.value = true
  try {
    await sources.save(buildPayload(true)) // enable + persist poll_minutes
    await syncNow()
    await sources.loadStatus()
    const row = sources.statusFor(selectedSrc.value)
    if (row?.last_error) syncError.value = row.last_error
    else done.value = true
  } catch (e) {
    if (!routeIfLocked(e)) syncError.value = String(e)
  } finally {
    syncing.value = false
  }
}

function go(d: number) {
  const next = Math.min(MAX, Math.max(1, cur.value + d))
  cur.value = next
  if (next === 5) void startSync()
}

async function finish() {
  await sources.load() // warm the store before ConnectorsView reads it
  router.push('/connectors')
}
</script>

<template>
  <div class="ac-root">
    <RouterLink class="back" to="/connectors">← {{ t('wizard.subtitle') }}</RouterLink>

    <div class="wizard">
      <!-- Stepper -->
      <div class="steps">
        <h2>{{ t('wizard.title') }}</h2>
        <div class="sub">{{ t('wizard.subtitle') }}</div>
        <div
          v-for="n in 5"
          :key="n"
          class="step"
          :class="{ active: n === cur, done: n < cur }"
        >
          <div class="n">
            <span class="num">{{ n }}</span><span class="chk">✓</span>
          </div>
          <div class="t">
            {{ t('wizard.step' + n) }}<small>{{ t('wizard.step' + n + 'sub') }}</small>
          </div>
        </div>
      </div>

      <!-- Body -->
      <div class="body">
        <div class="body-main">
          <!-- STEP 1 -->
          <div v-show="cur === 1" class="pane">
            <h3>{{ t('wizard.s1title') }}</h3>
            <p class="lead">{{ t('wizard.s1lead') }}</p>
            <div class="src-grid">
              <div
                class="src-opt"
                :class="{ sel: selectedSrc === 'backlog' }"
                data-test="src-backlog"
                @click="selectedSrc = 'backlog'"
              >
                <div class="src-ic backlog">B</div>
                <div>
                  <div class="nm">{{ t('source.backlog') }}</div>
                  <div class="ds">REST API · polling incremental</div>
                </div>
              </div>
              <div
                class="src-opt"
                :class="{ sel: selectedSrc === 'github' }"
                data-test="src-github"
                @click="selectedSrc = 'github'"
              >
                <div class="src-ic github">GH</div>
                <div>
                  <div class="nm">{{ t('source.github') }}</div>
                  <div class="ds">Issues + Projects v2 (GraphQL)</div>
                </div>
              </div>
              <div
                class="src-opt"
                :class="{ sel: selectedSrc === 'google' }"
                data-test="src-google"
                @click="selectedSrc = 'google'"
              >
                <div class="src-ic google">C</div>
                <div>
                  <div class="nm">{{ t('source.google') }}</div>
                  <div class="ds">OAuth · Calendar / Tasks</div>
                </div>
              </div>
              <div class="src-opt disabled" data-test="src-notion">
                <div class="src-ic notion">N</div>
                <div>
                  <div class="nm">{{ t('source.notion') }}</div>
                  <div class="ds">{{ t('wizard.notionSoon') }}</div>
                </div>
              </div>
            </div>
          </div>

          <!-- STEP 2 -->
          <div v-show="cur === 2" class="pane">
            <h3>{{ t('wizard.s2title') }}</h3>
            <p class="lead">{{ t('wizard.s2lead') }}</p>

            <!-- Backlog -->
            <template v-if="selectedSrc === 'backlog'">
              <div class="field">
                <label>{{ t('wizard.spaceUrl') }}</label>
                <input v-model="fields.space_url" data-test="field-space_url" class="input"
                       placeholder="https://your-space.backlog.com" />
              </div>
              <div class="field">
                <label>{{ t('wizard.apiToken') }}</label>
                <input v-model="fields.api_token" data-test="field-api_token" class="input" type="password" />
              </div>
            </template>

            <!-- GitHub -->
            <template v-else-if="selectedSrc === 'github'">
              <div class="field">
                <label>{{ t('source.field.token') }}</label>
                <input v-model="fields.github_token" data-test="field-github_token" class="input" type="password" />
              </div>
            </template>

            <!-- Google (OAuth — see Task 5) -->
            <template v-else>
              <div class="field">
                <label>{{ t('source.field.clientId') }}</label>
                <input v-model="fields.client_id" data-test="field-client_id" class="input" />
              </div>
              <div class="field">
                <label>{{ t('source.field.clientSecret') }}</label>
                <input v-model="fields.client_secret" data-test="field-client_secret" class="input" type="password" />
              </div>
              <button class="btn" data-test="connect-google" :disabled="busy" @click="onConnectGoogle">
                {{ t('source.field.connectGoogle') }}
              </button>
              <span v-if="connResult === 'ok'" class="conn-ok" data-test="conn-ok">{{ t('wizard.connOk') }}</span>
              <span v-else-if="connError" class="err" data-test="conn-error">{{ connError }}</span>
              <div class="note" style="margin-top: 12px"><span class="i">ℹ</span><span>{{ t('wizard.googleNote') }}</span></div>
            </template>

            <!-- Test row (backlog / github) -->
            <div v-if="selectedSrc !== 'google'" class="test-row">
              <button class="btn" data-test="test-conn" :disabled="busy" @click="testConnection">
                {{ t('wizard.testConn') }}
              </button>
              <span v-if="connResult === 'ok'" class="conn-ok" data-test="conn-ok">{{ t('wizard.connOk') }}</span>
              <span v-else-if="connResult === 'error'" class="err" data-test="conn-error">{{ connError }}</span>
            </div>

            <div class="note" style="margin-top: 22px">
              <span class="i">ℹ</span><span>{{ t('wizard.s2note') }}</span>
            </div>
          </div>

          <!-- STEP 3 -->
          <div v-show="cur === 3" class="pane">
            <h3>{{ t('wizard.s3title') }}</h3>
            <p class="lead">{{ t('wizard.s3lead') }}</p>
            <div class="plist">
              <div class="plist-head">{{ t('wizard.available') }} (3)</div>
              <div
                v-for="(p, i) in projects"
                :key="i"
                class="prow"
                :class="{ on: p.on }"
                @click="p.on = !p.on"
              >
                <div class="cb"><span>✓</span></div>
                <div>
                  <div class="pn">{{ p.name }}</div>
                  <div class="pk">key: {{ p.key }}</div>
                </div>
                <div class="cnt">{{ p.cnt }}</div>
              </div>
            </div>
            <div class="note" style="margin-top: 18px">
              <span class="i">ℹ</span><span>{{ t('wizard.estimate') }}: <b>~680 task</b></span>
            </div>
          </div>

          <!-- STEP 4 -->
          <div v-show="cur === 4" class="pane">
            <h3>{{ t('wizard.s4title') }}</h3>
            <p class="lead">{{ t('wizard.s4lead') }}</p>
            <div class="opt-row">
              <div>
                <div class="lbl">{{ t('wizard.pollCycle') }}</div>
                <div class="d">Tần suất kiểm tra thay đổi mới (incremental)</div>
              </div>
              <div class="seg">
                <button :class="{ on: poll === '1' }" @click="poll = '1'">1 phút</button>
                <button :class="{ on: poll === '5' }" @click="poll = '5'">5 phút</button>
                <button :class="{ on: poll === '15' }" @click="poll = '15'">15 phút</button>
                <button :class="{ on: poll === '60' }" @click="poll = '60'">1 giờ</button>
              </div>
            </div>
            <div class="opt-row">
              <div>
                <div class="lbl">{{ t('wizard.saveRaw') }}</div>
                <div class="d">{{ t('wizard.saveRawDesc') }}</div>
              </div>
              <div class="switch" :class="{ off: !saveRaw }" @click="saveRaw = !saveRaw"></div>
            </div>
            <div class="opt-row">
              <div>
                <div class="lbl">{{ t('wizard.redaction') }}</div>
                <div class="d">{{ t('wizard.redactionDesc') }}</div>
              </div>
              <div
                class="switch"
                :class="{ off: !redaction }"
                @click="redaction = !redaction"
              ></div>
            </div>
            <div class="opt-row">
              <div>
                <div class="lbl">{{ t('wizard.notifyNew') }}</div>
                <div class="d">{{ t('wizard.notifyNewDesc') }}</div>
              </div>
              <div
                class="switch"
                :class="{ off: !notifyNew }"
                @click="notifyNew = !notifyNew"
              ></div>
            </div>
          </div>

          <!-- STEP 5 -->
          <div v-show="cur === 5" class="pane">
            <div class="prog-box" :class="{ done }">
              <div class="prog-ring"></div>
              <h3>{{ syncError ? t('wizard.syncFailed') : done ? t('wizard.doneTitle') : t('wizard.syncingTitle') }}</h3>
              <p class="lead" style="margin-bottom: 0">
                {{ done ? t('wizard.doneLead') : t('wizard.syncingLead') }}
              </p>

              <div v-if="syncing" class="bar"><i style="width: 60%"></i></div>

              <div v-else-if="done" data-test="sync-done" class="result-grid">
                <div class="rc">
                  <div class="v" style="color: var(--green)">✓</div>
                  <div class="k">{{ t('status.lastSynced') }}</div>
                </div>
                <div class="rc">
                  <div class="v" style="font-size: 15px">{{ lastSyncedAt ? formatDateTime(lastSyncedAt) : '—' }}</div>
                  <div class="k">{{ t('wizard.syncedAt') }}</div>
                </div>
              </div>

              <div v-else-if="syncError" class="test-row" style="justify-content: center; margin-top: 18px">
                <span class="err" data-test="sync-error">{{ syncError }}</span>
                <button class="btn" data-test="retry" :disabled="syncing" @click="startSync">{{ t('wizard.retry') }}</button>
              </div>
            </div>
          </div>
        </div>

        <!-- Footer nav -->
        <div class="foot">
          <button class="btn" data-test="back" :disabled="cur === 1 || busy" @click="go(-1)">
            {{ t('wizard.back') }}
          </button>
          <div class="spacer"></div>
          <template v-if="cur === 5 && done">
            <button class="btn primary" data-test="finish" @click="finish">{{ t('wizard.finish') }}</button>
          </template>
          <template v-else>
            <RouterLink class="btn" to="/connectors">{{ t('wizard.cancel') }}</RouterLink>
          </template>
          <button
            v-if="cur !== 5"
            class="btn primary"
            data-test="next"
            :disabled="!canNext || busy"
            @click="go(1)"
          >
            {{ cur === 4 ? t('wizard.startSync') : t('wizard.next') }}
          </button>
        </div>
      </div>
    </div>
  </div>
</template>

<style scoped>
.ac-root {
  min-height: 100vh;
  display: grid;
  place-items: center;
  padding: 24px;
  background: var(--bg);
}
.back {
  position: fixed;
  top: 10px;
  left: 14px;
  font-size: 12.5px;
  color: var(--text-2);
  text-decoration: none;
}
.back:hover {
  color: var(--brand);
}

.wizard {
  width: 100%;
  max-width: 820px;
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: 16px;
  box-shadow: var(--shadow);
  overflow: hidden;
  display: grid;
  grid-template-columns: 250px 1fr;
  min-height: 560px;
}

/* Stepper */
.steps {
  background: var(--surface-2);
  border-right: 1px solid var(--border);
  padding: 26px 22px;
}
.steps h2 {
  font-size: 15px;
  font-weight: 650;
  margin-bottom: 4px;
}
.steps .sub {
  font-size: 12px;
  color: var(--text-3);
  margin-bottom: 26px;
}
.step {
  display: flex;
  gap: 12px;
  align-items: flex-start;
  padding: 10px 0;
}
.step .n {
  width: 26px;
  height: 26px;
  border-radius: 50%;
  background: var(--gray-weak);
  color: var(--text-3);
  display: grid;
  place-items: center;
  font-size: 12.5px;
  font-weight: 700;
  flex-shrink: 0;
  border: 1px solid var(--border);
}
.step .t {
  font-size: 13px;
  font-weight: 550;
  color: var(--text-3);
  padding-top: 3px;
}
.step .t small {
  display: block;
  font-size: 11px;
  font-weight: 400;
  color: var(--text-3);
}
.step.active .n {
  background: var(--brand);
  color: #fff;
  border-color: var(--brand);
}
.step.active .t {
  color: var(--text);
  font-weight: 650;
}
.step.done .n {
  background: var(--green);
  color: #fff;
  border-color: var(--green);
}
.step.done .t {
  color: var(--text-2);
}
.step .n .chk {
  display: none;
}
.step.done .n .num {
  display: none;
}
.step.done .n .chk {
  display: inline;
}

/* Body */
.body {
  display: flex;
  flex-direction: column;
}
.body-main {
  padding: 30px 34px;
  flex: 1;
  overflow-y: auto;
}
.body-main h3 {
  font-size: 19px;
  font-weight: 680;
  letter-spacing: -0.3px;
}
.body-main .lead {
  font-size: 13.5px;
  color: var(--text-2);
  margin-top: 6px;
  margin-bottom: 24px;
}
.foot {
  display: flex;
  gap: 10px;
  padding: 16px 34px;
  border-top: 1px solid var(--border);
  background: var(--surface-2);
}

/* Step 1 — source picker */
.src-grid {
  display: grid;
  grid-template-columns: 1fr 1fr;
  gap: 14px;
}
.src-opt {
  border: 2px solid var(--border);
  border-radius: 12px;
  padding: 18px;
  cursor: pointer;
  display: flex;
  gap: 14px;
  align-items: center;
  background: var(--surface);
}
.src-opt:hover {
  border-color: var(--border-strong);
}
.src-opt.sel {
  border-color: var(--brand);
  background: var(--brand-weak);
}
.src-opt.disabled {
  opacity: 0.55;
  cursor: not-allowed;
}
.src-opt .nm {
  font-weight: 650;
  font-size: 14.5px;
}
.src-opt .ds {
  font-size: 11.5px;
  color: var(--text-3);
  margin-top: 2px;
}

/* Fields */
.field {
  margin-bottom: 18px;
}
.field label {
  display: block;
  font-size: 12.5px;
  font-weight: 600;
  margin-bottom: 6px;
}
.test-row {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-top: 4px;
}
.conn-ok {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-size: 12.5px;
  font-weight: 600;
  color: var(--green);
  background: var(--green-weak);
  padding: 6px 11px;
  border-radius: 8px;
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
  margin-top: 8px;
}

/* Step 3 — project list */
.plist {
  border: 1px solid var(--border);
  border-radius: 10px;
  overflow: hidden;
}
.prow {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 12px 14px;
  border-bottom: 1px solid var(--border);
  cursor: pointer;
}
.prow:last-child {
  border-bottom: none;
}
.prow:hover {
  background: var(--surface-2);
}
.cb {
  width: 19px;
  height: 19px;
  border-radius: 5px;
  border: 2px solid var(--border-strong);
  display: grid;
  place-items: center;
  font-size: 12px;
  color: #fff;
  flex-shrink: 0;
}
.prow.on .cb {
  background: var(--brand);
  border-color: var(--brand);
}
.prow:not(.on) .cb span {
  display: none;
}
.prow .pn {
  font-weight: 550;
  font-size: 13.5px;
}
.prow .pk {
  font-size: 11.5px;
  color: var(--text-3);
}
.prow .cnt {
  margin-left: auto;
  font-size: 11.5px;
  color: var(--text-3);
}
.plist-head {
  display: flex;
  align-items: center;
  padding: 9px 14px;
  background: var(--surface-2);
  border-bottom: 1px solid var(--border);
  font-size: 11.5px;
  color: var(--text-3);
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.4px;
}

/* Step 4 — options */
.opt-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  padding: 13px 14px;
  border: 1px solid var(--border);
  border-radius: 10px;
  margin-bottom: 12px;
}
.opt-row .lbl {
  font-weight: 600;
  font-size: 13px;
}
.opt-row .d {
  font-size: 11.5px;
  color: var(--text-3);
  margin-top: 2px;
}

/* Step 5 — progress */
.prog-box {
  text-align: center;
  padding: 20px 10px;
}
.prog-ring {
  width: 96px;
  height: 96px;
  border-radius: 50%;
  border: 8px solid var(--gray-weak);
  border-top-color: var(--brand);
  margin: 0 auto 20px;
  animation: spin 1s linear infinite;
}
@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}
.prog-box.done .prog-ring {
  border-color: var(--green);
  border-top-color: var(--green);
  animation: none;
  position: relative;
}
.prog-box.done .prog-ring::after {
  content: "✓";
  position: absolute;
  inset: 0;
  display: grid;
  place-items: center;
  font-size: 44px;
  color: var(--green);
}
.bar {
  height: 8px;
  background: var(--gray-weak);
  border-radius: 20px;
  overflow: hidden;
  margin: 18px auto;
  max-width: 420px;
}
.bar > i {
  display: block;
  height: 100%;
  width: 64%;
  background: var(--brand);
  border-radius: 20px;
  transition: width 0.3s;
}
.log {
  max-width: 460px;
  margin: 16px auto 0;
  text-align: left;
  font-family: ui-monospace, Menlo, Consolas, monospace;
  font-size: 11.5px;
  color: var(--text-2);
  background: var(--surface-2);
  border: 1px solid var(--border);
  border-radius: 9px;
  padding: 12px 14px;
}
.log div {
  padding: 2px 0;
}
.log .ok {
  color: var(--green);
}
.log .mut {
  color: var(--text-3);
}
.result-grid {
  display: grid;
  grid-template-columns: repeat(3, 1fr);
  gap: 12px;
  max-width: 460px;
  margin: 20px auto 0;
}
.rc {
  background: var(--surface-2);
  border: 1px solid var(--border);
  border-radius: 10px;
  padding: 14px;
}
.rc .v {
  font-size: 22px;
  font-weight: 700;
}
.rc .k {
  font-size: 11px;
  color: var(--text-3);
  text-transform: uppercase;
  letter-spacing: 0.3px;
  font-weight: 600;
  margin-top: 2px;
}
</style>
