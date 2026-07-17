<template>
  <div class="source-card">
    <header class="card-head">
      <h3>{{ t('source.' + source) }}</h3>
      <label class="enable">
        <input
          type="checkbox"
          data-test="enable"
          :checked="enabledLocal"
          @change="onToggleEnable(($event.target as HTMLInputElement).checked)"
        />
        {{ t('settings.enable') }}
      </label>
    </header>

    <div v-for="f in schema.config" :key="f" class="field">
      <span class="field-label">{{ labelFor(f) }}</span>
      <input
        :data-test="'field-' + f"
        :type="numericFields.includes(f) ? 'number' : 'text'"
        v-model="fields[f]"
      />
    </div>

    <div v-if="schema.secretField" class="field">
      <span class="field-label">{{ labelFor(schema.secretField) }}</span>
      <input
        :data-test="'field-' + schema.secretField"
        type="password"
        :placeholder="hasSecret ? t('settings.secretSaved') : ''"
        v-model="fields[schema.secretField]"
      />
    </div>

    <template v-if="schema.oauth">
      <div class="field">
        <span class="field-label">{{ t('source.field.clientSecret') }}</span>
        <input data-test="field-client_secret" type="password" v-model="fields.client_secret" />
      </div>
      <button
        type="button"
        class="btn"
        data-test="connect-google"
        :disabled="!canConnectGoogle"
        @click="onConnectGoogle"
      >
        {{ t('source.field.connectGoogle') }}
      </button>
    </template>

    <div class="card-actions">
      <button type="button" class="btn" data-test="test" @click="onTest">
        {{ t('settings.test') }}
      </button>
      <button type="button" class="btn btn-primary" data-test="save" @click="onSave">
        {{ t('settings.save') }}
      </button>
    </div>

    <div class="status-line">
      <span v-if="validationError" class="err" data-test="validation-error">{{ validationError }}</span>
      <span v-if="testResult === 'ok'" class="ok">✓ {{ t('settings.tested') }}</span>
      <span v-else-if="testResult === 'error'" class="err">✗ {{ error }}</span>
      <span v-if="lastSynced" class="synced">
        {{ t('status.lastSynced') }}: {{ formatDateTime(lastSynced) }}
      </span>
      <span v-if="lastError" class="err">{{ t('status.error') }}: {{ lastError }}</span>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, reactive, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import type { SaveSourcePayload } from '../api/sources'
import { formatDateTime } from '../utils/datetime'

interface Schema {
  config: string[]
  secretField: string | null
  oauth?: boolean
  /** Fields the user must fill before a connection test can run. */
  required?: string[]
}

const SCHEMAS: Record<string, Schema> = {
  backlog: { config: ['space_url', 'poll_minutes'], secretField: 'api_key', required: ['space_url', 'api_key'] },
  github: { config: ['poll_minutes'], secretField: 'token', required: ['token'] },
  google: { config: ['client_id', 'calendar_lookahead_days', 'poll_minutes'], secretField: null, oauth: true, required: ['client_id'] },
}

const numericFields = ['poll_minutes', 'calendar_lookahead_days']

const props = withDefaults(
  defineProps<{
    source: string
    config?: Record<string, unknown>
    hasSecret?: boolean
    enabled?: boolean
    lastSynced?: string | null
    lastError?: string | null
    testResult?: 'ok' | 'error' | null
    error?: string
  }>(),
  { config: () => ({}), hasSecret: false, enabled: false, lastSynced: null, lastError: null, testResult: null, error: '' },
)

const emit = defineEmits<{
  save: [payload: SaveSourcePayload]
  // Emits the current form payload so the parent can persist it before the
  // backend test (which reads the saved config/secret from the DB).
  test: [payload: SaveSourcePayload]
  'connect-google': [clientId: string, clientSecret: string]
}>()

const { t, te } = useI18n()

const schema = SCHEMAS[props.source] ?? { config: [], secretField: null }
const fields = reactive<Record<string, string>>({})
const enabledLocal = ref(props.enabled)
const validationError = ref('')

// Clear a stale "required field" message as soon as the user edits the form.
watch(fields, () => {
  validationError.value = ''
})

function hydrate() {
  for (const f of schema.config) {
    fields[f] = props.config[f] != null ? String(props.config[f]) : ''
  }
  if (schema.secretField && fields[schema.secretField] == null) fields[schema.secretField] = ''
  if (schema.oauth && fields.client_secret == null) fields.client_secret = ''
  enabledLocal.value = props.enabled
}
hydrate()
watch(() => [props.config, props.enabled], hydrate, { deep: true })

const LABEL_KEYS: Record<string, string> = {
  space_url: 'source.field.spaceUrl',
  api_key: 'source.field.apiKey',
  token: 'source.field.token',
  client_id: 'source.field.clientId',
  client_secret: 'source.field.clientSecret',
  calendar_lookahead_days: 'source.field.lookahead',
  poll_minutes: 'source.field.pollMinutes',
}
function labelFor(field: string): string {
  const key = LABEL_KEYS[field]
  return key && te(key) ? t(key) : field
}

function buildPayload(): SaveSourcePayload {
  const config: Record<string, unknown> = {}
  for (const f of schema.config) {
    const raw = fields[f]
    if (raw === undefined || raw === '') continue
    config[f] = numericFields.includes(f) ? Number(raw) : raw
  }
  const secret =
    schema.secretField && fields[schema.secretField] ? fields[schema.secretField] : null
  return {
    source: props.source,
    enabled: enabledLocal.value,
    config_json: JSON.stringify(config),
    secret,
  }
}

/** Names of required fields the user has left blank. A stored secret counts as
 * filled, so an already-saved API key/token need not be re-typed. */
function missingRequired(): string[] {
  return (schema.required ?? []).filter((f) => {
    if (fields[f]?.trim()) return false
    if (f === schema.secretField && props.hasSecret) return false
    return true
  })
}

function onTest() {
  const missing = missingRequired()
  if (missing.length) {
    validationError.value = t('settings.required', {
      field: missing.map(labelFor).join(', '),
    })
    return
  }
  validationError.value = ''
  emit('test', buildPayload())
}

function onSave() {
  emit('save', buildPayload())
}

function onToggleEnable(value: boolean) {
  enabledLocal.value = value
}

const canConnectGoogle = computed(
  () => !!fields.client_id?.trim() && !!fields.client_secret?.trim(),
)

function onConnectGoogle() {
  if (!canConnectGoogle.value) return
  emit('connect-google', fields.client_id.trim(), fields.client_secret.trim())
}
</script>

<style scoped>
.source-card {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius-lg);
  padding: 1.25rem 1.35rem;
  box-shadow: var(--shadow-sm);
  display: flex;
  flex-direction: column;
  gap: 0.85rem;
}
.card-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
}
.card-head h3 {
  font-size: var(--fs-md);
}
.enable {
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
  font-size: var(--fs-sm);
  color: var(--text-muted);
  cursor: pointer;
}
.enable input {
  width: 18px;
  height: 18px;
  accent-color: var(--primary);
}
.card-actions {
  display: flex;
  gap: 0.6rem;
  justify-content: flex-end;
  margin-top: 0.25rem;
}
.status-line {
  display: flex;
  flex-wrap: wrap;
  gap: 0.75rem;
  font-size: var(--fs-sm);
}
.status-line .ok {
  color: var(--primary);
}
.status-line .err {
  color: var(--danger);
}
.status-line .synced {
  color: var(--text-muted);
}
</style>
