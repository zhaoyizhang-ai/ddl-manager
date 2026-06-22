import { invoke } from '@tauri-apps/api/core'
import { ref } from 'vue'
import type { DdlItem, CreateDdlPayload } from '../types/ddl'

export function useDdl() {
  const ddlList = ref<DdlItem[]>([])
  const loading = ref(false)

  async function fetchDdlList(projectId?: number, status?: number) {
    loading.value = true
    try {
      ddlList.value = await invoke<DdlItem[]>('get_ddl_list', {
        projectId: projectId ?? null,
        status: status ?? null,
      })
    } finally {
      loading.value = false
    }
  }

  async function createDdl(payload: CreateDdlPayload) {
    const item = await invoke<DdlItem>('create_ddl', {
      projectId: payload.project_id,
      title: payload.title,
      description: payload.description ?? null,
      ddlTime: payload.ddl_time,
      priority: payload.priority ?? 0,
    })
    ddlList.value.push(item)
    ddlList.value.sort((a, b) => new Date(a.ddl_time).getTime() - new Date(b.ddl_time).getTime())
    return item
  }

  async function updateDdl(id: number, updates: Partial<CreateDdlPayload & { status: number }>) {
    await invoke('update_ddl', {
      id,
      title: updates.title ?? null,
      description: updates.description ?? null,
      ddlTime: updates.ddl_time ?? null,
      priority: updates.priority ?? null,
      status: updates.status ?? null,
    })
    const index = ddlList.value.findIndex(d => d.id === id)
    if (index !== -1) {
      if (updates.title) ddlList.value[index].title = updates.title
      if (updates.description !== undefined) ddlList.value[index].description = updates.description ?? null
      if (updates.ddl_time) ddlList.value[index].ddl_time = updates.ddl_time
      if (updates.priority !== undefined) ddlList.value[index].priority = updates.priority
      if (updates.status !== undefined) ddlList.value[index].status = updates.status
    }
  }

  async function deleteDdl(id: number) {
    await invoke('delete_ddl', { id })
    ddlList.value = ddlList.value.filter(d => d.id !== id)
  }

  async function toggleStatus(id: number) {
    const item = ddlList.value.find(d => d.id === id)
    if (!item) return
    const newStatus = item.status === 2 ? 0 : 2
    await updateDdl(id, { status: newStatus })
  }

  return {
    ddlList,
    loading,
    fetchDdlList,
    createDdl,
    updateDdl,
    deleteDdl,
    toggleStatus,
  }
}
