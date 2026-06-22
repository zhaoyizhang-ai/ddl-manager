<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useProject } from '../../composables/useProject'

const props = defineProps<{
  currentView: 'list' | 'calendar' | 'history' | 'import' | 'notion'
  selectedProjectId: number | null
}>()

const emit = defineEmits<{
  selectProject: [projectId: number | null]
  navigate: [view: 'list' | 'calendar' | 'history' | 'import' | 'notion']
}>()

const { projectList, fetchProjects, createProject, updateProject, deleteProject } = useProject()
const newProjectName = ref('')
const showAddForm = ref(false)
const editingProjectId = ref<number | null>(null)
const editingName = ref('')
const deletingProject = ref<{ id: number; name: string } | null>(null)

const projectColors = [
  '#D97706', '#B45309', '#92400E', '#78350F',
  '#DC2626', '#16A34A', '#0891B2', '#7C3AED',
]

onMounted(() => {
  fetchProjects()
})

function selectProject(id: number | null) {
  emit('selectProject', id)
  emit('navigate', 'list')
}

async function handleAddProject() {
  if (!newProjectName.value.trim()) return
  const color = projectColors[projectList.value.length % projectColors.length]
  await createProject(newProjectName.value.trim(), color)
  await fetchProjects()
  newProjectName.value = ''
  showAddForm.value = false
}

function toggleAddForm() {
  showAddForm.value = !showAddForm.value
  if (!showAddForm.value) {
    newProjectName.value = ''
  }
}

function requestDeleteProject(project: { id: number; name: string }) {
  deletingProject.value = project
}

async function confirmDeleteProject() {
  if (!deletingProject.value) return
  const deletedId = deletingProject.value.id
  await deleteProject(deletedId)
  deletingProject.value = null
  if (props.selectedProjectId === deletedId) {
    selectProject(null)
  }
}

function startEdit(project: { id: number; name: string }) {
  editingProjectId.value = project.id
  editingName.value = project.name
}

function cancelEdit() {
  editingProjectId.value = null
  editingName.value = ''
}

async function saveEdit(id: number) {
  if (!editingName.value.trim()) return
  await updateProject(id, editingName.value.trim())
  editingProjectId.value = null
  editingName.value = ''
}
</script>

<template>
  <aside class="sidebar">
    <div class="sidebar-header">
      <div class="logo">
        <span class="logo-icon">⏰</span>
        <span class="logo-text">DDL Manager</span>
      </div>
    </div>

    <nav class="sidebar-nav">
      <div class="nav-group">
        <div
          class="nav-item"
          :class="{ active: currentView === 'list' }"
          @click="emit('navigate', 'list')"
        >
          <svg class="nav-icon" viewBox="0 0 20 20" fill="currentColor">
            <path fill-rule="evenodd" d="M3 4a1 1 0 011-1h12a1 1 0 110 2H4a1 1 0 01-1-1zm0 4a1 1 0 011-1h12a1 1 0 110 2H4a1 1 0 01-1-1zm0 4a1 1 0 011-1h12a1 1 0 110 2H4a1 1 0 01-1-1zm0 4a1 1 0 011-1h12a1 1 0 110 2H4a1 1 0 01-1-1z" clip-rule="evenodd"/>
          </svg>
          <span>所有 DDL</span>
        </div>

        <div
          class="nav-item"
          :class="{ active: currentView === 'calendar' }"
          @click="emit('navigate', 'calendar')"
        >
          <svg class="nav-icon" viewBox="0 0 20 20" fill="currentColor">
            <path fill-rule="evenodd" d="M6 2a1 1 0 00-1 1v1H4a2 2 0 00-2 2v10a2 2 0 002 2h12a2 2 0 002-2V6a2 2 0 00-2-2h-1V3a1 1 0 10-2 0v1H7V3a1 1 0 00-1-1zm0 5a1 1 0 000 2h8a1 1 0 100-2H6z" clip-rule="evenodd"/>
          </svg>
          <span>日历</span>
        </div>

        <div
          class="nav-item"
          :class="{ active: currentView === 'history' }"
          @click="emit('navigate', 'history')"
        >
          <svg class="nav-icon" viewBox="0 0 20 20" fill="currentColor">
            <path fill-rule="evenodd" d="M10 2a8 8 0 100 16 8 8 0 000-16zm1 4a1 1 0 10-2 0v4.382l2.447 2.447a1 1 0 101.414-1.414L11 9.586V6z" clip-rule="evenodd"/>
          </svg>
          <span>历史任务</span>
        </div>

        <div class="nav-divider"></div>

        <div
          class="nav-item"
          :class="{ active: currentView === 'import' }"
          @click="emit('navigate', 'import')"
        >
          <svg class="nav-icon" viewBox="0 0 20 20" fill="currentColor">
            <path fill-rule="evenodd" d="M3 17a1 1 0 011-1h12a1 1 0 110 2H4a1 1 0 01-1-1zM6.293 6.707a1 1 0 010-1.414l3-3a1 1 0 011.414 0l3 3a1 1 0 01-1.414 1.414L11 5.414V13a1 1 0 11-2 0V5.414L7.707 6.707a1 1 0 01-1.414 0z" clip-rule="evenodd"/>
          </svg>
          <span>教学网导入</span>
        </div>

        <div
          class="nav-item"
          :class="{ active: currentView === 'notion' }"
          @click="emit('navigate', 'notion')"
        >
          <svg class="nav-icon" viewBox="0 0 20 20" fill="currentColor">
            <path fill-rule="evenodd" d="M3 4a1 1 0 011-1h12a1 1 0 110 2H4a1 1 0 01-1-1zm0 4a1 1 0 011-1h12a1 1 0 110 2H4a1 1 0 01-1-1zm0 4a1 1 0 011-1h12a1 1 0 110 2H4a1 1 0 01-1-1zm0 4a1 1 0 011-1h12a1 1 0 110 2H4a1 1 0 01-1-1z" clip-rule="evenodd"/>
          </svg>
          <span>导出到 Notion</span>
        </div>
      </div>

      <div class="nav-group">
        <div class="nav-group-header">
          <span>项目 / 课程</span>
          <button class="btn-add" @click="toggleAddForm">
            <svg viewBox="0 0 20 20" fill="currentColor">
              <path fill-rule="evenodd" d="M10 5a1 1 0 011 1v3h3a1 1 0 110 2h-3v3a1 1 0 11-2 0v-3H6a1 1 0 110-2h3V6a1 1 0 011-1z" clip-rule="evenodd"/>
            </svg>
          </button>
        </div>

        <Transition name="slide">
          <div v-if="showAddForm" class="add-form">
            <input
              v-model="newProjectName"
              placeholder="输入项目名称..."
              @keyup.enter="handleAddProject"
              @keyup.escape="toggleAddForm"
              autofocus
            />
            <button class="btn-confirm" @click="handleAddProject">
              <svg viewBox="0 0 20 20" fill="currentColor">
                <path fill-rule="evenodd" d="M16.707 5.293a1 1 0 010 1.414l-8 8a1 1 0 01-1.414 0l-4-4a1 1 0 011.414-1.414L8 12.586l7.293-7.293a1 1 0 011.414 0z" clip-rule="evenodd"/>
              </svg>
            </button>
          </div>
        </Transition>

        <div
          v-for="(project, index) in projectList"
          :key="project.id"
          class="nav-item project-item"
          :class="{ active: currentView === 'list' && selectedProjectId === project.id }"
          :style="{ animationDelay: `${index * 50}ms` }"
          @click="selectProject(project.id)"
        >
          <template v-if="editingProjectId === project.id">
            <input
              v-model="editingName"
              class="edit-input"
              @keyup.enter="saveEdit(project.id)"
              @keyup.escape="cancelEdit"
              @click.stop
              autofocus
            />
            <button class="btn-text save" @click.stop="saveEdit(project.id)">保存</button>
            <button class="btn-text cancel" @click.stop="cancelEdit">取消</button>
          </template>
          <template v-else>
            <span class="project-name">{{ project.name }}</span>
            <button class="btn-edit" @click.stop="startEdit(project)">
              <svg viewBox="0 0 20 20" fill="currentColor">
                <path d="M13.586 3.586a2 2 0 112.828 2.828l-.793.793-2.828-2.828.793-.793zM11.379 5.793L3 14.172V17h2.828l8.38-8.379-2.83-2.828z"/>
              </svg>
            </button>
            <button class="btn-delete" @click.stop="requestDeleteProject(project)" title="删除课程">
              <svg viewBox="0 0 20 20" fill="currentColor">
                <path fill-rule="evenodd" d="M9 2a1 1 0 00-.894.553L7.382 4H4a1 1 0 000 2v10a2 2 0 002 2h8a2 2 0 002-2V6a1 1 0 100-2h-3.382l-.724-1.447A1 1 0 0011 2H9zM7 8a1 1 0 012 0v6a1 1 0 11-2 0V8zm5-1a1 1 0 00-1 1v6a1 1 0 102 0V8a1 1 0 00-1-1z" clip-rule="evenodd"/>
              </svg>
            </button>
          </template>
        </div>
      </div>
    </nav>

    <div class="sidebar-footer">
      <div class="user-info">
        <div class="avatar">🎓</div>
        <span>DDL Manager v0.1</span>
      </div>
    </div>

    <Transition name="fade">
      <div v-if="deletingProject" class="confirm-overlay" @click.self="deletingProject = null">
        <div class="confirm-dialog">
          <h3>删除课程</h3>
          <p>确定删除「{{ deletingProject.name }}」吗？该课程下的 DDL 会一起删除，且不能撤销。</p>
          <div class="confirm-actions">
            <button type="button" class="btn-cancel" @click="deletingProject = null">取消</button>
            <button type="button" class="btn-danger" @click="confirmDeleteProject">删除</button>
          </div>
        </div>
      </div>
    </Transition>
  </aside>
</template>

<style scoped>
.sidebar {
  width: 260px;
  background: linear-gradient(180deg, #151515 0%, #0F0F10 100%);
  color: #F5F5F2;
  display: flex;
  flex-direction: column;
  height: 100vh;
  border-right: 1px solid rgba(255, 255, 255, 0.06);
  position: relative;
}

.sidebar-header {
  padding: 24px 20px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.06);
}

.logo {
  display: flex;
  align-items: center;
  gap: 12px;
}

.logo-icon {
  font-size: 24px;
}

.logo-text {
  font-size: 16px;
  font-weight: 600;
  color: #F5F5F2;
  letter-spacing: -0.3px;
}

.sidebar-nav {
  flex: 1;
  overflow-y: auto;
  padding: 16px 12px;
}

.nav-group {
  margin-bottom: 24px;
}

.nav-divider {
  height: 1px;
  background: rgba(255, 255, 255, 0.08);
  margin: 8px 12px;
}

.nav-group-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 8px 12px;
  font-size: 11px;
  font-weight: 600;
  color: rgba(245, 245, 242, 0.62);
  text-transform: uppercase;
  letter-spacing: 1px;
}

.btn-add {
  width: 24px;
  height: 24px;
  border: none;
  background: rgba(255, 255, 255, 0.06);
  color: rgba(245, 245, 242, 0.72);
  border-radius: 6px;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: var(--transition);
}

.btn-add:hover {
  background: rgba(255, 255, 255, 0.12);
  color: #FFFFFF;
}

.btn-add svg {
  width: 14px;
  height: 14px;
}

.nav-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 14px;
  border-radius: 8px;
  cursor: pointer;
  transition: var(--transition);
  margin-bottom: 2px;
  animation: slideIn 0.3s ease forwards;
  opacity: 0;
}

.nav-item:hover {
  background: rgba(255, 255, 255, 0.06);
}

.nav-item.active {
  background: rgba(255, 255, 255, 0.10);
  color: #FFFFFF;
}

.nav-icon {
  width: 18px;
  height: 18px;
  opacity: 0.6;
}

.nav-item.active .nav-icon {
  opacity: 1;
  color: #FFFFFF;
}

.add-form {
  display: flex;
  gap: 8px;
  padding: 8px 12px;
  animation: fadeIn 0.2s ease;
}

.add-form input {
  flex: 1;
  padding: 8px 12px;
  border: 1px solid rgba(255, 255, 255, 0.12);
  background: rgba(255, 255, 255, 0.06);
  color: #FFFFFF;
  border-radius: 8px;
  font-size: 13px;
  transition: var(--transition);
}

.add-form input:focus {
  outline: none;
  border-color: rgba(255, 255, 255, 0.28);
  box-shadow: 0 0 0 2px rgba(255, 255, 255, 0.08);
}

.btn-confirm {
  width: 36px;
  height: 36px;
  border: none;
  background: #FFFFFF;
  color: #111111;
  border-radius: 8px;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: var(--transition);
}

.btn-confirm:hover {
  background: #F4F4F5;
}

.btn-confirm svg {
  width: 16px;
  height: 16px;
}

.project-item {
  position: relative;
  gap: 8px;
}

.project-item:has(.edit-input) .project-name {
  display: none;
}

.project-name {
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 14px;
}

.edit-input {
  flex: 1;
  min-width: 0;
  padding: 4px 8px;
  border: 1px solid rgba(255, 255, 255, 0.24);
  background: #FFFFFF;
  color: #1C1917;
  border-radius: 6px;
  font-size: 14px;
  outline: none;
}

.project-item:has(.edit-input) {
  align-items: center;
}

.btn-text {
  border: 1px solid #E7E5E4;
  background: #FFFFFF;
  color: #1C1917;
  border-radius: 6px;
  font-size: 12px;
  height: 24px;
  padding: 0 8px;
  cursor: pointer;
  flex-shrink: 0;
}

.btn-text.save {
  background: #1C1917;
  color: #FAFAF8;
  border-color: #1C1917;
}

.btn-text.cancel:hover {
  background: #F5F5F4;
}

.btn-text.save:hover {
  background: #292524;
}

.btn-edit {
  opacity: 0;
  background: none;
  border: none;
  color: rgba(245, 245, 242, 0.72);
  cursor: pointer;
  width: 24px;
  height: 24px;
  border-radius: 6px;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: var(--transition);
}

.btn-edit svg {
  width: 14px;
  height: 14px;
}

.project-item:hover .btn-edit {
  opacity: 0.6;
}

.btn-edit:hover {
  opacity: 1 !important;
  background: rgba(255, 255, 255, 0.08);
  color: #FFFFFF;
}

.btn-delete {
  opacity: 0;
  background: none;
  border: none;
  color: rgba(245, 245, 242, 0.44);
  cursor: pointer;
  width: 24px;
  height: 24px;
  border-radius: 6px;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: var(--transition);
}

.btn-delete svg {
  width: 14px;
  height: 14px;
}

.project-item:hover .btn-delete {
  opacity: 0.6;
}

.btn-delete:hover {
  opacity: 1 !important;
  background: rgba(239, 68, 68, 0.16);
  color: #FCA5A5;
}

.confirm-overlay {
  position: fixed;
  inset: 0;
  z-index: 1200;
  display: flex;
  align-items: center;
  justify-content: center;
  background: rgba(17, 17, 17, 0.36);
  backdrop-filter: blur(10px);
}

.confirm-dialog {
  width: min(420px, calc(100vw - 40px));
  padding: 24px;
  border-radius: 12px;
  color: #111111;
  background: #FFFFFF;
  box-shadow: 0 20px 60px rgba(0, 0, 0, 0.14);
}

.confirm-dialog h3 {
  font-size: 18px;
  margin-bottom: 8px;
}

.confirm-dialog p {
  font-size: 14px;
  line-height: 1.6;
  color: #5F6368;
}

.confirm-actions {
  display: flex;
  justify-content: flex-end;
  gap: 12px;
  margin-top: 24px;
}

.btn-cancel,
.btn-danger {
  padding: 10px 20px;
  border-radius: 8px;
  font-size: 14px;
  font-weight: 500;
  cursor: pointer;
  transition: var(--transition);
}

.btn-cancel {
  color: #1C1917;
  border: 1px solid #E7E5E4;
  background: #FFFFFF;
}

.btn-cancel:hover {
  background: #F5F5F4;
}

.btn-danger {
  color: white;
  border: none;
  background: #DC2626;
}

.btn-danger:hover {
  background: #B91C1C;
}

.sidebar-footer {
  padding: 16px 20px;
  border-top: 1px solid #E7E5E4;
}

.user-info {
  display: flex;
  align-items: center;
  gap: 10px;
  font-size: 12px;
  color: #A8A29E;
}

.avatar {
  width: 32px;
  height: 32px;
  background: #F5F5F4;
  border-radius: 8px;
  display: flex;
  align-items: center;
  justify-content: center;
  font-size: 16px;
}

/* Transitions */
.slide-enter-active,
.slide-leave-active {
  transition: all 0.3s ease;
}

.slide-enter-from,
.slide-leave-to {
  opacity: 0;
  max-height: 0;
  transform: translateY(-10px);
}

.slide-enter-to,
.slide-leave-from {
  opacity: 1;
  max-height: 60px;
}
</style>
