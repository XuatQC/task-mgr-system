<template>
  <AppLayout>
    <template #sidebar>
      <ProjectSidebar
        :projects="store.projects"
        :counts="store.counts"
        :selected="selectedProject"
        @select="onSelectProject"
        @open-settings="router.push('/settings')"
      />
    </template>

    <header class="topbar">
      <h1>{{ t('tasks.title') }}</h1>
      <div class="spacer"></div>
      <span v-if="!auth.unlocked" class="locked-hint">🔒</span>
      <LangSwitch />
      <button type="button" class="btn btn-ghost" :disabled="syncing" @click="onSync">
        <span class="ico" aria-hidden="true">⟳</span>{{ t('tasks.sync') }}
      </button>
      <button type="button" class="btn btn-primary" @click="showModal = true">
        <span class="ico" aria-hidden="true">＋</span>{{ t('tasks.new') }}
      </button>
    </header>

    <TaskTabs :model-value="store.activeTab" @change="onSelectTab" />
    <FilterBar
      :source="sourceFilter"
      :hide-done="store.hideDone"
      @source="onSource"
      @search="onSearch"
      @hideDone="store.setHideDone"
    />

    <div class="list-scroll">
      <TaskList
        :tasks="store.visibleTasks"
        @toggle="store.toggleDone"
        @open-url="onOpenUrl"
        @delete="store.remove"
      >
        <template #row="{ task }">
          <TaskRow
            :task="task"
            :project-name="store.projectName(task.project_id)"
            @toggle="store.toggleDone"
            @open-url="onOpenUrl"
            @delete="store.remove"
          />
        </template>
      </TaskList>
    </div>

    <NewTodoModal
      v-if="showModal"
      :projects="store.projects"
      @save="onSave"
      @close="showModal = false"
    />
  </AppLayout>
</template>

<script setup lang="ts">
import { ref, onMounted, onBeforeUnmount } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRouter } from 'vue-router'
import { openUrl } from '@tauri-apps/plugin-opener'
import { useTasksStore } from '../stores/tasks'
import { useAuthStore } from '../stores/auth'
import { syncNow } from '../api/sync'
import type { NewTodo } from '../types'
import type { Tab } from '../components/TaskTabs.vue'
import AppLayout from '../components/AppLayout.vue'
import LangSwitch from '../components/LangSwitch.vue'
import ProjectSidebar from '../components/ProjectSidebar.vue'
import TaskTabs from '../components/TaskTabs.vue'
import FilterBar from '../components/FilterBar.vue'
import TaskList from '../components/TaskList.vue'
import TaskRow from '../components/TaskRow.vue'
import NewTodoModal from '../components/NewTodoModal.vue'

const { t } = useI18n()
const router = useRouter()
const store = useTasksStore()
const auth = useAuthStore()

const selectedProject = ref<number | null>(null)
const sourceFilter = ref('')
const showModal = ref(false)
const syncing = ref(false)

function onSelectTab(tab: Tab) {
  store.setTab(tab)
}

function onSelectProject(projectId: number | null) {
  selectedProject.value = projectId
  store.setFilter({ project_id: projectId ?? undefined })
}

function onSource(source: string) {
  sourceFilter.value = source
  store.setFilter({ source: source || undefined })
}

function onSearch(term: string) {
  store.setFilter({ search: term || undefined })
}

async function onSave(todo: NewTodo) {
  await store.create(todo)
  showModal.value = false
}

async function onSync() {
  syncing.value = true
  try {
    await syncNow()
    // tasks-updated event will trigger reload; reload defensively too.
    await store.load()
  } catch (e) {
    // If locked, send the user to unlock; otherwise surface nothing fatal.
    if (String(e).toLowerCase().includes('locked')) {
      router.push('/unlock')
    }
  } finally {
    syncing.value = false
  }
}

async function onOpenUrl(url: string) {
  await openUrl(url)
}

onMounted(async () => {
  await auth.checkState()
  await store.setTab(store.activeTab)
  store.subscribeUpdates()
})

onBeforeUnmount(() => {
  store.unsubscribeUpdates()
})
</script>

<style scoped>
.topbar {
  display: flex;
  align-items: center;
  gap: 0.6rem;
  padding: 1rem 1.5rem;
  background: var(--surface);
  border-bottom: 1px solid var(--border);
}
.topbar h1 {
  font-size: var(--fs-xl);
}
.spacer {
  flex: 1;
}
.locked-hint {
  font-size: 1.1rem;
}
.ico {
  font-size: 1.1em;
  line-height: 1;
}
.list-scroll {
  flex: 1;
  overflow-y: auto;
  padding: 1.25rem 1.5rem;
}
</style>
