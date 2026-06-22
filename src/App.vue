<script setup lang="ts">
import { ref } from 'vue'
import AppSidebar from './components/layout/AppSidebar.vue'
import DashboardView from './pages/DashboardView.vue'
import ImportView from './pages/ImportView.vue'
import NotionView from './pages/NotionView.vue'

const selectedProjectId = ref<number | null>(null)
const currentView = ref<'list' | 'calendar' | 'import' | 'notion'>('list')
const viewMode = ref<'list' | 'calendar'>('list')

function handleSelectProject(id: number | null) {
  selectedProjectId.value = id
  currentView.value = 'list'
  viewMode.value = 'list'
}

function handleNavigate(view: 'list' | 'calendar' | 'import' | 'notion') {
  if (view === 'list' || view === 'calendar') {
    viewMode.value = view
    currentView.value = view
  } else {
    currentView.value = view
  }
}
</script>

<template>
  <div class="app">
    <AppSidebar
      :current-view="currentView"
      @select-project="handleSelectProject"
      @navigate="handleNavigate"
    />
    <DashboardView
      v-if="currentView === 'list' || currentView === 'calendar'"
      :project-id="selectedProjectId"
      :view-mode="viewMode"
      @update:view-mode="viewMode = $event"
    />
    <ImportView v-else-if="currentView === 'import'" @imported="handleNavigate('list')" />
    <NotionView v-else-if="currentView === 'notion'" :project-id="selectedProjectId" />
  </div>
</template>

<style>
@import url('https://fonts.googleapis.com/css2?family=Inter:wght@300;400;500;600;700&display=swap');

:root {
  --primary: #6366f1;
  --primary-light: #818cf8;
  --primary-dark: #4f46e5;
  --accent: #f59e0b;
  --success: #10b981;
  --warning: #f59e0b;
  --danger: #ef4444;
  --bg: #f8fafc;
  --bg-dark: #0f172a;
  --bg-card: #ffffff;
  --text: #1e293b;
  --text-light: #64748b;
  --text-lighter: #94a3b8;
  --border: #e2e8f0;
  --shadow: 0 1px 3px rgba(0, 0, 0, 0.1);
  --shadow-lg: 0 10px 40px rgba(0, 0, 0, 0.1);
  --radius: 12px;
  --radius-sm: 8px;
  --transition: all 0.2s cubic-bezier(0.4, 0, 0.2, 1);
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
  background: var(--text-lighter);
  border-radius: 3px;
}

::-webkit-scrollbar-thumb:hover {
  background: var(--text-light);
}

/* Animations */
@keyframes fadeIn {
  from { opacity: 0; transform: translateY(10px); }
  to { opacity: 1; transform: translateY(0); }
}

@keyframes slideIn {
  from { opacity: 0; transform: translateX(-20px); }
  to { opacity: 1; transform: translateX(0); }
}

@keyframes scaleIn {
  from { opacity: 0; transform: scale(0.95); }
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