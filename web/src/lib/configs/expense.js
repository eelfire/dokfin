import { Receipt } from 'lucide-svelte'

export default {
  icon: Receipt,
  titleKey: 'expense.title',
  listCommand: ['expense', 'list'],
  createCommand: ['expense', 'create'],
  fields: [
    { name: 'id', labelKey: 'expense.field.id', type: 'text', required: true },
    { name: 'name', labelKey: 'expense.field.name', type: 'text', required: true },
    { name: 'total', labelKey: 'expense.field.total', type: 'number', required: true },
    { name: 'paid_by', labelKey: 'expense.field.paid_by', type: 'text', required: true },
    { name: 'date', labelKey: 'expense.field.date', type: 'date', required: true },
    { name: 'members', labelKey: 'expense.field.members', type: 'text', required: true,
      hintKey: 'expense.field.members_hint' },
  ],
}
