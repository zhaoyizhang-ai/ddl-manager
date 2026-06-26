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
  0: { label: '低', color: '#A8A29E' },
  1: { label: '中', color: '#D97706' },
  2: { label: '高', color: '#EA580C' },
  3: { label: '紧急', color: '#DC2626' },
}

export const StatusMap: Record<number, { label: string; color: string }> = {
  0: { label: '待处理', color: '#78716C' },
  1: { label: '进行中', color: '#D97706' },
  2: { label: '已完成', color: '#16A34A' },
  3: { label: '已过期', color: '#DC2626' },
}
