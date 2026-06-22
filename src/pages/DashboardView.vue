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
  background: #FAFAF8;
  overflow: hidden;
  animation: fadeIn 0.3s ease;
}

.dashboard-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 20px 28px;
  background: #FFFFFF;
  border-bottom: 1px solid #E7E5E4;
}

.title-group h1 {
  font-size: 20px;
  font-weight: 600;
  color: #1C1917;
  letter-spacing: -0.3px;
}

.subtitle {
  font-size: 13px;
  color: #78716C;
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
  background: #F5F5F4;
  border-radius: 8px;
  padding: 3px;
  gap: 2px;
}

.view-toggle button {
  padding: 8px 12px;
  border: none;
  background: transparent;
  border-radius: 6px;
  cursor: pointer;
  color: #78716C;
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
  color: #1C1917;
  background: #E7E5E4;
}

.view-toggle button.active {
  background: #FFFFFF;
  color: #1C1917;
  box-shadow: 0 1px 2px rgba(0, 0, 0, 0.06);
}

.btn-primary {
  display: flex;
  align-items: center;
  gap: 8px;
  padding: 10px 20px;
  background: #1C1917;
  color: #FAFAF8;
  border: none;
  border-radius: 8px;
  cursor: pointer;
  font-size: 14px;
  font-weight: 500;
  transition: var(--transition);
}

.btn-primary svg {
  width: 16px;
  height: 16px;
}

.btn-primary:hover {
  background: #292524;
}

.btn-primary:active {
  background: #44403C;
}

.stats-bar {
  display: flex;
  gap: 16px;
  padding: 16px 28px;
  background: #FFFFFF;
  border-bottom: 1px solid #E7E5E4;
}

.stat-item {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 10px 16px;
  background: #FAFAF8;
  border-radius: 8px;
  min-width: 100px;
  border: 1px solid #E7E5E4;
}

.stat-item.warning {
  background: #FFFBEB;
  border-color: #FDE68A;
}

.stat-item.warning .stat-value {
  color: #D97706;
}

.stat-item.danger {
  background: #FEF2F2;
  border-color: #FECACA;
}

.stat-item.danger .stat-value {
  color: #DC2626;
}

.stat-item.success {
  background: #F0FDF4;
  border-color: #BBF7D0;
}

.stat-item.success .stat-value {
  color: #16A34A;
}

.stat-value {
  font-size: 20px;
  font-weight: 700;
  color: #1C1917;
}

.stat-label {
  font-size: 12px;
  color: #78716C;
}

.dashboard-content {
  flex: 1;
  padding: 24px 28px;
  overflow-y: auto;
}

.history-pill {
  margin-left: auto;
  border: 1px solid rgba(17, 17, 17, 0.08);
  background: #FFFFFF;
  color: #111111;
  border-radius: 999px;
  padding: 8px 14px;
  font-size: 12px;
  cursor: pointer;
  transition: var(--transition);
}

.history-pill:hover {
  background: #F5F3EE;
}

.modal-overlay {
  position: fixed;
  top: 0;
  left: 0;
  right: 0;
  bottom: 0;
  background: rgba(28, 25, 23, 0.4);
  backdrop-filter: blur(4px);
  display: flex;
  align-items: center;
  justify-content: center;
  z-index: 1000;
}

.confirm-dialog {
  width: min(420px, calc(100vw - 40px));
  background: #FFFFFF;
  border-radius: 12px;
  box-shadow: 0 16px 48px rgba(0, 0, 0, 0.12);
  padding: 24px;
}

.confirm-dialog h3 {
  font-size: 18px;
  color: #1C1917;
  margin-bottom: 8px;
}

.confirm-dialog p {
  font-size: 14px;
  line-height: 1.6;
  color: #78716C;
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
  border-radius: 8px;
  font-size: 14px;
  font-weight: 500;
  cursor: pointer;
  transition: var(--transition);
}

.btn-secondary {
  background: #FFFFFF;
  border: 1px solid #E7E5E4;
  color: #1C1917;
}

.btn-secondary:hover {
  background: #F5F5F4;
}

.btn-danger {
  border: none;
  color: white;
  background: #DC2626;
}

.btn-danger:hover {
  background: #B91C1C;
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
