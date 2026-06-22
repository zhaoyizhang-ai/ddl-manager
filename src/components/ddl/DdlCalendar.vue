<script setup lang="ts">
import { computed } from 'vue'
import FullCalendar from '@fullcalendar/vue3'
import dayGridPlugin from '@fullcalendar/daygrid'
import timeGridPlugin from '@fullcalendar/timegrid'
import interactionPlugin from '@fullcalendar/interaction'
import type { DdlItem } from '../../types/ddl'
import { PriorityMap } from '../../types/ddl'

const props = defineProps<{
  items: DdlItem[]
}>()

const emit = defineEmits<{
  eventClick: [item: DdlItem]
}>()

const calendarOptions = computed(() => ({
  plugins: [dayGridPlugin, timeGridPlugin, interactionPlugin],
  initialView: 'dayGridMonth',
  headerToolbar: {
    left: 'prev,next today',
    center: 'title',
    right: 'dayGridMonth,timeGridWeek,timeGridDay',
  },
  locale: 'zh-cn',
  events: props.items.map(item => ({
    id: String(item.id),
    title: item.title,
    start: item.ddl_time,
    color: item.status === 2 ? '#10B981' : PriorityMap[item.priority]?.color || '#3B82F6',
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
  height: calc(100vh - 100px);
  background: white;
  border-radius: 12px;
  padding: 16px;
  box-shadow: 0 2px 8px rgba(0, 0, 0, 0.1);
}

:deep(.fc) {
  font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
}

:deep(.fc-toolbar-title) {
  font-size: 18px !important;
}

:deep(.fc-button-primary) {
  background: #3B82F6 !important;
  border-color: #3B82F6 !important;
}

:deep(.fc-button-primary:hover) {
  background: #2563EB !important;
}

:deep(.fc-daygrid-event) {
  padding: 2px 6px;
  border-radius: 4px;
  font-size: 12px;
}
</style>
