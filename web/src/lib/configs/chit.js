import { Users2 } from 'lucide-svelte'

export default {
  icon: Users2,
  titleKey: 'chit.title',
  listCommand: ['chit', 'list'],
  createCommand: ['chit', 'create'],
  updateCommand: ['chit', 'update'],
  deleteCommand: ['chit', 'delete'],
  fields: [
    { name: 'id', labelKey: 'chit.field.id', type: 'text', required: true },
    { name: 'name', labelKey: 'chit.field.name', type: 'text', required: true },
    { name: 'monthly_amount', labelKey: 'chit.field.monthly_amount', type: 'number', required: true },
    { name: 'total_members', labelKey: 'chit.field.total_members', type: 'number', required: true },
    { name: 'total_months', labelKey: 'chit.field.total_months', type: 'number', required: true },
    { name: 'start_date', labelKey: 'chit.field.start_date', type: 'date', required: true },
    { name: 'entity_id', labelKey: 'chit.field.entity_id', type: 'entity' },
  ],
}
