<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { useDdl } from '../composables/useDdl'
import { useProject } from '../composables/useProject'

const props = defineProps<{
  projectId: number | null
}>()

const { fetchDdlList } = useDdl()
const { fetchProjects } = useProject()

const notionToken = ref('')
const databaseId = ref('')
const parentPageId = ref('')
const loading = ref(false)
const result = ref<{ success: boolean; message: string } | null>(null)

onMounted(async () => {
  await fetchProjects()
  await fetchDdlList(props.projectId ?? undefined)
})

async function createDatabase() {
  if (!notionToken.value || !parentPageId.value) return
  
  loading.value = true
  result.value = null
  
  // TODO: 调用后端创建数据库
  result.value = {
    success: true,
    message: '数据库创建功能开发中...'
  }
  loading.value = false
}

async function syncToNotion() {
  if (!notionToken.value || !databaseId.value) return
  
  loading.value = true
  result.value = null
  
  // TODO: 调用后端同步
  result.value = {
    success: true,
    message: '同步功能开发中...'
  }
  loading.value = false
}
</script>

<template>
  <div class="notion-view">
    <header class="notion-header">
      <h1>📤 导出到 Notion</h1>
      <p class="subtitle">将 DDL 同步到 Notion 数据库</p>
    </header>

    <div class="notion-content">
      <div class="notion-card">
        <div class="card-header">
          <div class="card-icon">🔗</div>
          <div>
            <h3>连接 Notion</h3>
            <p>配置 Notion Integration Token</p>
          </div>
        </div>

        <div class="card-body">
          <div class="form-group">
            <label>Integration Token</label>
            <input
              v-model="notionToken"
              type="password"
              placeholder="secret_xxxxxxxxxxxxxxxxxxxxx"
            />
            <div class="form-hint">
              <a href="https://www.notion.so/my-integrations" target="_blank">创建 Notion Integration →</a>
            </div>
          </div>
        </div>
      </div>

      <div class="notion-card">
        <div class="card-header">
          <div class="card-icon">📊</div>
          <div>
            <h3>方式一：一键创建数据库</h3>
            <p>自动创建包含所需字段的 Notion 数据库</p>
          </div>
        </div>

        <div class="card-body">
          <div class="form-group">
            <label>父页面 ID</label>
            <input
              v-model="parentPageId"
              placeholder="从 Notion 页面 URL 复制 32 位 ID"
            />
            <div class="form-hint">在 Notion 中新建一个空白页面，复制 URL 中 notion.so/ 后面的 ID</div>
          </div>

          <button class="btn-primary" @click="createDatabase" :disabled="loading || !notionToken || !parentPageId">
            🚀 一键创建数据库
          </button>
        </div>
      </div>

      <div class="notion-card">
        <div class="card-header">
          <div class="card-icon">📝</div>
          <div>
            <h3>方式二：手动填写数据库 ID</h3>
            <p>使用已有的 Notion 数据库</p>
          </div>
        </div>

        <div class="card-body">
          <div class="form-group">
            <label>数据库 ID</label>
            <input
              v-model="databaseId"
              placeholder="32 位 hex ID"
            />
          </div>

          <button class="btn-primary" @click="syncToNotion" :disabled="loading || !notionToken || !databaseId">
            📤 同步到 Notion
          </button>
        </div>
      </div>

      <div v-if="result" class="result-card" :class="{ success: result.success, error: !result.success }">
        <span v-if="result.success">✅</span>
        <span v-else>❌</span>
        <span>{{ result.message }}</span>
      </div>

      <div class="info-card">
        <h3>💡 说明</h3>
        <ul>
          <li>需要先在 Notion 中创建 Integration 并获取 Token</li>
          <li>将 Integration 添加到目标页面的「连接」中</li>
          <li>同步的字段包括：名称、项目、截止时间、状态</li>
        </ul>
      </div>
    </div>
  </div>
</template>

<style scoped>
.notion-view {
  flex: 1;
  display: flex;
  flex-direction: column;
  background: var(--bg);
  overflow-y: auto;
  animation: fadeIn 0.3s ease;
}

.notion-header {
  padding: 28px;
  background: var(--bg-card);
  border-bottom: 1px solid var(--border);
}

.notion-header h1 {
  font-size: 24px;
  font-weight: 700;
  color: var(--text);
  margin-bottom: 4px;
}

.subtitle {
  font-size: 14px;
  color: var(--text-light);
}

.notion-content {
  padding: 28px;
  max-width: 640px;
  display: flex;
  flex-direction: column;
  gap: 20px;
}

.notion-card {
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

.card-body {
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

.form-group input {
  width: 100%;
  padding: 10px 14px;
  border: 1px solid var(--border);
  border-radius: 10px;
  font-size: 14px;
  color: var(--text);
  background: var(--bg);
  transition: var(--transition);
}

.form-group input:focus {
  outline: none;
  border-color: var(--primary);
  box-shadow: 0 0 0 3px rgba(99, 102, 241, 0.1);
}

.form-hint {
  margin-top: 6px;
  font-size: 12px;
  color: var(--text-lighter);
}

.form-hint a {
  color: var(--primary);
  text-decoration: none;
}

.form-hint a:hover {
  text-decoration: underline;
}

.btn-primary {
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
}

.btn-primary:hover:not(:disabled) {
  transform: translateY(-1px);
  box-shadow: 0 6px 16px rgba(99, 102, 241, 0.4);
}

.btn-primary:disabled {
  opacity: 0.7;
  cursor: not-allowed;
}

.result-card {
  padding: 16px 20px;
  border-radius: var(--radius);
  display: flex;
  align-items: center;
  gap: 12px;
  font-size: 14px;
}

.result-card.success {
  background: rgba(16, 185, 129, 0.1);
  color: var(--success);
  border: 1px solid var(--success);
}

.result-card.error {
  background: rgba(239, 68, 68, 0.1);
  color: var(--danger);
  border: 1px solid var(--danger);
}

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
