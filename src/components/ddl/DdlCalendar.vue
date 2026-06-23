<script setup lang="ts">
import { computed } from 'vue'
import FullCalendar from '@fullcalendar/vue3'
import dayGridPlugin from '@fullcalendar/daygrid'
import interactionPlugin from '@fullcalendar/interaction'
import type { DdlItem } from '../../types/ddl'

const props = defineProps<{
  items: DdlItem[]
}>()

const emit = defineEmits<{
  eventClick: [item: DdlItem]
}>()

function getInitialDate(items: DdlItem[]): string {
  const pending = items.filter(item => item.status !== 2).sort((a, b) => new Date(a.ddl_time).getTime() - new Date(b.ddl_time).getTime())
  const base = pending[0] ?? items[0]
  return base ? base.ddl_time : new Date().toISOString()
}

const calendarOptions = computed(() => ({
  plugins: [dayGridPlugin, interactionPlugin],
  initialView: 'dayGridMonth',
  initialDate: getInitialDate(props.items),
  headerToolbar: {
    left: 'prev,next',
    center: 'title',
    right: '',
  },
  locale: 'zh-cn',
  events: props.items.map(item => ({
    id: String(item.id),
    title: item.title,
    start: item.ddl_time,
    color: item.status === 2 ? '#7b8f7f' : '#b86c4b',
    extendedProps: { item },
  })),
  eventClick(info: any) {
    const item = info.event.extendedProps.item as DdlItem
    emit('eventClick', item)
  },
  height: '100%',
}))
</script>

<template>
  <div class="calendar-container">
    <FullCalendar :options="calendarOptions" />
  </div>
</template>

<style scoped>
.calendar-container {
  height: calc(100vh - 112px);
  background: #fffdfa;
  border-radius: 16px;
  padding: 12px;
  border: 1px solid var(--border);
  overflow: hidden;
}

:deep(.fc) {
  font-family: 'Geist', -apple-system, BlinkMacSystemFont, sans-serif;
  --fc-border-color: rgba(76, 58, 44, 0.08);
  --fc-page-bg-color: #fffdfa;
}

:deep(.fc-toolbar-title) {
  font-size: 22px !important;
  font-weight: 700 !important;
  color: var(--primary) !important;
}

:deep(.fc-button-primary) {
  background: #fbf7f1 !important;
  border-color: var(--border) !important;
  color: var(--primary) !important;
  border-radius: 999px !important;
  font-weight: 500 !important;
  box-shadow: none !important;
}

:deep(.fc-button-primary:hover) {
  background: #f1e7dc !important;
  border-color: var(--border-strong) !important;
}

:deep(.fc-button-primary.fc-button-active) {
  background: #efe4d8 !important;
  border-color: rgba(188, 106, 70, 0.12) !important;
  color: var(--primary) !important;
}

:deep(.fc-daygrid-event) {
  display: block;
  width: 100%;
  max-width: 100%;
  padding: 1px 4px;
  border-radius: 4px;
  font-size: 10px;
  border: none;
}

:deep(.fc-daygrid-day-events) {
  min-height: 0 !important;
}

:deep(.fc-daygrid-event-harness) {
  margin-top: 1px;
  width: 38%;
  max-width: 38%;
  min-width: 0;
}

:deep(.fc-event-title) {
  white-space: nowrap;
  overflow: hidden;
  text-overflow: ellipsis;
}

:deep(.fc-col-header-cell-cushion),
:deep(.fc-daygrid-day-number) {
  font-weight: 500;
  color: var(--text-light);
}

:deep(.fc-day-today) {
  background: transparent !important;
}

:deep(.fc .fc-scrollgrid),
:deep(.fc-theme-standard td),
:deep(.fc-theme-standard th) {
  border-color: rgba(76, 58, 44, 0.07) !important;
}
</style>
