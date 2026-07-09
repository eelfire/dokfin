import { Wallet } from 'lucide-svelte'

export default {
  icon: Wallet,
  titleKey: 'budget.title',
  listCommand: ['budget', 'list'],
  createCommand: ['budget', 'create'],
  updateCommand: ['budget', 'update'],
  deleteCommand: ['budget', 'delete'],
  fields: [
    { name: 'id', labelKey: 'budget.field.id', type: 'text', required: true },
    { name: 'name', labelKey: 'budget.field.name', type: 'text', required: true },
    { name: 'period_type', labelKey: 'budget.field.period_type', type: 'select', required: true, options: ['monthly', 'yearly', 'event', 'festival', 'custom'] },
    { name: 'total', labelKey: 'budget.field.total', type: 'number', required: true },
    { name: 'start_date', labelKey: 'budget.field.start_date', type: 'date', required: true },
    { name: 'end_date', labelKey: 'budget.field.end_date', type: 'date' },
    { name: 'entity_id', labelKey: 'budget.field.entity_id', type: 'entity' },
  ],
}
