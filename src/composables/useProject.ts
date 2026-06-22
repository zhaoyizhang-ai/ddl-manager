import { invoke } from '@tauri-apps/api/core'
import { ref } from 'vue'
import type { Project } from '../types/project'

const projectList = ref<Project[]>([])
const loading = ref(false)

export function useProject() {
  async function fetchProjects() {
    loading.value = true
    try {
      projectList.value = await invoke<Project[]>('get_projects')
    } finally {
      loading.value = false
    }
  }

  async function createProject(name: string, color?: string) {
    const item = await invoke<Project>('create_project', {
      name,
      color: color ?? null,
    })
    projectList.value.push(item)
    projectList.value.sort((a, b) => a.name.localeCompare(b.name, 'zh-CN'))
    return item
  }

  async function updateProject(id: number, name?: string, color?: string) {
    await invoke('update_project', {
      id,
      name: name ?? null,
      color: color ?? null,
    })
    const index = projectList.value.findIndex(p => p.id === id)
    if (index !== -1) {
      if (name) projectList.value[index].name = name
      if (color) projectList.value[index].color = color
    }
  }

  async function deleteProject(id: number) {
    await invoke('delete_project', { id })
    projectList.value = projectList.value.filter(p => p.id !== id)
  }

  return {
    projectList,
    loading,
    fetchProjects,
    createProject,
    updateProject,
    deleteProject,
  }
}
