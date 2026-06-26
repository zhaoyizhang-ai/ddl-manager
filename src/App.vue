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
@import url('https://fonts.googleapis.com/css2?family=Instrument+Sans:wght@400;500;600;700&display=swap');

:root {
  --primary: #202322;
  --primary-light: #343837;
  --primary-dark: #121413;
  --accent: #3f7f72;
  --accent-soft: #e1f0eb;
  --success: #4b7b58;
  --warning: #b36b2c;
  --danger: #b95050;
  --bg: #f3f2ee;
  --bg-panel: #eeece6;
  --bg-card: #fffefa;
  --text: #202322;
  --text-light: #636a66;
  --text-lighter: #929890;
  --border: rgba(39, 45, 42, 0.11);
  --border-strong: rgba(39, 45, 42, 0.2);
  --shadow: 0 0 0 rgba(0, 0, 0, 0);
  --shadow-lg: 0 18px 50px rgba(28, 35, 32, 0.12);
  --radius: 12px;
  --radius-sm: 8px;
  --radius-xs: 6px;
  --transition: all 0.18s cubic-bezier(0.2, 0, 0, 1);
}

* {
  margin: 0;
  padding: 0;
  box-sizing: border-box;
}

body {
  font-family: 'Instrument Sans', -apple-system, BlinkMacSystemFont, sans-serif;
  background: var(--bg);
  color: var(--text);
  overflow: hidden;
  -webkit-font-smoothing: antialiased;
  text-rendering: optimizeLegibility;
  font-feature-settings: 'cv11' 1, 'ss01' 1;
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
  background: var(--bg);
}

/* Scrollbar */
::-webkit-scrollbar {
  width: 6px;
}

::-webkit-scrollbar-track {
  background: transparent;
}

::-webkit-scrollbar-thumb {
  background: #c8ccc3;
  border-radius: 3px;
}

::-webkit-scrollbar-thumb:hover {
  background: #aeb5aa;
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
