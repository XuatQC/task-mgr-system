<template>
  <div class="gbar">
    <RouterLink to="/" class="glogo" :title="t('app.name')">T</RouterLink>
    <RouterLink class="gl" :class="{ on: isDashboard }" to="/">{{ t('nav.dashboard') }}</RouterLink>
    <RouterLink class="gl" :class="{ on: startsWith('/reminders') }" to="/reminders">{{ t('nav.reminders') }}</RouterLink>
    <RouterLink class="gl" :class="{ on: startsWith('/translation') }" to="/translation">{{ t('nav.translation') }}</RouterLink>
    <RouterLink class="gl" :class="{ on: startsWith('/connectors') }" to="/connectors">{{ t('nav.connectors') }}</RouterLink>

    <input class="gsearch" :placeholder="t('nav.searchPlaceholder')" />

    <RouterLink class="gicon" :class="{ on: startsWith('/notifications') }" to="/notifications" :title="t('nav.notifications')">
      🔔
      <span v-if="unread > 0" class="dot-badge">{{ unread }}</span>
    </RouterLink>
    <RouterLink class="gicon" :class="{ on: startsWith('/settings') }" to="/settings" :title="t('nav.settings')">⚙</RouterLink>

    <span v-if="!auth.unlocked" class="glock" :title="t('nav.locked')">🔒</span>
    <div class="gspace">🏢 {{ t('nav.space') }}</div>
    <div class="gav">Me</div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, RouterLink } from 'vue-router'
import { useAuthStore } from '../stores/auth'
import { useNotificationsStore } from '../stores/notifications'

const { t } = useI18n()
const route = useRoute()
const auth = useAuthStore()
const notifications = useNotificationsStore()

const unread = computed(() => notifications.unreadCount)
const startsWith = (p: string) => route.path === p || route.path.startsWith(p + '/') || route.path.startsWith(p)
// Dashboard owns the project/task drill-down flow (see mock gallery).
const isDashboard = computed(
  () => route.path === '/' || route.path.startsWith('/project') || route.path.startsWith('/task'),
)
</script>

<style scoped>
.gbar {
  display: flex;
  align-items: center;
  gap: 4px;
  background: var(--surface);
  border-bottom: 1px solid var(--border);
  color: var(--text);
  padding: 0 16px;
  height: 48px;
  flex-shrink: 0;
}
.glogo {
  width: 26px;
  height: 26px;
  border-radius: 6px;
  background: linear-gradient(135deg, var(--brand), var(--purple));
  color: #fff;
  display: grid;
  place-items: center;
  font-weight: 700;
  font-size: 14px;
  margin-right: 10px;
}
.gl {
  color: var(--text-2);
  font-size: 13.5px;
  font-weight: 550;
  padding: 8px 11px;
  border-radius: 7px;
}
.gl:hover {
  background: var(--gray-weak);
  color: var(--text);
}
.gl.on {
  background: var(--brand-weak);
  color: var(--brand);
  font-weight: 650;
}
.gsearch {
  margin-left: auto;
  background: var(--surface-2);
  border: 1px solid var(--border-strong);
  border-radius: 20px;
  padding: 7px 14px;
  color: var(--text);
  font-size: 12.5px;
  width: 220px;
}
.gsearch::placeholder {
  color: var(--text-3);
}
.gicon {
  width: 34px;
  height: 34px;
  border-radius: 8px;
  display: grid;
  place-items: center;
  font-size: 16px;
  color: var(--text-2);
  cursor: pointer;
  position: relative;
  margin-left: 6px;
}
.gicon:hover {
  background: var(--gray-weak);
  color: var(--text);
}
.gicon.on {
  background: var(--brand-weak);
  color: var(--brand);
}
.dot-badge {
  position: absolute;
  top: 4px;
  right: 4px;
  min-width: 15px;
  height: 15px;
  padding: 0 3px;
  border-radius: 20px;
  background: var(--red);
  color: #fff;
  font-size: 9.5px;
  font-weight: 700;
  display: grid;
  place-items: center;
  border: 1.5px solid var(--surface);
}
.glock {
  margin-left: 8px;
  font-size: 14px;
}
.gspace {
  display: flex;
  align-items: center;
  gap: 7px;
  margin-left: 10px;
  font-size: 12.5px;
  font-weight: 600;
  color: var(--text-2);
}
.gav {
  width: 28px;
  height: 28px;
  border-radius: 50%;
  background: var(--purple);
  color: #fff;
  display: grid;
  place-items: center;
  font-size: 11px;
  font-weight: 700;
  margin-left: 10px;
}
</style>
