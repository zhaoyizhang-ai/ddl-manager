<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { invoke } from '@tauri-apps/api/core'
import { useProject } from '../composables/useProject'

const emit = defineEmits<{
  imported: []
}>()

const { projectList, fetchProjects } = useProject()

const form = ref({
  username: '',
  password: '',
  otp: '',
  projectId: 0,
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

onMounted(async () => {
  await fetchProjects()
  if (projectList.value.length > 0) {
    form.value.projectId = projectList.value[0].id
  }
})

async function handleImport() {
  if (!form.value.username || !form.value.password || !form.value.projectId) {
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
      projectId: form.value.projectId,
    })

    result.value = res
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
      <h1>📥 教学网导入</h1>
      <p class="subtitle">一键从北大教学网导入作业和测试的截止时间</p>
    </header>

    <div class="import-content">
      <div class="import-card">
        <div class="card-header">
          <div class="card-icon">🔐</div>
          <div>
            <h3>登录北大教学网</h3>
            <p>使用你的学号和密码登录</p>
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

          <div class="form-group">
            <label>导入到项目</label>
            <select v-model="form.projectId" required>
              <option v-for="p in projectList" :key="p.id" :value="p.id">
                {{ p.name }}
              </option>
            </select>
          </div>

          <button type="submit" class="btn-import" :disabled="loading">
            <span v-if="loading" class="spinner"></span>
            <span v-else>🚀 开始导入</span>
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
        <h3>💡 使用说明</h3>
        <ul>
          <li>此功能会自动登录北大教学网，抓取所有课程的作业和测试截止时间</li>
          <li>导入的任务会自动添加到你选择的项目中</li>
          <li>如果启用了 OTP 双因素认证，请填写令牌码</li>
          <li>导入过程可能需要 1-2 分钟，请耐心等待</li>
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
  background: var(--bg);
  overflow-y: auto;
  animation: fadeIn 0.3s ease;
}

.import-header {
  padding: 28px;
  background: var(--bg-card);
  border-bottom: 1px solid var(--border);
}

.import-header h1 {
  font-size: 24px;
  font-weight: 700;
  color: var(--text);
  margin-bottom: 4px;
}

.subtitle {
  font-size: 14px;
  color: var(--text-light);
}

.import-content {
  padding: 28px;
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
  background: linear-gradient(135deg, rgba(99, 102, 241, 0.05), rgba(139, 92, 246, 0.05));
  border-bottom: 1px solid var(--border);
}

.card-icon {
  font-size: 32px;
}

.card-header h3 {
  font-size: 16px;
  font-weight: 600;
  color: var(--text);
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
  border-radius: 10px;
  font-size: 14px;
  color: var(--text);
  background: var(--bg);
  transition: var(--transition);
}

.form-group input:focus,
.form-group select:focus {
  outline: none;
  border-color: var(--primary);
  box-shadow: 0 0 0 3px rgba(99, 102, 241, 0.1);
}

.btn-import {
  width: 100%;
  padding: 12px 24px;
  background: linear-gradient(135deg, var(--primary), var(--primary-dark));
  color: white;
  border: none;
  border-radius: 10px;
  font-size: 15px;
  font-weight: 600;
  cursor: pointer;
  transition: var(--transition);
  box-shadow: 0 4px 12px rgba(99, 102, 241, 0.3);
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 8px;
}

.btn-import:hover:not(:disabled) {
  transform: translateY(-1px);
  box-shadow: 0 6px 16px rgba(99, 102, 241, 0.4);
}

.btn-import:disabled {
  opacity: 0.7;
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
  border-color: var(--success);
  background: rgba(16, 185, 129, 0.05);
}

.result-card.error {
  border-color: var(--danger);
  background: rgba(239, 68, 68, 0.05);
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
  color: var(--text);
}

.result-message {
  font-size: 14px;
  color: var(--text-light);
  margin-bottom: 16px;
}

.result-list h4 {
  font-size: 14px;
  font-weight: 600;
  color: var(--text);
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
  border-bottom: 1px solid var(--border);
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
  color: var(--text);
}

.item-deadline {
  color: var(--text-light);
  font-size: 12px;
}

.item-kind {
  padding: 2px 8px;
  border-radius: 4px;
  font-size: 11px;
  font-weight: 500;
}

.item-kind.assignment {
  background: rgba(99, 102, 241, 0.1);
  color: var(--primary);
}

.item-kind.quiz {
  background: rgba(245, 158, 11, 0.1);
  color: var(--warning);
}

.btn-done {
  margin-top: 16px;
  padding: 10px 24px;
  background: var(--success);
  color: white;
  border: none;
  border-radius: 10px;
  font-size: 14px;
  font-weight: 500;
  cursor: pointer;
  transition: var(--transition);
}

.btn-done:hover {
  background: #059669;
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
  color: var(--text);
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
  color: var(--primary);
}
</style>
