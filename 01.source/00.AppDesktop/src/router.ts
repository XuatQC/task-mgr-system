import { createRouter, createWebHistory } from 'vue-router'
import { useAuthStore } from './stores/auth'
import UnlockView from './views/UnlockView.vue'
import DashboardView from './views/DashboardView.vue'
import ProjectHomeView from './views/ProjectHomeView.vue'
import TaskDetailView from './views/TaskDetailView.vue'
import ConnectorsView from './views/ConnectorsView.vue'
import AddConnectorView from './views/AddConnectorView.vue'
import RemindersView from './views/RemindersView.vue'
import TranslationView from './views/TranslationView.vue'
import NotificationsView from './views/NotificationsView.vue'
import SettingsView from './views/SettingsView.vue'

const router = createRouter({
  history: createWebHistory(),
  routes: [
    { path: '/unlock', name: 'unlock', component: UnlockView },
    { path: '/', name: 'dashboard', component: DashboardView },
    { path: '/project/:id', name: 'project', component: ProjectHomeView },
    { path: '/task/:id', name: 'task', component: TaskDetailView },
    { path: '/connectors', name: 'connectors', component: ConnectorsView },
    { path: '/connectors/add', name: 'add-connector', component: AddConnectorView },
    { path: '/reminders', name: 'reminders', component: RemindersView },
    { path: '/translation', name: 'translation', component: TranslationView },
    { path: '/notifications', name: 'notifications', component: NotificationsView },
    { path: '/settings', name: 'settings', component: SettingsView },
  ],
})

router.beforeEach(async (to) => {
  const auth = useAuthStore()
  await auth.checkState()
  // Spec §6.4: only force /unlock when the app has never been initialized
  // (must create a master password first). Once initialized, cached data is
  // viewable read-only while locked; secret-requiring actions surface a
  // Locked error and route back to /unlock on demand.
  if (!auth.initialized && to.path !== '/unlock') {
    return '/unlock'
  }
})

export default router
