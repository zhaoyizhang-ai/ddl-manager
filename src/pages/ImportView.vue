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
  background: #F7F5F0;
  overflow-y: auto;
  animation: fadeIn 0.25s ease;
}

.import-header {
  padding: 28px;
  background: #FFFFFF;
  border-bottom: 1px solid rgba(17, 17, 17, 0.08);
}

.import-header h1 {
  font-size: 20px;
  font-weight: 600;
  color: #111111;
  margin-bottom: 4px;
}

.subtitle {
  font-size: 14px;
  color: #5F6368;
}

.import-content {
  padding: 28px;
  max-width: 640px;
  display: flex;
  flex-direction: column;
  gap: 20px;
}

.import-card {
  background: #FFFFFF;
  border-radius: 14px;
  border: 1px solid rgba(17, 17, 17, 0.08);
  overflow: hidden;
}

.card-header {
  display: flex;
  align-items: center;
  gap: 16px;
  padding: 20px 24px;
  background: #FBFAF7;
  border-bottom: 1px solid rgba(17, 17, 17, 0.06);
}

.card-icon {
  font-size: 22px;
}

.card-header h3 {
  font-size: 15px;
  font-weight: 600;
  color: #111111;
  margin-bottom: 2px;
}

.card-header p {
  font-size: 13px;
  color: #5F6368;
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
  color: #5F6368;
  margin-bottom: 8px;
}

.form-group input,
.form-group select {
  width: 100%;
  padding: 10px 14px;
  border: 1px solid rgba(17, 17, 17, 0.10);
  border-radius: 10px;
  font-size: 14px;
  color: #111111;
  background: #FBFAF7;
  transition: var(--transition);
  box-sizing: border-box;
}

.form-group input:focus,
.form-group select:focus {
  outline: none;
  border-color: rgba(17, 17, 17, 0.24);
  box-shadow: 0 0 0 3px rgba(17, 17, 17, 0.04);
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
  color: #111111;
}

.checkbox-label input[type="checkbox"] {
  width: 16px;
  height: 16px;
  accent-color: #111111;
  cursor: pointer;
}

.checkbox-text {
  user-select: none;
}

.btn-import {
  width: 100%;
  padding: 12px 24px;
  background: #111111;
  color: #FFFFFF;
  border: none;
  border-radius: 10px;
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
  background: #232323;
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
  background: #FFFFFF;
  border-radius: 14px;
  border: 1px solid rgba(17, 17, 17, 0.08);
  padding: 24px;
  animation: fadeIn 0.3s ease;
}

.result-card.success {
  border-color: #BBF7D0;
  background: #F0FDF4;
}

.result-card.error {
  border-color: #FECACA;
  background: #FEF2F2;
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
  color: #111111;
}

.result-message {
  font-size: 14px;
  color: #5F6368;
  margin-bottom: 16px;
}

.result-list h4 {
  font-size: 14px;
  font-weight: 600;
  color: #111111;
  margin-bottom: 12px;
}

.result-items {
  max-height: 300px;
  overflow-y: auto;
  border: 1px solid rgba(17, 17, 17, 0.08);
  border-radius: 10px;
}

.result-item {
  display: flex;
  align-items: center;
  gap: 12px;
  padding: 10px 14px;
  border-bottom: 1px solid rgba(17, 17, 17, 0.06);
  font-size: 13px;
}

.result-item:last-child {
  border-bottom: none;
}

.item-course {
  color: #111111;
  font-weight: 500;
  min-width: 100px;
}

.item-title {
  flex: 1;
  color: #111111;
}

.item-deadline {
  color: #5F6368;
  font-size: 12px;
}

.item-kind {
  padding: 2px 8px;
  border-radius: 999px;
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
  background: #111111;
  color: white;
  border: none;
  border-radius: 10px;
  font-size: 14px;
  font-weight: 500;
  cursor: pointer;
  transition: var(--transition);
}

.btn-done:hover {
  background: #232323;
}

/* Info card */
.info-card {
  background: #FFFFFF;
  border-radius: 14px;
  border: 1px solid rgba(17, 17, 17, 0.08);
  padding: 24px;
}

.info-card h3 {
  font-size: 15px;
  font-weight: 600;
  color: #111111;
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
  color: #5F6368;
  line-height: 1.5;
}

.info-card li::before {
  content: '•';
  position: absolute;
  left: 0;
  color: #111111;
}
</style>
