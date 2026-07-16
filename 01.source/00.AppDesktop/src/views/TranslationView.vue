<template>
  <AppShell>
    <header class="topbar">
      <div>
        <h1>{{ t('translation.title') }}</h1>
        <div class="meta">{{ t('translation.subtitle') }}</div>
      </div>
      <div class="spacer"></div>
      <span class="langsel">JA → VI ▾</span>
      <button class="btn purple" @click="openBatch">
        <span>⚡</span> {{ t('translation.batchTranslate') }}
      </button>
    </header>

    <div class="content">
      <!-- Budget -->
      <div class="budget">
        <div>
          <div class="bl">{{ t('translation.monthlyBudget') }}</div>
          <div class="bv">$8,40 / $20,00</div>
        </div>
        <div class="bbar"><i></i></div>
        <div style="font-size:12px;color:var(--text-3)">42% · {{ t('translation.budgetCap') }}</div>
        <div class="spacer"></div>
        <span class="prov">🤖 Claude (no-train DPA)</span>
      </div>

      <div class="note">
        <span class="i">ℹ</span>
        <span>{{ t('translation.note') }}</span>
      </div>

      <!-- Toolbar -->
      <div class="toolbar">
        <span
          v-for="f in filters"
          :key="f.key"
          class="chip"
          :class="{ on: activeFilter === f.key }"
          @click="activeFilter = f.key"
          >{{ f.label }}</span
        >
        <span style="width:1px;height:20px;background:var(--border);margin:0 4px"></span>
        <span
          v-for="p in projects"
          :key="p"
          class="chip"
          :class="{ on: activeFilter === p }"
          @click="activeFilter = p"
          >{{ p }}</span
        >
      </div>

      <!-- List -->
      <div class="list">
        <div class="lh">
          <span></span>
          <span>{{ t('translation.colSource') }}</span>
          <span>{{ t('translation.colTarget') }}</span>
          <span>{{ t('translation.colStatus') }}</span>
          <span>{{ t('translation.colAction') }}</span>
        </div>

        <div v-for="row in rows" :key="row.id" class="row">
          <div class="cb" :class="{ on: row.selected }" @click="tick(row)"><span>✓</span></div>
          <div class="src-txt">
            {{ row.source }}
            <div class="meta">
              <span class="sq backlog">B</span> {{ row.ticket }} · {{ row.field }} ·
              <span class="ver">{{ row.hash }}</span>
            </div>
          </div>
          <div class="tgt" :class="{ empty: !row.target }">
            <span v-if="row.cache" class="st cache" style="margin-right:6px">{{ t('translation.cache') }}</span>
            <template v-if="row.target">{{ row.target }}</template>
            <template v-else>{{ t('translation.notTranslated') }}</template>
          </div>
          <div>
            <span class="st" :class="row.status">
              {{
                row.status === 'done'
                  ? t('translation.statusDone')
                  : row.status === 'edited'
                    ? t('translation.statusEdited')
                    : t('translation.statusPending')
              }}
            </span>
          </div>
          <div>
            <span class="act">
              {{
                row.status === 'pending'
                  ? t('translation.translateNow')
                  : row.status === 'edited'
                    ? t('translation.view')
                    : t('translation.edit')
              }}
            </span>
          </div>
        </div>
      </div>

      <!-- Batch bar -->
      <div class="batchbar" :class="{ show: batchVisible }">
        <span class="n">{{ t('translation.selected', { n: selectedCount }) }}</span>
        <span>·</span>
        <span style="font-size:12.5px">{{ t('translation.batchNote') }}</span>
        <span class="est">{{ t('translation.estimate') }} ~$0,03 · trong ngân sách ✓</span>
        <button class="bb-btn" @click="closeBatch">{{ t('translation.translateN', { n: selectedCount }) }}</button>
      </div>
    </div>
  </AppShell>
</template>

<script setup lang="ts">
// TODO(backend): Translation (manual + batch JA→VI via an AI provider, content-hash cache, no-overwrite versioning, monthly budget cap) is NOT implemented in the Rust core yet. Rows/budget/status below are placeholder data ported from the mock. Wire to real Tauri commands (e.g. list_translatable_cmd, translate_batch_cmd) when the backend exists.
import { ref, computed, reactive } from 'vue'
import { useI18n } from 'vue-i18n'
import AppShell from '../components/AppShell.vue'

const { t } = useI18n()

type Status = 'done' | 'edited' | 'pending'
interface Row {
  id: number
  source: string
  ticket: string
  field: string
  hash: string
  target: string
  cache: boolean
  status: Status
  selected: boolean
}

const filters = [
  { key: 'all', label: t('translation.all') },
  { key: 'untranslated', label: t('translation.untranslated') },
  { key: 'translated', label: t('translation.translated') },
  { key: 'edited', label: t('translation.edited') },
]
const projects = ['PROJ_A', 'PROJ_B']
const activeFilter = ref<string>('all')

const rows = reactive<Row[]>([
  {
    id: 1,
    source: 'ログイン画面がクラッシュする',
    ticket: 'MOB-10',
    field: 'title',
    hash: 'hash a1f9…',
    target: 'Màn hình đăng nhập bị crash',
    cache: false,
    status: 'done',
    selected: false,
  },
  {
    id: 2,
    source: 'オフライン起動時のクラッシュ',
    ticket: 'MOB-42',
    field: 'title',
    hash: 'hash 7c22…',
    target: 'Crash khi khởi động offline (đã chỉnh)',
    cache: false,
    status: 'edited',
    selected: false,
  },
  {
    id: 3,
    source: 'リフレッシュトークンの有効期限処理を追加',
    ticket: 'MOB-10',
    field: 'description',
    hash: 'hash a1f9…',
    target: 'Thêm xử lý hết hạn refresh token',
    cache: true,
    status: 'done',
    selected: false,
  },
  {
    id: 4,
    source: 'Priorityのマッピングを標準化する',
    ticket: 'MOB-60',
    field: 'title',
    hash: 'hash 3d80…',
    target: '',
    cache: false,
    status: 'pending',
    selected: true,
  },
  {
    id: 5,
    source: '検索処理のパフォーマンス改善',
    ticket: 'MOB-61',
    field: 'title',
    hash: 'hash 9b14…',
    target: '',
    cache: false,
    status: 'pending',
    selected: true,
  },
])

const selectedCount = computed(() => rows.filter((r) => r.selected).length)
const batchVisible = ref(selectedCount.value > 0)

function tick(row: Row) {
  row.selected = !row.selected
  batchVisible.value = selectedCount.value > 0
}
function openBatch() {
  batchVisible.value = true
}
function closeBatch() {
  batchVisible.value = false
}
</script>

<style scoped>
/* budget bar */
.budget {
  display: flex;
  align-items: center;
  gap: 16px;
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  padding: 14px 18px;
  margin-bottom: 18px;
  box-shadow: var(--shadow);
}
.bl {
  font-size: 12px;
  color: var(--text-3);
  font-weight: 600;
  text-transform: uppercase;
  letter-spacing: 0.4px;
}
.bv {
  font-size: 15px;
  font-weight: 700;
  margin-top: 2px;
}
.bbar {
  flex: 1;
  height: 9px;
  background: var(--gray-weak);
  border-radius: 20px;
  overflow: hidden;
  max-width: 340px;
}
.bbar > i {
  display: block;
  height: 100%;
  width: 42%;
  background: linear-gradient(90deg, var(--brand), var(--purple));
  border-radius: 20px;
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

.toolbar {
  display: flex;
  align-items: center;
  gap: 8px;
  margin-bottom: 14px;
  flex-wrap: wrap;
}
.langsel {
  display: inline-flex;
  align-items: center;
  gap: 6px;
  font-size: 12.5px;
  background: var(--surface);
  border: 1px solid var(--border-strong);
  border-radius: 8px;
  padding: 6px 11px;
  font-weight: 600;
}

.list {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  overflow: hidden;
  box-shadow: var(--shadow);
}
.lh {
  display: grid;
  grid-template-columns: 26px 1fr 1fr 110px 90px;
  gap: 14px;
  padding: 11px 16px;
  background: var(--surface-2);
  border-bottom: 1px solid var(--border);
  font-size: 11px;
  font-weight: 600;
  color: var(--text-3);
  text-transform: uppercase;
  letter-spacing: 0.4px;
}
.row {
  display: grid;
  grid-template-columns: 26px 1fr 1fr 110px 90px;
  gap: 14px;
  padding: 13px 16px;
  border-bottom: 1px solid var(--border);
  align-items: center;
}
.row:last-child {
  border-bottom: none;
}
.row:hover {
  background: var(--surface-2);
}
.cb {
  width: 18px;
  height: 18px;
  border-radius: 5px;
  border: 2px solid var(--border-strong);
  cursor: pointer;
  display: grid;
  place-items: center;
  color: #fff;
  font-size: 11px;
}
.cb.on {
  background: var(--brand);
  border-color: var(--brand);
}
.cb:not(.on) span {
  display: none;
}
.src-txt {
  font-size: 13px;
}
.src-txt .meta {
  font-size: 11px;
  color: var(--text-3);
  margin-top: 2px;
  display: flex;
  gap: 6px;
  align-items: center;
}
.tgt {
  font-size: 13px;
  color: var(--text);
}
.tgt.empty {
  color: var(--text-3);
  font-style: italic;
}
.st {
  font-size: 11px;
  font-weight: 600;
  padding: 3px 9px;
  border-radius: 20px;
  display: inline-flex;
  align-items: center;
  gap: 5px;
}
.st.done {
  background: var(--green-weak);
  color: var(--green);
}
.st.edited {
  background: var(--purple-weak);
  color: var(--purple);
}
.st.pending {
  background: var(--gray-weak);
  color: var(--text-2);
}
.st.cache {
  background: var(--brand-weak);
  color: var(--brand);
}
.act {
  font-size: 12px;
  font-weight: 600;
  color: var(--brand);
  cursor: pointer;
}
.act:hover {
  text-decoration: underline;
}
.ver {
  font-family: var(--mono);
  font-size: 11px;
  color: var(--text-3);
}

/* batch bar */
.batchbar {
  position: sticky;
  bottom: 0;
  display: none;
  align-items: center;
  gap: 14px;
  background: var(--text);
  color: var(--bg);
  border-radius: 12px;
  padding: 12px 18px;
  margin-top: 16px;
  box-shadow: 0 8px 24px rgba(0, 0, 0, 0.25);
}
.batchbar.show {
  display: flex;
}
.batchbar .n {
  font-weight: 650;
}
.batchbar .est {
  font-size: 12px;
  opacity: 0.8;
  margin-left: auto;
}
.bb-btn {
  background: var(--brand);
  color: #fff;
  border: none;
  padding: 8px 16px;
  border-radius: 8px;
  font-weight: 600;
  font-size: 13px;
  cursor: pointer;
  font-family: inherit;
}
</style>
