<script setup lang="ts">
import { ref } from 'vue'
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
      v-if="currentView === 'list' || currentView === 'calendar'"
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
@import url('https://fonts.googleapis.com/css2?family=Inter:ital,wght@0,400;0,500;0,600;0,700;1,400&display=swap');

:root {
  --primary: #111111;
  --primary-light: #2A2A2A;
  --primary-dark: #000000;
  --accent: #6B7280;
  --success: #0F766E;
  --warning: #B45309;
  --danger: #B42318;
  --bg: #F7F5F0;
  --bg-dark: #111111;
  --bg-card: #FFFFFF;
  --text: #111111;
  --text-light: #5F6368;
  --text-lighter: #8A8F98;
  --border: rgba(17, 17, 17, 0.08);
  --shadow: 0 1px 2px rgba(17, 17, 17, 0.04);
  --shadow-lg: 0 10px 30px rgba(17, 17, 17, 0.08);
  --radius: 14px;
  --radius-sm: 10px;
  --transition: all 0.18s cubic-bezier(0.2, 0, 0, 1);
}

* {
  margin: 0;
  padding: 0;
  box-sizing: border-box;
}

body {
  font-family: 'Inter', -apple-system, BlinkMacSystemFont, sans-serif;
  background: var(--bg);
  color: var(--text);
  overflow: hidden;
  -webkit-font-smoothing: antialiased;
  text-rendering: optimizeLegibility;
}

.app {
  display: flex;
  height: 100vh;
}

/* Scrollbar */
::-webkit-scrollbar {
  width: 6px;
}

::-webkit-scrollbar-track {
  background: transparent;
}

::-webkit-scrollbar-thumb {
  background: #D6D3D1;
  border-radius: 3px;
}

::-webkit-scrollbar-thumb:hover {
  background: #A8A29E;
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
