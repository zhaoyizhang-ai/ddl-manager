export interface DdlItem {
  id: number
  project_id: number
  title: string
  description: string | null
  ddl_time: string
  priority: number
  status: number
  remind_at: string | null
  remind_sent: boolean
  created_at: string
  updated_at: string
}

export interface CreateDdlPayload {
  project_id: number
  title: string
  description?: string
  ddl_time: string
  priority?: number
}

export const PriorityMap: Record<number, { label: string; color: string }> = {
  0: { label: '低', color: '#6B7280' },
  1: { label: '中', color: '#3B82F6' },
  2: { label: '高', color: '#F59E0B' },
  3: { label: '紧急', color: '#EF4444' },
}

export const StatusMap: Record<number, { label: string; color: string }> = {
  0: { label: '待处理', color: '#6B7280' },
  1: { label: '进行中', color: '#3B82F6' },
  2: { label: '已完成', color: '#10B981' },
  3: { label: '已过期', color: '#EF4444' },
}
