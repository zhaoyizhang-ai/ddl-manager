<script setup lang="ts">
import { ref, onMounted, nextTick } from 'vue'
import { useProject } from '../../composables/useProject'
import type { DdlItem, CreateDdlPayload } from '../../types/ddl'
import { PriorityMap } from '../../types/ddl'

const props = defineProps<{
  item?: DdlItem | null
  defaultProjectId?: number | null
}>()

const emit = defineEmits<{
  submit: [payload: CreateDdlPayload]
  cancel: []
}>()

const { projectList, fetchProjects } = useProject()
const titleInput = ref<HTMLInputElement | null>(null)
const ddlTimeInput = ref<HTMLInputElement | null>(null)

const form = ref<CreateDdlPayload>({
  project_id: props.defaultProjectId ?? 0,
  title: '',
  description: '',
  ddl_time: '',
  priority: 0,
})

const timePresets = [
  { label: '今晚 23:59', value: () => getDateFor(23, 59) },
  { label: '明晚 23:59', value: () => getDateFor(23, 59, 1) },
  { label: '后天 23:59', value: () => getDateFor(23, 59, 2) },
  { label: '下周一', value: () => getNextMonday() },
]

function getDateFor(hour: number, minute: number, addDays = 0): string {
  const d = new Date()
  d.setDate(d.getDate() + addDays)
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')} ${String(hour).padStart(2, '0')}:${String(minute).padStart(2, '0')}`
}

function getNextMonday(): string {
  const d = new Date()
  const day = d.getDay()
  const diff = day === 0 ? 1 : 8 - day
  d.setDate(d.getDate() + diff)
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')} 23:59`
}

onMounted(async () => {
  await fetchProjects()
  if (projectList.value.length > 0 && !form.value.project_id) {
    form.value.project_id = projectList.value[0].id
  }
  if (props.item) {
    // 转换 ISO 时间为可读格式
    const d = new Date(props.item.ddl_time)
    const formatted = `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')} ${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}`

    form.value = {
      project_id: props.item.project_id,
      title: props.item.title,
      description: props.item.description ?? '',
      ddl_time: formatted,
      priority: props.item.priority,
    }
  }

  await nextTick()
  titleInput.value?.focus()
  titleInput.value?.select()
})

function applyPreset(preset: { value: () => string }) {
  form.value.ddl_time = preset.value()
}

function parseFlexibleTime(input: string): Date | null {
  const now = new Date()
  const year = now.getFullYear()
  const month = now.getMonth()
  const date = now.getDate()

  const s = input.trim()

  // 1. 只有时间: "23:59" "17:30"
  let m = s.match(/^(\d{1,2}):(\d{2})$/)
  if (m) {
    return new Date(year, month, date, parseInt(m[1]), parseInt(m[2]))
  }

  // 2. 日 + 时间: "24 17:50" "5 23:59"
  m = s.match(/^(\d{1,2})\s+(\d{1,2}):(\d{2})$/)
  if (m) {
    const day = parseInt(m[1])
    // 如果日小于当前日，推断为下个月
    const targetMonth = day < date ? month + 1 : month
    return new Date(year, targetMonth, day, parseInt(m[2]), parseInt(m[3]))
  }

  // 3. 月-日 + 时间: "12-23 17:50" "6-5 23:59"
  m = s.match(/^(\d{1,2})-(\d{1,2})\s+(\d{1,2}):(\d{2})$/)
  if (m) {
    return new Date(year, parseInt(m[1]) - 1, parseInt(m[2]), parseInt(m[3]), parseInt(m[4]))
  }

  // 4. 年-月-日 + 时间: "2026-12-23 17:50"
  m = s.match(/^(\d{4})-(\d{1,2})-(\d{1,2})\s+(\d{1,2}):(\d{2})$/)
  if (m) {
    return new Date(parseInt(m[1]), parseInt(m[2]) - 1, parseInt(m[3]), parseInt(m[4]), parseInt(m[5]))
  }

  // 5. 只有月-日（无时间，默认23:59）: "12-23" "6-5"
  m = s.match(/^(\d{1,2})-(\d{1,2})$/)
  if (m) {
    return new Date(year, parseInt(m[1]) - 1, parseInt(m[2]), 23, 59)
  }

  // 6. 只有日（无时间，默认23:59）: "24" "5"
  m = s.match(/^(\d{1,2})$/)
  if (m) {
    const day = parseInt(m[1])
    const targetMonth = day < date ? month + 1 : month
    return new Date(year, targetMonth, day, 23, 59)
  }

  // 7. 尝试标准格式
  const d = new Date(s.replace(' ', 'T'))
  return isNaN(d.getTime()) ? null : d
}

function focusTimeInput() {
  nextTick(() => {
    ddlTimeInput.value?.focus()
    ddlTimeInput.value?.select()
  })
}

function handleTitleKeydown(event: KeyboardEvent) {
  if (event.isComposing) return
  if (event.key === 'Enter') {
    event.preventDefault()
    focusTimeInput()
  }
}

function handleTimeKeydown(event: KeyboardEvent) {
  if (event.isComposing) return
  if (event.key === 'Enter' && !event.shiftKey) {
    event.preventDefault()
    handleSubmit()
  }
}

function handleSubmit() {
  if (!form.value.title || !form.value.ddl_time || !form.value.project_id) return

  const d = parseFlexibleTime(form.value.ddl_time)
  if (!d) {
    alert('时间格式不正确\n\n支持格式：\n• 23:59（今天）\n• 24 17:50（本月24日）\n• 12-23 17:50（今年12月）\n• 2026-12-23 17:50（完整日期）')
    return
  }

  emit('submit', { ...form.value, description: undefined, ddl_time: d.toISOString() })
}

defineExpose({
  focusTitle: async () => {
    await nextTick()
    titleInput.value?.focus()
    titleInput.value?.select()
  },
})

function getPriorityStyle(priority: number) {
  const color = PriorityMap[priority]?.color || '#6B7280'
  return {
    background: color + '15',
    color: color,
    borderColor: color + '30',
  }
}
</script>

<template>
  <form class="ddl-form" @submit.prevent="handleSubmit">
    <div class="form-header">
      <h3>{{ item ? '✏️ 编辑 DDL' : '✨ 新建 DDL' }}</h3>
      <button type="button" class="btn-close" @click="emit('cancel')">
        <svg viewBox="0 0 20 20" fill="currentColor">
          <path fill-rule="evenodd" d="M4.293 4.293a1 1 0 011.414 0L10 8.586l4.293-4.293a1 1 0 111.414 1.414L11.414 10l4.293 4.293a1 1 0 01-1.414 1.414L10 11.414l-4.293 4.293a1 1 0 01-1.414-1.414L8.586 10 4.293 5.707a1 1 0 010-1.414z" clip-rule="evenodd"/>
        </svg>
      </button>
    </div>

    <div class="form-body">
      <div class="form-group">
        <label>所属项目</label>
        <select v-model="form.project_id" required>
          <option v-for="p in projectList" :key="p.id" :value="p.id">
            {{ p.name }}
          </option>
        </select>
      </div>

      <div class="form-group">
        <label>任务标题</label>
        <input
          ref="titleInput"
          v-model="form.title"
          placeholder="输入任务标题..."
          required
          autofocus
          @keydown="handleTitleKeydown"
        />
      </div>

      <div class="form-group">
        <label>截止时间</label>
        <input
          ref="ddlTimeInput"
          v-model="form.ddl_time"
          type="text"
          placeholder="YYYY-MM-DD HH:MM 或 23:59"
          required
          @keydown="handleTimeKeydown"
        />
        <div class="time-presets">
          <button
            v-for="preset in timePresets"
            :key="preset.label"
            type="button"
            class="preset-btn"
            @click="applyPreset(preset)"
          >
            {{ preset.label }}
          </button>
        </div>
        <div class="time-hint">支持：23:59（今天）| 24 17:50（本月）| 12-23 17:50（今年）| 2026-12-23 17:50</div>
      </div>

      <div class="form-group">
        <label>优先级</label>
        <div class="priority-selector">
          <button
            v-for="(info, key) in PriorityMap"
            :key="key"
            type="button"
            class="priority-option"
            :class="{ active: form.priority === Number(key) }"
            :style="form.priority === Number(key) ? getPriorityStyle(Number(key)) : {}"
            @click="form.priority = Number(key)"
          >
            {{ info.label }}
          </button>
        </div>
      </div>
    </div>

    <div class="form-actions">
      <button type="button" class="btn-secondary" @click="emit('cancel')">取消</button>
      <button type="submit" class="btn-primary">
        {{ item ? '保存修改' : '创建任务' }}
      </button>
    </div>
  </form>
</template>

<style scoped>
.ddl-form {
  background: #fffdfa;
  border-radius: 16px;
  box-shadow: var(--shadow-lg);
  max-width: 520px;
  width: 100%;
  animation: scaleIn 0.2s ease;
  overflow: hidden;
}

.form-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding: 20px 24px;
  border-bottom: 1px solid #E7E5E4;
}

.form-header h3 {
  font-size: 18px;
  font-weight: 600;
  color: var(--primary);
}

.btn-close {
  width: 32px;
  height: 32px;
  border: none;
  background: transparent;
  color: var(--text-light);
  border-radius: 8px;
  cursor: pointer;
  display: flex;
  align-items: center;
  justify-content: center;
  transition: var(--transition);
}

.btn-close svg {
  width: 18px;
  height: 18px;
}

.btn-close:hover {
  background: #F5F5F4;
  color: #1C1917;
}

.form-body {
  padding: 24px;
}

.form-group {
  margin-bottom: 20px;
}

.form-group label {
  display: block;
  font-size: 13px;
  font-weight: 500;
  color: #78716C;
  margin-bottom: 8px;
}

.form-group input,
.form-group select {
  width: 100%;
  padding: 10px 14px;
  border: 1px solid var(--border);
  border-radius: 12px;
  font-size: 14px;
  color: var(--primary);
  background: #fbf7f1;
  transition: var(--transition);
  font-family: inherit;
}

.form-group input:focus,
.form-group select:focus {
  outline: none;
  border-color: rgba(188, 106, 70, 0.24);
  box-shadow: none;
  background: #f1e7dc;
}

.time-presets {
  display: flex;
  gap: 8px;
  margin-top: 8px;
  flex-wrap: wrap;
}

.preset-btn {
  padding: 6px 12px;
  border: 1px solid var(--border);
  border-radius: 999px;
  background: #fbf7f1;
  color: var(--text-light);
  font-size: 12px;
  cursor: pointer;
  transition: var(--transition);
}

.preset-btn:hover {
  border-color: rgba(188, 106, 70, 0.24);
  color: var(--accent);
  background: #f1e7dc;
}

.time-hint {
  margin-top: 6px;
  font-size: 11px;
  color: var(--text-lighter);
}

.form-row {
  display: flex;
  gap: 16px;
}

.form-row .form-group {
  flex: 1;
}

/* Priority selector */
.priority-selector {
  display: flex;
  gap: 8px;
}

.priority-option {
  flex: 1;
  padding: 8px 12px;
  border: 1px solid var(--border);
  border-radius: 12px;
  background: #fbf7f1;
  color: var(--text-light);
  font-size: 13px;
  font-weight: 500;
  cursor: pointer;
  transition: var(--transition);
}

.priority-option:hover {
  border-color: var(--border-strong);
}

.priority-option.active {
  border-width: 2px;
}

/* Actions */
.form-actions {
  display: flex;
  justify-content: flex-end;
  gap: 12px;
  padding: 16px 24px;
  background: #fbf7f1;
  border-top: 1px solid var(--border);
}

.btn-primary,
.btn-secondary {
  padding: 10px 24px;
  border: none;
  border-radius: 8px;
  font-size: 14px;
  font-weight: 500;
  cursor: pointer;
  transition: var(--transition);
}

.btn-primary {
  background: var(--primary);
  color: #faf5ee;
}

.btn-primary:hover {
  background: var(--primary-light);
}

.btn-secondary {
  background: #fbf7f1;
  color: var(--primary);
  border: 1px solid var(--border);
}

.btn-secondary:hover {
  background: #f1e7dc;
}
</style>
