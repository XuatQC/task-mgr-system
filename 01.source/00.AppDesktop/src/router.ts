import { createRouter, createWebHistory } from 'vue-router'
import { useAuthStore } from './stores/auth'
import UnlockView from './views/UnlockView.vue'
import TasksView from './views/TasksView.vue'
import SettingsView from './views/SettingsView.vue'

const router = createRouter({
  history: createWebHistory(),
  routes: [
    { path: '/unlock', name: 'unlock', component: UnlockView },
    { path: '/', name: 'tasks', component: TasksView },
    { path: '/settings', name: 'settings', component: SettingsView },
  ],
})

router.beforeEach(async (to) => {
  const auth = useAuthStore()
  await auth.checkState()
  // Spec §6.4: only force /unlock when the app has never been initialized
  // (must create a master password first). Once initialized, tasks are
  // viewable read-only while locked; secret-requiring actions surface a
  // Locked error and route back to /unlock on demand.
  if (!auth.initialized && to.path !== '/unlock') {
    return '/unlock'
  }
})

export default router
