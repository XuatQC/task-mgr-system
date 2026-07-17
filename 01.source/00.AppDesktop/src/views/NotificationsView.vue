<template>
  <AppShell>
    <header class="topbar">
      <div>
        <h1>{{ t('notifications.title') }}</h1>
        <div class="meta">{{ t('notifications.subtitle') }}</div>
      </div>
      <div class="spacer"></div>
      <button class="btn" @click="store.markAllRead()">{{ t('notifications.markAllRead') }}</button>
    </header>

    <div class="content narrow">
      <div class="note"><span class="i">ℹ</span><span>{{ t('notifications.note') }}</span></div>

      <div class="filters">
        <span class="chip" :class="{ on: filter === 'all' }" @click="filter = 'all'">{{ t('notifications.all') }} <span class="c">{{ store.items.length }}</span></span>
        <span class="chip" :class="{ on: filter === 'unread' }" @click="filter = 'unread'">{{ t('notifications.unreadFilter') }} <span class="c">{{ store.unreadCount }}</span></span>
        <span class="chip" :class="{ on: filter === 'task' }" @click="filter = 'task'">{{ t('notifications.task') }}</span>
        <span class="chip" :class="{ on: filter === 'comment' }" @click="filter = 'comment'">{{ t('notifications.comment') }}</span>
        <span class="chip" :class="{ on: filter === 'status' }" @click="filter = 'status'">{{ t('notifications.status') }}</span>
        <span class="chip" :class="{ on: filter === 'err' }" @click="filter = 'err'">{{ t('notifications.syncError') }}</span>
      </div>

      <div v-if="visible.length === 0" class="empty">{{ t('notifications.empty') }}</div>

      <template v-else>
        <template v-if="unread.length">
          <div class="grp">{{ t('notifications.unread') }}</div>
          <div class="list">
            <RouterLink v-for="n in unread" :key="n.id" class="n unread" :to="n.to" @click="markRead(n.id)">
              <div class="n-ic" :class="n.kind">{{ n.icon }}</div>
              <div class="n-main">
                <div class="n-l1">{{ n.title }}</div>
                <div class="n-l2"><span class="kind">{{ kindLabel(n.kind) }}</span> <span class="sq" :class="n.source">{{ srcAbbr(n.source) }}</span> {{ n.meta }}</div>
              </div>
              <div class="n-when">{{ n.when }}</div><div class="n-dot"></div>
            </RouterLink>
          </div>
        </template>

        <template v-if="earlier.length">
          <div class="grp">{{ t('notifications.earlier') }}</div>
          <div class="list">
            <RouterLink v-for="n in earlier" :key="n.id" class="n" :to="n.to">
              <div class="n-ic" :class="n.kind">{{ n.icon }}</div>
              <div class="n-main">
                <div class="n-l1">{{ n.title }}</div>
                <div class="n-l2"><span class="kind">{{ kindLabel(n.kind) }}</span> <span class="sq" :class="n.source">{{ srcAbbr(n.source) }}</span> {{ n.meta }}</div>
              </div>
              <div class="n-when">{{ n.when }}</div><div class="n-dot hidden"></div>
            </RouterLink>
          </div>
        </template>
      </template>
    </div>
  </AppShell>
</template>

<script setup lang="ts">
import { ref, computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { RouterLink } from 'vue-router'
import AppShell from '../components/AppShell.vue'
import { useNotificationsStore, type NotificationKind } from '../stores/notifications'

const { t } = useI18n()
const store = useNotificationsStore()

const filter = ref<'all' | 'unread' | NotificationKind>('all')

const visible = computed(() => {
  if (filter.value === 'all') return store.items
  if (filter.value === 'unread') return store.items.filter((n) => !n.read)
  return store.items.filter((n) => n.kind === filter.value)
})
const unread = computed(() => visible.value.filter((n) => !n.read))
const earlier = computed(() => visible.value.filter((n) => n.read))

function kindLabel(kind: NotificationKind): string {
  const map: Record<NotificationKind, string> = {
    task: t('notifications.task'),
    assign: 'Assign',
    comment: t('notifications.comment'),
    status: t('notifications.status'),
    err: 'Sync',
  }
  return map[kind]
}
function srcAbbr(source: string): string {
  if (source === 'github') return 'G'
  if (source === 'backlog') return 'B'
  if (source === 'google') return 'C'
  return source.slice(0, 1).toUpperCase()
}
function markRead(id: number) {
  const item = store.items.find((n) => n.id === id)
  if (item) item.read = true
}
</script>

<style scoped>
.content.narrow {
  max-width: 860px;
  width: 100%;
}
.filters {
  display: flex;
  gap: 8px;
  align-items: center;
  margin: 16px 0;
  flex-wrap: wrap;
}
.chip .c {
  opacity: 0.7;
  font-weight: 700;
}
.grp {
  font-size: 12px;
  font-weight: 700;
  color: var(--text-3);
  text-transform: uppercase;
  letter-spacing: 0.4px;
  margin: 18px 2px 8px;
}
.list {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  overflow: hidden;
  box-shadow: var(--shadow);
}
.n {
  display: flex;
  gap: 13px;
  padding: 14px 16px;
  border-bottom: 1px solid var(--border);
  align-items: flex-start;
  color: inherit;
  position: relative;
}
.n:last-child {
  border-bottom: none;
}
.n:hover {
  background: var(--surface-2);
}
.n.unread {
  background: var(--brand-weak);
}
.n-ic {
  width: 36px;
  height: 36px;
  border-radius: 9px;
  display: grid;
  place-items: center;
  font-size: 16px;
  flex-shrink: 0;
}
.n-ic.task {
  background: var(--green-weak);
  color: var(--green);
}
.n-ic.assign {
  background: var(--purple-weak);
  color: var(--purple);
}
.n-ic.comment {
  background: var(--amber-weak);
  color: var(--amber);
}
.n-ic.status {
  background: var(--brand-weak);
  color: var(--brand);
}
.n-ic.err {
  background: var(--red-weak);
  color: var(--red);
}
.n-main {
  flex: 1;
  min-width: 0;
}
.n-l1 {
  font-size: 13.5px;
}
.n-l2 {
  font-size: 12px;
  color: var(--text-3);
  margin-top: 3px;
  display: flex;
  align-items: center;
  gap: 8px;
}
.kind {
  font-size: 10px;
  font-weight: 700;
  text-transform: uppercase;
  letter-spacing: 0.3px;
  padding: 2px 7px;
  border-radius: 20px;
  background: var(--gray-weak);
  color: var(--text-2);
}
.n-l2 .sq {
  width: 15px;
  height: 15px;
  font-size: 8.5px;
}
.n-when {
  font-size: 11.5px;
  color: var(--text-3);
  flex-shrink: 0;
  white-space: nowrap;
}
.n-dot {
  width: 8px;
  height: 8px;
  border-radius: 50%;
  background: var(--brand);
  flex-shrink: 0;
  margin-top: 14px;
}
.n-dot.hidden {
  visibility: hidden;
}
.empty {
  text-align: center;
  padding: 48px 20px;
  color: var(--text-3);
}
</style>
