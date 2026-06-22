import { sendNotification, isPermissionGranted, requestPermission } from '@tauri-apps/plugin-notification'
import type { DdlItem } from '../types/ddl'

export function useNotification() {
  async function ensurePermission(): Promise<boolean> {
    let granted = await isPermissionGranted()
    if (!granted) {
      const permission = await requestPermission()
      granted = permission === 'granted'
    }
    return granted
  }

  async function notifyDdlReminder(ddl: DdlItem) {
    const hasPermission = await ensurePermission()
    if (!hasPermission) return

    sendNotification({
      title: 'DDL 到期提醒',
      body: `「${ddl.title}」即将到期，请尽快处理`,
    })
  }

  async function notifyDdlOverdue(ddl: DdlItem) {
    const hasPermission = await ensurePermission()
    if (!hasPermission) return

    sendNotification({
      title: 'DDL 已过期',
      body: `「${ddl.title}」已超过截止时间`,
    })
  }

  return { notifyDdlReminder, notifyDdlOverdue, ensurePermission }
}
