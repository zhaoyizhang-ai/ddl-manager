<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useProject } from '../../composables/useProject'

const props = defineProps<{
  currentView: 'list' | 'calendar' | 'import' | 'notion'
}>()

const emit = defineEmits<{
  selectProject: [projectId: number | null]
  navigate: [view: 'list' | 'calendar' | 'import' | 'notion']
}>()

const { projectList, fetchProjects, createProject, deleteProject } = useProject()
const selectedProjectId = ref<number | null>(null)
const newProjectName = ref('')
const showAddForm = ref(false)

const projectColors = [
  '#6366f1', '#8b5cf6', '#ec4899', '#f43f5e',
  '#f59e0b', '#10b981', '#06b6d4', '#3b82f6',
]

onMounted(() => {
  fetchProjects()
})

function selectProject(id: number | null) {
  selectedProjectId.value = id
  emit('selectProject', id)
  emit('navigate', 'list')
}

async function handleAddProject() {
  if (!newProjectName.value.trim()) return
  const color = projectColors[projectList.value.length % projectColors.length]
  await createProject(newProjectName.value.trim(), color)
  newProjectName.value = ''
  showAddForm.value = false
}

async function handleDeleteProject(id: number) {
  await deleteProject(id)
  if (selectedProjectId.value === id) {
    selectProject(null)
  }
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
          <button class="btn-add" @click="showAddForm = !showAddForm">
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
          <span class="project-dot" :style="{ background: project.color }"></span>
          <span class="project-name">{{ project.name }}</span>
          <button class="btn-delete" @click.stop="handleDeleteProject(project.id)">
            <svg viewBox="0 0 20 20" fill="currentColor">
              <path fill-rule="evenodd" d="M4.293 4.293a1 1 0 011.414 0L10 8.586l4.293-4.293a1 1 0 111.414 1.414L11.414 10l4.293 4.293a1 1 0 01-1.414 1.414L10 11.414l-4.293 4.293a1 1 0 01-1.414-1.414L8.586 10 4.293 5.707a1 1 0 010-1.414z" clip-rule="evenodd"/>
            </svg>
          </button>
        </div>
      </div>
    </nav>

    <div class="sidebar-footer">
      <div class="user-info">
        <div class="avatar">🎓</div>
        <span>DDL Manager v0.1</span>
      </div>
    </div>
  </aside>
</template>

<style scoped>
.sidebar {
  width: 260px;
  background: linear-gradient(180deg, #1e1b4b 0%, #0f172a 100%);
  color: #e2e8f0;
  display: flex;
  flex-direction: column;
  height: 100vh;
  border-right: 1px solid rgba(255, 255, 255, 0.05);
}

.sidebar-header {
  padding: 24px 20px;
  border-bottom: 1px solid rgba(255, 255, 255, 0.08);
}

.logo {
  display: flex;
  align-items: center;
  gap: 12px;
}

.logo-icon {
  font-size: 28px;
  filter: drop-shadow(0 2px 4px rgba(0, 0, 0, 0.3));
}

.logo-text {
  font-size: 18px;
  font-weight: 700;
  background: linear-gradient(135deg, #818cf8, #c084fc);
  -webkit-background-clip: text;
  -webkit-text-fill-color: transparent;
  letter-spacing: -0.5px;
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
  color: #64748b;
  text-transform: uppercase;
  letter-spacing: 1px;
}

.btn-add {
  width: 24px;
  height: 24px;
  border: none;
  background: rgba(99, 102, 241, 0.2);
  color: #818cf8;
  border-radius: 6px;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: var(--transition);
}

.btn-add:hover {
  background: rgba(99, 102, 241, 0.4);
  transform: scale(1.1);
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
  border-radius: 10px;
  cursor: pointer;
  transition: var(--transition);
  margin-bottom: 2px;
  animation: slideIn 0.3s ease forwards;
  opacity: 0;
}

.nav-item:hover {
  background: rgba(255, 255, 255, 0.08);
}

.nav-item.active {
  background: linear-gradient(135deg, rgba(99, 102, 241, 0.3), rgba(139, 92, 246, 0.2));
  box-shadow: 0 2px 8px rgba(99, 102, 241, 0.2);
}

.nav-icon {
  width: 20px;
  height: 20px;
  opacity: 0.7;
}

.nav-item.active .nav-icon {
  opacity: 1;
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
  border: 1px solid rgba(255, 255, 255, 0.1);
  background: rgba(255, 255, 255, 0.05);
  color: white;
  border-radius: 8px;
  font-size: 13px;
  transition: var(--transition);
}

.add-form input:focus {
  outline: none;
  border-color: var(--primary);
  background: rgba(255, 255, 255, 0.1);
}

.btn-confirm {
  width: 36px;
  height: 36px;
  border: none;
  background: var(--primary);
  color: white;
  border-radius: 8px;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: var(--transition);
}

.btn-confirm:hover {
  background: var(--primary-dark);
  transform: scale(1.05);
}

.btn-confirm svg {
  width: 16px;
  height: 16px;
}

.project-item {
  position: relative;
}

.project-dot {
  width: 10px;
  height: 10px;
  border-radius: 50%;
  flex-shrink: 0;
  box-shadow: 0 0 8px rgba(0, 0, 0, 0.3);
}

.project-name {
  flex: 1;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-size: 14px;
}

.btn-delete {
  opacity: 0;
  background: none;
  border: none;
  color: #f87171;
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
  background: rgba(248, 113, 113, 0.1);
}

.sidebar-footer {
  padding: 16px 20px;
  border-top: 1px solid rgba(255, 255, 255, 0.08);
}

.user-info {
  display: flex;
  align-items: center;
  gap: 10px;
  font-size: 12px;
  color: #64748b;
}

.avatar {
  width: 32px;
  height: 32px;
  background: rgba(99, 102, 241, 0.2);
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
