<script setup lang="ts">
import { ref, onMounted, computed, watch } from 'vue'
import { useDdl } from '../composables/useDdl'
import { useProject } from '../composables/useProject'
import DdlList from '../components/ddl/DdlList.vue'
import DdlForm from '../components/ddl/DdlForm.vue'
import DdlCalendar from '../components/ddl/DdlCalendar.vue'
import type { DdlItem, CreateDdlPayload } from '../types/ddl'

const props = defineProps<{
  projectId: number | null
  viewMode: 'list' | 'calendar'
}>()

const emit = defineEmits<{
  'update:viewMode': [mode: 'list' | 'calendar']
}>()

const { ddlList, fetchDdlList, createDdl, updateDdl, deleteDdl, toggleStatus } = useDdl()
const { projectList, fetchProjects } = useProject()

const showForm = ref(false)
const editingItem = ref<DdlItem | null>(null)

const currentProject = computed(() => {
  if (!props.projectId) return null
  return projectList.value.find(p => p.id === props.projectId)
})

const stats = computed(() => {
  const now = new Date()
  const urgent = ddlList.value.filter(d => {
    if (d.status === 2) return false
    const diff = new Date(d.ddl_time).getTime() - now.getTime()
    return diff > 0 && diff < 24 * 60 * 60 * 1000
  }).length
  const overdue = ddlList.value.filter(d => {
    if (d.status === 2) return false
    return new Date(d.ddl_time) < now
  }).length
  const completed = ddlList.value.filter(d => d.status === 2).length
  return { urgent, overdue, completed, total: ddlList.value.length }
})

onMounted(async () => {
  await fetchProjects()
  await loadData()
})

watch(() => props.projectId, () => {
  loadData()
})

async function loadData() {
  await fetchDdlList(props.projectId ?? undefined)
}

async function handleSubmit(payload: CreateDdlPayload) {
  if (editingItem.value) {
    await updateDdl(editingItem.value.id, payload)
  } else {
    await createDdl(payload)
  }
  showForm.value = false
  editingItem.value = null
}

function handleEdit(item: DdlItem) {
  editingItem.value = item
  showForm.value = true
}

async function handleDelete(id: number) {
  await deleteDdl(id)
}

async function handleToggle(id: number) {
  await toggleStatus(id)
}

function handleCalendarClick(item: DdlItem) {
  editingItem.value = item
  showForm.value = true
}
</script>

<template>
  <div class="dashboard">
    <header class="dashboard-header">
      <div class="header-left">
        <div class="title-group">
          <h1>{{ currentProject ? currentProject.name : '所有 DDL' }}</h1>
          <span class="subtitle">{{ stats.total }} 个任务</span>
        </div>
      </div>
      <div class="header-actions">
        <div class="view-toggle">
          <button
            :class="{ active: viewMode === 'list' }"
            @click="emit('update:viewMode', 'list')"
            title="列表视图"
          >
            <svg viewBox="0 0 20 20" fill="currentColor">
              <path fill-rule="evenodd" d="M3 4a1 1 0 011-1h12a1 1 0 110 2H4a1 1 0 01-1-1zm0 4a1 1 0 011-1h12a1 1 0 110 2H4a1 1 0 01-1-1zm0 4a1 1 0 011-1h12a1 1 0 110 2H4a1 1 0 01-1-1zm0 4a1 1 0 011-1h12a1 1 0 110 2H4a1 1 0 01-1-1z" clip-rule="evenodd"/>
            </svg>
          </button>
          <button
            :class="{ active: viewMode === 'calendar' }"
            @click="emit('update:viewMode', 'calendar')"
            title="日历视图"
          >
            <svg viewBox="0 0 20 20" fill="currentColor">
              <path fill-rule="evenodd" d="M6 2a1 1 0 00-1 1v1H4a2 2 0 00-2 2v10a2 2 0 002 2h12a2 2 0 002-2V6a2 2 0 00-2-2h-1V3a1 1 0 10-2 0v1H7V3a1 1 0 00-1-1zm0 5a1 1 0 000 2h8a1 1 0 100-2H6z" clip-rule="evenodd"/>
            </svg>
          </button>
        </div>
        <button class="btn-primary" @click="showForm = true; editingItem = null">
          <svg viewBox="0 0 20 20" fill="currentColor">
            <path fill-rule="evenodd" d="M10 5a1 1 0 011 1v3h3a1 1 0 110 2h-3v3a1 1 0 11-2 0v-3H6a1 1 0 110-2h3V6a1 1 0 011-1z" clip-rule="evenodd"/>
          </svg>
          新建 DDL
        </button>
      </div>
    </header>

    <div class="stats-bar">
      <div class="stat-item" :class="{ warning: stats.urgent > 0 }">
        <span class="stat-value">{{ stats.urgent }}</span>
        <span class="stat-label">即将到期</span>
      </div>
      <div class="stat-item" :class="{ danger: stats.overdue > 0 }">
        <span class="stat-value">{{ stats.overdue }}</span>
        <span class="stat-label">已过期</span>
      </div>
      <div class="stat-item success">
        <span class="stat-value">{{ stats.completed }}</span>
        <span class="stat-label">已完成</span>
      </div>
    </div>

    <main class="dashboard-content">
      <DdlList
        v-if="viewMode === 'list'"
        :items="ddlList"
        @toggle="handleToggle"
        @delete="handleDelete"
        @edit="handleEdit"
      />
      <DdlCalendar
        v-else
        :items="ddlList"
        @event-click="handleCalendarClick"
      />
    </main>

    <Transition name="modal">
      <div v-if="showForm" class="modal-overlay" @click.self="showForm = false">
        <DdlForm
          :item="editingItem"
          :default-project-id="projectId"
          @submit="handleSubmit"
          @cancel="showForm = false"
        />
      </div>
    </Transition>
  </div>
</template>

<style scoped>
.dashboard {
  flex: 1;
  display: flex;
  flex-direction: column;
  background: var(--bg);
  overflow: hidden;
  animation: fadeIn 0.3s ease;
}

.dashboard-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 20px 28px;
  background: var(--bg-card);
  border-bottom: 1px solid var(--border);
}

.title-group h1 {
  font-size: 22px;
  font-weight: 700;
  color: var(--text);
  letter-spacing: -0.5px;
}

.subtitle {
  font-size: 13px;
  color: var(--text-light);
  margin-top: 2px;
  display: block;
}

.header-actions {
  display: flex;
  align-items: center;
  gap: 12px;
}

.view-toggle {
  display: flex;
  background: var(--bg);
  border-radius: 10px;
  padding: 3px;
  gap: 2px;
}

.view-toggle button {
  padding: 8px 12px;
  border: none;
  background: transparent;
  border-radius: 8px;
  cursor: pointer;
  color: var(--text-light);
  transition: var(--transition);
  display: flex;
  align-items: center;
  justify-content: center;
}

.view-toggle button svg {
  width: 18px;
  height: 18px;
}

.view-toggle button:hover {
  color: var(--text);
  background: rgba(0, 0, 0, 0.05);
}

.view-toggle button.active {
  background: var(--bg-card);
  color: var(--primary);
  box-shadow: 0 1px 3px rgba(0, 0, 0, 0.1);
}

.btn-primary {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 10px 20px;
  background: linear-gradient(135deg, var(--primary), var(--primary-dark));
  color: white;
  border: none;
  border-radius: 10px;
  cursor: pointer;
  font-size: 14px;
  font-weight: 500;
  transition: var(--transition);
  box-shadow: 0 2px 8px rgba(99, 102, 241, 0.3);
}

.btn-primary svg {
  width: 16px;
  height: 16px;
}

.btn-primary:hover {
  transform: translateY(-1px);
  box-shadow: 0 4px 12px rgba(99, 102, 241, 0.4);
}

.btn-primary:active {
  transform: translateY(0);
}

.stats-bar {
  display: flex;
  gap: 16px;
  padding: 16px 28px;
  background: var(--bg-card);
  border-bottom: 1px solid var(--border);
}

.stat-item {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 16px;
  background: var(--bg);
  border-radius: 10px;
  min-width: 100px;
}

.stat-item.warning {
  background: rgba(245, 158, 11, 0.1);
}

.stat-item.warning .stat-value {
  color: var(--warning);
}

.stat-item.danger {
  background: rgba(239, 68, 68, 0.1);
}

.stat-item.danger .stat-value {
  color: var(--danger);
}

.stat-item.success {
  background: rgba(16, 185, 129, 0.1);
}

.stat-item.success .stat-value {
  color: var(--success);
}

.stat-value {
  font-size: 20px;
  font-weight: 700;
  color: var(--text);
}

.stat-label {
  font-size: 12px;
  color: var(--text-light);
}

.dashboard-content {
  flex: 1;
  padding: 24px 28px;
  overflow-y: auto;
}

.modal-overlay {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background: rgba(0, 0, 0, 0.5);
  backdrop-filter: blur(4px);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 1000;
}

.modal-enter-active,
.modal-leave-active {
  transition: all 0.3s ease;
}

.modal-enter-from,
.modal-leave-to {
  opacity: 0;
}

.modal-enter-from .ddl-form,
.modal-leave-to .ddl-form {
  transform: scale(0.95) translateY(20px);
}
</style>
