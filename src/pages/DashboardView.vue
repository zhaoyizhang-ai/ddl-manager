<script setup lang="ts">
import { ref, onMounted, computed, watch, onBeforeUnmount } from 'vue'
import { useDdl } from '../composables/useDdl'
import { useProject } from '../composables/useProject'
import DdlList from '../components/ddl/DdlList.vue'
import DdlForm from '../components/ddl/DdlForm.vue'
import DdlCalendar from '../components/ddl/DdlCalendar.vue'
import type { DdlItem, CreateDdlPayload } from '../types/ddl'

const props = defineProps<{
  projectId: number | null
  viewMode: 'list' | 'calendar' | 'history'
}>()

const emit = defineEmits<{
  'update:viewMode': [mode: 'list' | 'calendar' | 'history']
}>()

const { ddlList, fetchDdlList, createDdl, updateDdl, deleteDdl, toggleStatus } = useDdl()
const { projectList, fetchProjects } = useProject()

const showForm = ref(false)
const editingItem = ref<DdlItem | null>(null)
const deletingItem = ref<DdlItem | null>(null)
const currentHistory = computed(() => ddlList.value.filter(d => d.status === 2))
const activeItems = computed(() => ddlList.value.filter(d => d.status !== 2))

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
  window.addEventListener('keydown', handleGlobalShortcut)
})

onBeforeUnmount(() => {
  window.removeEventListener('keydown', handleGlobalShortcut)
})

watch(() => props.projectId, () => {
  loadData()
})

async function loadData() {
  await fetchDdlList()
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

function openCreateForm() {
  editingItem.value = null
  showForm.value = true
}

function requestDelete(item: DdlItem) {
  deletingItem.value = item
}

async function confirmDelete() {
  if (!deletingItem.value) return
  await deleteDdl(deletingItem.value.id)
  deletingItem.value = null
}

async function handleToggle(id: number) {
  await toggleStatus(id)
}

function handleCalendarClick(item: DdlItem) {
  editingItem.value = item
  showForm.value = true
}

function handleHistoryEdit(item: DdlItem) {
  handleEdit(item)
}

function handleGlobalShortcut(event: KeyboardEvent) {
  const target = event.target as HTMLElement | null
  const isTyping = target?.matches('input, textarea, select, [contenteditable="true"]')
  if (event.key === 'Escape') {
    if (deletingItem.value) {
      deletingItem.value = null
      return
    }
    if (showForm.value) {
      showForm.value = false
      editingItem.value = null
      return
    }
  }
  if ((event.metaKey || event.ctrlKey) && event.key.toLowerCase() === 'n' && !isTyping) {
    event.preventDefault()
    openCreateForm()
  }
}
</script>

<template>
  <div class="dashboard">
    <header class="dashboard-header">
      <div class="header-left">
        <div class="title-group">
          <h1>所有 DDL</h1>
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
        <button class="btn-primary" @click="openCreateForm" title="Command + N">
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
      <button class="history-pill" @click="emit('update:viewMode', 'history')">
        历史任务 {{ stats.completed }}
      </button>
    </div>

    <main class="dashboard-content">
      <DdlList
        v-if="viewMode === 'list'"
        :grouped="projectId == null"
        :items="activeItems"
        :projects="projectList"
        @toggle="handleToggle"
        @delete="requestDelete"
        @edit="handleEdit"
      />
      <DdlCalendar
        v-else-if="viewMode === 'calendar'"
        :items="activeItems"
        @event-click="handleCalendarClick"
      />
      <DdlList
        v-else
        :grouped="projectId == null"
        :items="currentHistory"
        :projects="projectList"
        variant="ghost"
        @toggle="handleToggle"
        @delete="requestDelete"
        @edit="handleHistoryEdit"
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

    <Transition name="modal">
      <div v-if="deletingItem" class="modal-overlay" @click.self="deletingItem = null">
        <div class="confirm-dialog">
          <h3>删除任务</h3>
          <p>确定删除「{{ deletingItem.title }}」吗？这个操作不能撤销。</p>
          <div class="confirm-actions">
            <button type="button" class="btn-secondary" @click="deletingItem = null">取消</button>
            <button type="button" class="btn-danger" @click="confirmDelete">删除</button>
          </div>
        </div>
      </div>
    </Transition>
  </div>
</template>

<style scoped>
.dashboard {
  flex: 1;
  display: flex;
  flex-direction: column;
  background: transparent;
  overflow: hidden;
  animation: fadeIn 0.3s ease;
}

.dashboard-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 24px 32px 14px;
  border-bottom: 1px solid rgba(39, 45, 42, 0.07);
  background: rgba(243, 242, 238, 0.78);
  backdrop-filter: blur(18px);
}

.title-group h1 {
  font-size: 26px;
  font-weight: 700;
  color: var(--primary);
  letter-spacing: 0;
  line-height: 1.05;
}

.subtitle {
  font-size: 12px;
  color: var(--text-light);
  margin-top: 8px;
  display: block;
}

.header-actions {
  display: flex;
  align-items: center;
  gap: 14px;
}

.view-toggle {
  display: flex;
  background: var(--bg-panel);
  border-radius: var(--radius-sm);
  padding: 3px;
  gap: 2px;
  border: 1px solid var(--border);
}

.view-toggle button {
  width: 32px;
  height: 30px;
  padding: 0;
  border: none;
  background: transparent;
  border-radius: 6px;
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
  color: var(--primary);
  background: rgba(255, 255, 255, 0.55);
}

.view-toggle button.active {
  background: var(--bg-card);
  color: var(--primary);
  box-shadow: 0 1px 2px rgba(28, 35, 32, 0.06);
}

.btn-primary {
  display: flex;
  align-items: center;
  gap: 6px;
  min-height: 36px;
  padding: 0 13px;
  background: var(--primary);
  color: #fffefa;
  border: 1px solid var(--primary);
  border-radius: var(--radius-sm);
  cursor: pointer;
  font-size: 13px;
  font-weight: 500;
  transition: var(--transition);
}

.btn-primary svg {
  width: 14px;
  height: 14px;
}

.btn-primary:hover {
  background: var(--primary-light);
  border-color: var(--primary-light);
}

.stats-bar {
  display: flex;
  gap: 22px;
  padding: 12px 32px;
  align-items: center;
  flex-wrap: wrap;
  border-bottom: 1px solid rgba(39, 45, 42, 0.07);
  background: rgba(243, 242, 238, 0.58);
}

.stat-item {
  display: flex;
  align-items: center;
  gap: 7px;
  padding: 0;
  background: transparent;
  border-radius: 0;
  min-width: 100px;
  border: none;
}

.stat-item.warning {
  background: transparent;
}

.stat-item.warning .stat-value {
  color: var(--warning);
}

.stat-item.danger {
  background: transparent;
}

.stat-item.danger .stat-value {
  color: var(--danger);
}

.stat-item.success {
  background: transparent;
}

.stat-item.success .stat-value {
  color: var(--success);
}

.stat-value {
  font-size: 17px;
  font-weight: 650;
  color: var(--primary);
}

.stat-label {
  font-size: 12px;
  color: var(--text-light);
}

.dashboard-content {
  flex: 1;
  padding: 12px 32px 28px;
  overflow-y: auto;
}

.history-pill {
  margin-left: auto;
  border: 1px solid var(--border);
  background: var(--bg-card);
  color: var(--primary);
  border-radius: var(--radius-sm);
  padding: 7px 10px;
  font-size: 12px;
  cursor: pointer;
  transition: var(--transition);
}

.history-pill:hover {
  border-color: var(--border-strong);
  background: #f8f8f4;
}

.modal-overlay {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background: rgba(21, 28, 25, 0.22);
  backdrop-filter: blur(4px);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 1000;
}

.confirm-dialog {
  width: min(420px, calc(100vw - 40px));
  background: var(--bg-card);
  border-radius: var(--radius);
  box-shadow: var(--shadow-lg);
  padding: 24px;
  border: 1px solid var(--border);
}

.confirm-dialog h3 {
  font-size: 18px;
  color: var(--primary);
  margin-bottom: 8px;
}

.confirm-dialog p {
  font-size: 14px;
  line-height: 1.6;
  color: var(--text-light);
}

.confirm-actions {
  display: flex;
  justify-content: flex-end;
  gap: 12px;
  margin-top: 24px;
}

.btn-secondary,
.btn-danger {
  padding: 10px 20px;
  border-radius: var(--radius-sm);
  font-size: 14px;
  font-weight: 500;
  cursor: pointer;
  transition: var(--transition);
}

.btn-secondary {
  background: var(--bg-card);
  border: 1px solid var(--border);
  color: var(--primary);
}

.btn-secondary:hover {
  background: #f8f8f4;
}

.btn-danger {
  border: none;
  color: white;
  background: var(--danger);
}

.btn-danger:hover {
  background: #aa5047;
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
