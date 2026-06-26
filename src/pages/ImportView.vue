<script setup lang="ts">
import { ref } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { useProject } from '../composables/useProject'

const emit = defineEmits<{
  imported: []
}>()

const { fetchProjects } = useProject()

const form = ref({
  username: '',
  password: '',
  otp: '',
  currentSemesterOnly: true,
  futureOnly: true,
})

const loading = ref(false)
const result = ref<{
  success: boolean
  message: string
  items: Array<{
    course_name: string
    title: string
    deadline: string | null
    kind: string
  }>
} | null>(null)

async function handleImport() {
  if (!form.value.username || !form.value.password) {
    return
  }

  loading.value = true
  result.value = null

  try {
    const res = await invoke<{
      success: boolean
      message: string
      items: Array<{
        course_name: string
        title: string
        deadline: string | null
        kind: string
      }>
    }>('import_from_pku', {
      username: form.value.username,
      password: form.value.password,
      otp: form.value.otp,
      currentSemesterOnly: form.value.currentSemesterOnly,
      futureOnly: form.value.futureOnly,
    })

    result.value = res
    if (res.success) {
      await fetchProjects()
    }
  } catch (e: any) {
    result.value = {
      success: false,
      message: e.toString(),
      items: [],
    }
  } finally {
    loading.value = false
  }
}

function handleDone() {
  emit('imported')
}
</script>

<template>
  <div class="import-view">
    <header class="import-header">
      <h1>教学网导入</h1>
      <p class="subtitle">导入作业和测试，自动整理到课程下</p>
    </header>

    <div class="import-content">
      <div class="import-card">
        <div class="card-header">
          <div class="card-icon">↗</div>
          <div>
            <h3>导入账号</h3>
            <p>输入学号和密码开始抓取课程数据</p>
          </div>
        </div>

        <form @submit.prevent="handleImport" class="import-form">
          <div class="form-group">
            <label>学号</label>
            <input
              v-model="form.username"
              type="text"
              placeholder="输入学号"
              required
            />
          </div>

          <div class="form-group">
            <label>密码</label>
            <input
              v-model="form.password"
              type="password"
              placeholder="输入密码"
              required
            />
          </div>

          <div class="form-group">
            <label>OTP（可选）</label>
            <input
              v-model="form.otp"
              type="text"
              placeholder="如果启用了双因素认证"
              maxlength="6"
            />
          </div>

          <div class="options-group">
            <label class="checkbox-label">
              <input type="checkbox" v-model="form.currentSemesterOnly" />
              <span class="checkbox-text">仅导入本学期课程</span>
            </label>
            <label class="checkbox-label">
              <input type="checkbox" v-model="form.futureOnly" />
              <span class="checkbox-text">仅导入未过期内容（截止时间在当前之后）</span>
            </label>
          </div>

          <button type="submit" class="btn-import" :disabled="loading">
            <span v-if="loading" class="spinner"></span>
            <span v-else>开始导入</span>
          </button>
        </form>
      </div>

      <div v-if="result" class="result-card" :class="{ success: result.success, error: !result.success }">
        <div class="result-header">
          <span v-if="result.success" class="result-icon">✅</span>
          <span v-else class="result-icon">❌</span>
          <h3>{{ result.success ? '导入成功' : '导入失败' }}</h3>
        </div>
        <p class="result-message">{{ result.message }}</p>

        <div v-if="result.items.length > 0" class="result-list">
          <h4>导入的任务：</h4>
          <div class="result-items">
            <div v-for="(item, index) in result.items" :key="index" class="result-item">
              <span class="item-course">{{ item.course_name }}</span>
              <span class="item-title">{{ item.title }}</span>
              <span class="item-deadline">{{ item.deadline || '无截止时间' }}</span>
              <span class="item-kind" :class="item.kind">{{ item.kind === 'quiz' ? '测试' : '作业' }}</span>
            </div>
          </div>
        </div>

        <button v-if="result.success" class="btn-done" @click="handleDone">
          完成，查看 DDL 列表
        </button>
      </div>

      <div class="info-card">
        <h3>说明</h3>
        <ul>
          <li>导入后会自动按课程归类</li>
          <li>只保留有作业或测试的课程</li>
          <li>可按需限制本学期或未过期内容</li>
          <li>如果启用了 OTP，请填写令牌码</li>
        </ul>
      </div>
    </div>
  </div>
</template>

<style scoped>
.import-view {
  flex: 1;
  display: flex;
  flex-direction: column;
  background: transparent;
  overflow-y: auto;
  animation: fadeIn 0.25s ease;
}

.import-header {
  padding: 24px 32px 14px;
  border-bottom: 1px solid rgba(39, 45, 42, 0.07);
  background: rgba(243, 242, 238, 0.78);
}

.import-header h1 {
  font-size: 26px;
  font-weight: 700;
  color: var(--primary);
  margin-bottom: 4px;
}

.subtitle {
  font-size: 12px;
  color: var(--text-light);
}

.import-content {
  padding: 16px 32px 28px;
  max-width: 640px;
  display: flex;
  flex-direction: column;
  gap: 20px;
}

.import-card {
  background: var(--bg-card);
  border-radius: var(--radius);
  border: 1px solid var(--border);
  overflow: hidden;
}

.card-header {
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 20px 24px;
  background: #f8f8f4;
  border-bottom: 1px solid var(--border);
}

.card-icon {
  font-size: 22px;
}

.card-header h3 {
  font-size: 15px;
  font-weight: 600;
  color: var(--primary);
  margin-bottom: 2px;
}

.card-header p {
  font-size: 13px;
  color: var(--text-light);
}

.import-form {
  padding: 24px;
}

.form-group {
  margin-bottom: 18px;
}

.form-group label {
  display: block;
  font-size: 13px;
  font-weight: 500;
  color: var(--text-light);
  margin-bottom: 8px;
}

.form-group input,
.form-group select {
  width: 100%;
  padding: 10px 14px;
  border: 1px solid var(--border);
  border-radius: var(--radius-sm);
  font-size: 14px;
  color: var(--primary);
  background: #f8f8f4;
  transition: var(--transition);
  box-sizing: border-box;
}

.form-group input:focus,
.form-group select:focus {
  outline: none;
  border-color: rgba(63, 127, 114, 0.3);
  box-shadow: none;
  background: #fffefa;
}

.options-group {
  margin-bottom: 20px;
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.checkbox-label {
  display: flex;
  align-items: center;
  gap: 8px;
  cursor: pointer;
  font-size: 13px;
  color: var(--primary);
}

.checkbox-label input[type="checkbox"] {
  width: 16px;
  height: 16px;
  accent-color: var(--primary);
  cursor: pointer;
}

.checkbox-text {
  user-select: none;
}

.btn-import {
  width: 100%;
  padding: 12px 24px;
  background: var(--primary);
  color: #fffefa;
  border: none;
  border-radius: var(--radius-sm);
  font-size: 15px;
  font-weight: 600;
  cursor: pointer;
  transition: var(--transition);
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
}

.btn-import:hover:not(:disabled) {
  background: var(--primary-light);
}

.btn-import:disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.spinner {
  width: 18px;
  height: 18px;
  border: 2px solid rgba(255, 255, 255, 0.3);
  border-top-color: white;
  border-radius: 50%;
  animation: spin 0.8s linear infinite;
}

@keyframes spin {
  to { transform: rotate(360deg); }
}

/* Result */
.result-card {
  background: var(--bg-card);
  border-radius: var(--radius);
  border: 1px solid var(--border);
  padding: 24px;
  animation: fadeIn 0.3s ease;
}

.result-card.success {
  border-color: #cfe1d2;
  background: #f3f7f3;
}

.result-card.error {
  border-color: #ebd0ca;
  background: #fbefed;
}

.result-header {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-bottom: 12px;
}

.result-icon {
  font-size: 24px;
}

.result-header h3 {
  font-size: 18px;
  font-weight: 600;
  color: var(--primary);
}

.result-message {
  font-size: 14px;
  color: var(--text-light);
  margin-bottom: 16px;
}

.result-list h4 {
  font-size: 14px;
  font-weight: 600;
  color: var(--primary);
  margin-bottom: 12px;
}

.result-items {
  max-height: 300px;
  overflow-y: auto;
  border: 1px solid var(--border);
  border-radius: var(--radius-sm);
}

.result-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 14px;
  border-bottom: 1px solid rgba(39, 45, 42, 0.08);
  font-size: 13px;
}

.result-item:last-child {
  border-bottom: none;
}

.item-course {
  color: var(--primary);
  font-weight: 500;
  min-width: 100px;
}

.item-title {
  flex: 1;
  color: var(--primary);
}

.item-deadline {
  color: var(--text-light);
  font-size: 12px;
}

.item-kind {
  padding: 2px 8px;
  border-radius: var(--radius-xs);
  font-size: 11px;
  font-weight: 500;
}

.item-kind.assignment {
  background: #FFFBEB;
  color: #D97706;
}

.item-kind.quiz {
  background: #FEF2F2;
  color: #DC2626;
}

.btn-done {
  margin-top: 16px;
  padding: 10px 24px;
  background: var(--primary);
  color: #fffefa;
  border: none;
  border-radius: var(--radius-sm);
  font-size: 14px;
  font-weight: 500;
  cursor: pointer;
  transition: var(--transition);
}

.btn-done:hover {
  background: var(--primary-light);
}

/* Info card */
.info-card {
  background: var(--bg-card);
  border-radius: var(--radius);
  border: 1px solid var(--border);
  padding: 24px;
}

.info-card h3 {
  font-size: 15px;
  font-weight: 600;
  color: var(--primary);
  margin-bottom: 12px;
}

.info-card ul {
  list-style: none;
  padding: 0;
}

.info-card li {
  position: relative;
  padding-left: 20px;
  margin-bottom: 8px;
  font-size: 13px;
  color: var(--text-light);
  line-height: 1.5;
}

.info-card li::before {
  content: '•';
  position: absolute;
  left: 0;
  color: var(--accent);
}
</style>
