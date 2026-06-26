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
    color: item.status === 2 ? '#7b8f7f' : '#3f7f72',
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
  height: calc(100vh - 146px);
  min-height: 460px;
  background: var(--bg-card);
  border-radius: var(--radius);
  padding: 14px;
  border: 1px solid var(--border);
  overflow: hidden;
}

:deep(.fc) {
  font-family: 'Instrument Sans', -apple-system, BlinkMacSystemFont, sans-serif;
  --fc-border-color: rgba(39, 45, 42, 0.08);
  --fc-page-bg-color: #fffefa;
}

:deep(.fc-header-toolbar) {
  margin-bottom: 12px !important;
}

:deep(.fc-toolbar-title) {
  font-size: 20px !important;
  font-weight: 650 !important;
  color: var(--primary) !important;
}

:deep(.fc-button-primary) {
  background: var(--bg-panel) !important;
  border-color: var(--border) !important;
  color: var(--primary) !important;
  border-radius: var(--radius-sm) !important;
  font-weight: 500 !important;
  box-shadow: none !important;
}

:deep(.fc-button-primary:hover) {
  background: #f8f8f4 !important;
  border-color: var(--border-strong) !important;
}

:deep(.fc-button-primary.fc-button-active) {
  background: var(--accent-soft) !important;
  border-color: rgba(63, 127, 114, 0.2) !important;
  color: var(--primary) !important;
}

:deep(.fc-daygrid-event) {
  display: block;
  width: 100%;
  max-width: 100%;
  padding: 2px 5px;
  border-radius: 5px;
  font-size: 11px;
  border: none;
  line-height: 1.25;
}

:deep(.fc-daygrid-day-events) {
  min-height: 0 !important;
}

:deep(.fc-daygrid-event-harness) {
  margin-top: 2px;
  width: min(100%, 128px);
  max-width: calc(100% - 6px);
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

:deep(.fc-col-header-cell-cushion) {
  font-size: 12px;
  padding: 8px 4px;
}

:deep(.fc-daygrid-day-number) {
  font-size: 12px;
  padding: 7px;
}

:deep(.fc-day-today) {
  background: rgba(63, 127, 114, 0.06) !important;
}

:deep(.fc .fc-scrollgrid),
:deep(.fc-theme-standard td),
:deep(.fc-theme-standard th) {
  border-color: rgba(39, 45, 42, 0.07) !important;
}

:deep(.fc .fc-scrollgrid) {
  border-radius: 8px;
  overflow: hidden;
}
</style>
