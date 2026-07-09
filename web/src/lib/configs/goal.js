import { Target } from 'lucide-svelte'

export default {
  icon: Target,
  titleKey: 'goal.title',
  listCommand: ['goal', 'list'],
  createCommand: ['goal', 'create'],
  updateCommand: ['goal', 'update'],
  deleteCommand: ['goal', 'delete'],
  fields: [
    { name: 'id', labelKey: 'goal.field.id', type: 'text', required: true },
    { name: 'name', labelKey: 'goal.field.name', type: 'text', required: true },
    { name: 'target_amount', labelKey: 'goal.field.target_amount', type: 'number', required: true },
    { name: 'target_date', labelKey: 'goal.field.target_date', type: 'date', required: true },
    { name: 'current_amount', labelKey: 'goal.field.current_amount', type: 'number' },
    { name: 'entity_id', labelKey: 'goal.field.entity_id', type: 'entity' },
  ],
}
