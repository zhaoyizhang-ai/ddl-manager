<script setup lang="ts">
import { ref, onMounted, onBeforeUnmount } from 'vue'
import AppSidebar from './components/layout/AppSidebar.vue'
import DashboardView from './pages/DashboardView.vue'
import ImportView from './pages/ImportView.vue'
import NotionView from './pages/NotionView.vue'
import { useProject } from './composables/useProject'

const selectedProjectId = ref<number | null>(null)
const currentView = ref<'list' | 'calendar' | 'history' | 'import' | 'notion'>('list')
const viewMode = ref<'list' | 'calendar' | 'history'>('list')
const dashboardRefreshKey = ref(0)
const { fetchProjects } = useProject()

function handleSelectProject(id: number | null) {
  selectedProjectId.value = id
  currentView.value = 'list'
  viewMode.value = 'list'
}

function handleNavigate(view: 'list' | 'calendar' | 'history' | 'import' | 'notion') {
  if (view === 'list' || view === 'calendar' || view === 'history') {
    selectedProjectId.value = null
    viewMode.value = view
    currentView.value = view
  } else {
    currentView.value = view
  }
}

async function handleImported() {
  await fetchProjects()
  selectedProjectId.value = null
  viewMode.value = 'list'
  currentView.value = 'list'
  dashboardRefreshKey.value += 1
}

function handleGlobalShortcut(event: KeyboardEvent) {
  const target = event.target as HTMLElement | null
  const isTyping = target?.matches('input, textarea, select, [contenteditable="true"]')
  if (!(event.metaKey || event.ctrlKey) || isTyping) return

  switch (event.key) {
    case '1':
      event.preventDefault()
      handleNavigate('list')
      break
    case '2':
      event.preventDefault()
      handleNavigate('calendar')
      break
    case '3':
      event.preventDefault()
      handleNavigate('history')
      break
    case '4':
      event.preventDefault()
      handleNavigate('import')
      break
    case '5':
      event.preventDefault()
      handleNavigate('notion')
      break
  }
}

onMounted(() => {
  window.addEventListener('keydown', handleGlobalShortcut)
})

onBeforeUnmount(() => {
  window.removeEventListener('keydown', handleGlobalShortcut)
})
</script>

<template>
  <div class="app">
    <AppSidebar
      :current-view="currentView"
      :selected-project-id="selectedProjectId"
      @select-project="handleSelectProject"
      @navigate="handleNavigate"
    />
    <DashboardView
      v-if="currentView === 'list' || currentView === 'calendar' || currentView === 'history'"
      :key="dashboardRefreshKey"
      :project-id="selectedProjectId"
      :view-mode="viewMode"
      @update:view-mode="viewMode = $event"
    />
    <ImportView v-else-if="currentView === 'import'" @imported="handleImported" />
    <NotionView v-else-if="currentView === 'notion'" :project-id="selectedProjectId" />
  </div>
</template>

<style>
@import url('https://fonts.googleapis.com/css2?family=Geist:wght@400;500;600;700;800&display=swap');

:root {
  --primary: #2b241f;
  --primary-light: #40342d;
  --primary-dark: #1d1713;
  --accent: #bc6a46;
  --accent-soft: #f4e6da;
  --success: #5b7c60;
  --warning: #b16b39;
  --danger: #b75950;
  --bg: #f6f1e8;
  --bg-panel: #fbf6ef;
  --bg-card: #fffdfa;
  --text: #2b241f;
  --text-light: #6f655d;
  --text-lighter: #9b8f84;
  --border: rgba(76, 58, 44, 0.12);
  --border-strong: rgba(76, 58, 44, 0.2);
  --shadow: 0 0 0 rgba(0, 0, 0, 0);
  --shadow-lg: 0 10px 24px rgba(72, 52, 35, 0.04);
  --radius: 18px;
  --radius-sm: 12px;
  --radius-xs: 10px;
  --transition: all 0.18s cubic-bezier(0.2, 0, 0, 1);
}

* {
  margin: 0;
  padding: 0;
  box-sizing: border-box;
}

body {
  font-family: 'Geist', -apple-system, BlinkMacSystemFont, sans-serif;
  background: var(--bg);
  color: var(--text);
  overflow: hidden;
  -webkit-font-smoothing: antialiased;
  text-rendering: optimizeLegibility;
}

button,
input,
select,
textarea {
  font: inherit;
}

.app {
  display: flex;
  height: 100vh;
  background: #f6f1e8;
}

/* Scrollbar */
::-webkit-scrollbar {
  width: 6px;
}

::-webkit-scrollbar-track {
  background: transparent;
}

::-webkit-scrollbar-thumb {
  background: #d5c7b8;
  border-radius: 3px;
}

::-webkit-scrollbar-thumb:hover {
  background: #baa693;
}

/* Animations */
@keyframes fadeIn {
  from { opacity: 0; transform: translateY(6px); }
  to { opacity: 1; transform: translateY(0); }
}

@keyframes slideIn {
  from { opacity: 0; transform: translateX(-8px); }
  to { opacity: 1; transform: translateX(0); }
}

@keyframes scaleIn {
  from { opacity: 0; transform: scale(0.985); }
  to { opacity: 1; transform: scale(1); }
}

.fade-enter-active,
.fade-leave-active {
  transition: opacity 0.3s ease;
}

.fade-enter-from,
.fade-leave-to {
  opacity: 0;
}
</style>
