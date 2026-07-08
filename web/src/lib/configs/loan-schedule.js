import { CalendarClock } from 'lucide-svelte'

export default {
  icon: CalendarClock,
  titleKey: 'loan_schedule.title',
  command: ['loan', 'schedule'],
  fields: [
    { name: 'loan_id', labelKey: 'field.loan_id', type: 'text', required: true, positional: true },
    { name: 'months', labelKey: 'field.months', type: 'number', placeholder: '12' },
  ],
}
