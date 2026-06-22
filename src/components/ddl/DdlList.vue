<script setup lang="ts">
import { computed } from 'vue'
import type { Project } from '../../types/project'
import type { DdlItem } from '../../types/ddl'
import { PriorityMap, StatusMap } from '../../types/ddl'

const props = defineProps<{
  items: DdlItem[]
  grouped?: boolean
  projects?: Project[]
}>()

const emit = defineEmits<{
  toggle: [id: number]
  delete: [item: DdlItem]
  edit: [item: DdlItem]
}>()

function formatDateTime(dateStr: string): string {
  const date = new Date(dateStr)
  const now = new Date()
  const diff = date.getTime() - now.getTime()
  const hours = Math.floor(diff / (1000 * 60 * 60))
  const days = Math.floor(hours / 24)

  if (diff < 0) return '已过期'
  if (hours < 1) return '不到1小时'
  if (hours < 24) return `${hours}小时`
  if (days < 7) return `${days}天`
  return date.toLocaleDateString('zh-CN')
}

function getCountdownClass(item: DdlItem): string {
  if (item.status === 2) return 'done'
  const date = new Date(item.ddl_time)
  const now = new Date()
  const diff = date.getTime() - now.getTime()
  if (diff < 0) return 'overdue'
  if (diff < 24 * 60 * 60 * 1000) return 'urgent'
  if (diff < 3 * 24 * 60 * 60 * 1000) return 'warning'
  return 'safe'
}

function getPriorityColor(priority: number): string {
  return PriorityMap[priority]?.color || '#6B7280'
}

const courseGroups = computed(() => {
  const projectMap = new Map((props.projects ?? []).map(project => [project.id, project]))
  const groups = new Map<number, DdlItem[]>()

  for (const item of props.items) {
    const list = groups.get(item.project_id) ?? []
    list.push(item)
    groups.set(item.project_id, list)
  }

  return Array.from(groups.entries())
    .map(([projectId, items]) => ({
      projectId,
      project: projectMap.get(projectId) ?? null,
      items: items.slice().sort((a, b) => new Date(a.ddl_time).getTime() - new Date(b.ddl_time).getTime()),
    }))
    .sort((a, b) => {
      const nameA = a.project?.name ?? '未分类课程'
      const nameB = b.project?.name ?? '未分类课程'
      return nameA.localeCompare(nameB, 'zh-CN')
    })
})
</script>

<template>
  <div class="ddl-list">
    <template v-if="grouped">
      <section v-for="group in courseGroups" :key="group.projectId" class="course-group">
        <div class="course-group-header">
          <span class="course-dot" :style="{ background: group.project?.color ?? '#94a3b8' }"></span>
          <h3>{{ group.project?.name ?? '未分类课程' }}</h3>
          <span>{{ group.items.length }} 个任务</span>
        </div>
        <TransitionGroup name="list">
          <div
            v-for="(item, index) in group.items"
            :key="item.id"
            class="ddl-item"
            :class="{ done: item.status === 2 }"
            :style="{ animationDelay: `${index * 20}ms` }"
          >
            <div class="ddl-checkbox">
              <label class="checkbox-wrapper">
                <input
                  type="checkbox"
                  :checked="item.status === 2"
                  @change="emit('toggle', item.id)"
                />
                <span class="checkbox-custom"></span>
              </label>
            </div>

            <div class="ddl-priority-line" :style="{ background: getPriorityColor(item.priority) }"></div>

            <div class="ddl-content">
              <div class="ddl-title" :class="{ completed: item.status === 2 }">
                {{ item.title }}
              </div>
              <div class="ddl-meta">
                <span class="tag priority-tag" :style="{ color: getPriorityColor(item.priority), background: getPriorityColor(item.priority) + '15' }">
                  {{ PriorityMap[item.priority]?.label }}
                </span>
                <span class="tag status-tag" :style="{ color: StatusMap[item.status]?.color, background: StatusMap[item.status]?.color + '15' }">
                  {{ StatusMap[item.status]?.label }}
                </span>
              </div>
            </div>

            <div class="ddl-time" :class="getCountdownClass(item)">
              <div class="time-main">{{ formatDateTime(item.ddl_time) }}</div>
              <div class="time-detail">{{ new Date(item.ddl_time).toLocaleString('zh-CN', { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' }) }}</div>
            </div>

            <div class="ddl-actions">
              <button class="btn-icon" @click="emit('edit', item)" title="编辑">
                <svg viewBox="0 0 20 20" fill="currentColor">
                  <path d="M13.586 3.586a2 2 0 112.828 2.828l-.793.793-2.828-2.828.793-.793zM11.379 5.793L3 14.172V17h2.828l8.38-8.379-2.83-2.828z"/>
                </svg>
              </button>
              <button class="btn-icon danger" @click="emit('delete', item)" title="删除">
                <svg viewBox="0 0 20 20" fill="currentColor">
                  <path fill-rule="evenodd" d="M9 2a1 1 0 00-.894.553L7.382 4H4a1 1 0 000 2v10a2 2 0 002 2h8a2 2 0 002-2V6a1 1 0 100-2h-3.382l-.724-1.447A1 1 0 0011 2H9zM7 8a1 1 0 012 0v6a1 1 0 11-2 0V8zm5-1a1 1 0 00-1 1v6a1 1 0 102 0V8a1 1 0 00-1-1z" clip-rule="evenodd"/>
                </svg>
              </button>
            </div>
          </div>
        </TransitionGroup>
      </section>
    </template>

    <TransitionGroup v-else name="list">
      <div
        v-for="(item, index) in items"
        :key="item.id"
        class="ddl-item"
        :class="{ done: item.status === 2 }"
        :style="{ animationDelay: `${index * 30}ms` }"
      >
        <div class="ddl-checkbox">
          <label class="checkbox-wrapper">
            <input
              type="checkbox"
              :checked="item.status === 2"
              @change="emit('toggle', item.id)"
            />
            <span class="checkbox-custom"></span>
          </label>
        </div>

        <div class="ddl-priority-line" :style="{ background: getPriorityColor(item.priority) }"></div>

        <div class="ddl-content">
          <div class="ddl-title" :class="{ completed: item.status === 2 }">
            {{ item.title }}
          </div>
          <div class="ddl-meta">
            <span class="tag priority-tag" :style="{ color: getPriorityColor(item.priority), background: getPriorityColor(item.priority) + '15' }">
              {{ PriorityMap[item.priority]?.label }}
            </span>
            <span class="tag status-tag" :style="{ color: StatusMap[item.status]?.color, background: StatusMap[item.status]?.color + '15' }">
              {{ StatusMap[item.status]?.label }}
            </span>
          </div>
        </div>

        <div class="ddl-time" :class="getCountdownClass(item)">
          <div class="time-main">{{ formatDateTime(item.ddl_time) }}</div>
          <div class="time-detail">{{ new Date(item.ddl_time).toLocaleString('zh-CN', { month: 'short', day: 'numeric', hour: '2-digit', minute: '2-digit' }) }}</div>
        </div>

        <div class="ddl-actions">
          <button class="btn-icon" @click="emit('edit', item)" title="编辑">
            <svg viewBox="0 0 20 20" fill="currentColor">
              <path d="M13.586 3.586a2 2 0 112.828 2.828l-.793.793-2.828-2.828.793-.793zM11.379 5.793L3 14.172V17h2.828l8.38-8.379-2.83-2.828z"/>
            </svg>
          </button>
          <button class="btn-icon danger" @click="emit('delete', item)" title="删除">
            <svg viewBox="0 0 20 20" fill="currentColor">
              <path fill-rule="evenodd" d="M9 2a1 1 0 00-.894.553L7.382 4H4a1 1 0 000 2v10a2 2 0 002 2h8a2 2 0 002-2V6a1 1 0 100-2h-3.382l-.724-1.447A1 1 0 0011 2H9zM7 8a1 1 0 012 0v6a1 1 0 11-2 0V8zm5-1a1 1 0 00-1 1v6a1 1 0 102 0V8a1 1 0 00-1-1z" clip-rule="evenodd"/>
            </svg>
          </button>
        </div>
      </div>
    </TransitionGroup>

    <div v-if="items.length === 0" class="empty-state">
      <div class="empty-icon">✨</div>
      <p class="empty-title">暂无 DDL</p>
      <p class="empty-desc">点击右上角「新建 DDL」添加任务</p>
    </div>
  </div>
</template>

<style scoped>
.ddl-list {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.course-group {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.course-group-header {
  display: flex;
  align-items: center;
  gap: 10px;
  padding: 6px 4px 2px;
}

.course-group-header h3 {
  font-size: 14px;
  font-weight: 600;
  color: var(--primary);
}

.course-group-header span:last-child {
  font-size: 12px;
  color: var(--text-light);
}

.course-dot {
  width: 10px;
  height: 10px;
  border-radius: 50%;
  flex-shrink: 0;
}

.ddl-item {
  display: flex;
  align-items: center;
  gap: 14px;
  padding: 14px 18px;
  background: #fffdfa;
  border-radius: 18px;
  border: 1px solid var(--border);
  transition: var(--transition);
  animation: fadeIn 0.3s ease forwards;
  opacity: 0;
  box-shadow: none;
}

.ddl-item:hover {
  border-color: var(--border-strong);
  box-shadow: none;
  transform: translateY(-1px);
}

.ddl-item.done {
  opacity: 0.72;
  background: #f7f1e9;
}

/* Checkbox */
.checkbox-wrapper {
  display: flex;
  align-items: center;
  cursor: pointer;
}

.checkbox-wrapper input {
  display: none;
}

.checkbox-custom {
  width: 20px;
  height: 20px;
  border: 1.5px solid #d6c5b5;
  border-radius: 50%;
  transition: var(--transition);
  position: relative;
  background: rgba(255, 255, 255, 0.76);
}

.checkbox-wrapper input:checked + .checkbox-custom {
  background: var(--success);
  border-color: var(--success);
}

.checkbox-wrapper input:checked + .checkbox-custom::after {
  content: '';
  position: absolute;
  left: 5px;
  top: 2px;
  width: 6px;
  height: 10px;
  border: solid white;
  border-width: 0 2px 2px 0;
  transform: rotate(45deg);
}

/* Priority line */
.ddl-priority-line {
  width: 4px;
  height: 40px;
  border-radius: 999px;
  flex-shrink: 0;
}

/* Content */
.ddl-content {
  flex: 1;
  min-width: 0;
}

.ddl-title {
  font-size: 14px;
  font-weight: 500;
  color: var(--primary);
  margin-bottom: 6px;
}

.ddl-title.completed {
  text-decoration: line-through;
  color: var(--text-lighter);
}

.ddl-meta {
  display: flex;
  gap: 6px;
}

.tag {
  padding: 3px 9px;
  border-radius: 999px;
  font-size: 11px;
  font-weight: 500;
}

/* Time */
.ddl-time {
  text-align: right;
  min-width: 100px;
  flex-shrink: 0;
}

.time-main {
  font-size: 14px;
  font-weight: 600;
  color: var(--primary);
}

.time-detail {
  font-size: 11px;
  color: var(--text-lighter);
  margin-top: 2px;
}

.ddl-time.urgent .time-main { color: var(--danger); }
.ddl-time.warning .time-main { color: var(--warning); }
.ddl-time.safe .time-main { color: var(--success); }
.ddl-time.done .time-main { color: var(--text-lighter); }
.ddl-time.overdue .time-main { color: var(--danger); }

/* Actions */
.ddl-actions {
  display: flex;
  gap: 4px;
  opacity: 0;
  transition: var(--transition);
}

.ddl-item:hover .ddl-actions {
  opacity: 1;
}

.btn-icon {
  width: 32px;
  height: 32px;
  border: 1px solid transparent;
  background: #f6eee5;
  color: var(--text-light);
  border-radius: 10px;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: var(--transition);
}

.btn-icon svg {
  width: 16px;
  height: 16px;
}

.btn-icon:hover {
  background: #f1e7dc;
  color: var(--primary);
  border-color: var(--border);
}

.btn-icon.danger:hover {
  background: #fae8e3;
  color: var(--danger);
}

/* Empty state */
.empty-state {
  text-align: center;
  padding: 60px 20px;
  animation: fadeIn 0.5s ease;
}

.empty-icon {
  font-size: 48px;
  margin-bottom: 16px;
}

.empty-title {
  font-size: 18px;
  font-weight: 600;
  color: var(--primary);
  margin-bottom: 8px;
}

.empty-desc {
  font-size: 14px;
  color: var(--text-light);
}

/* List transition */
.list-enter-active,
.list-leave-active {
  transition: all 0.3s ease;
}

.list-enter-from {
  opacity: 0;
  transform: translateX(-20px);
}

.list-leave-to {
  opacity: 0;
  transform: translateX(20px);
}

.list-move {
  transition: transform 0.3s ease;
}
</style>
