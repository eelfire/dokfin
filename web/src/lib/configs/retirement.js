import { PiggyBank } from 'lucide-svelte'

export default {
  icon: PiggyBank,
  titleKey: 'retirement.title',
  listCommand: ['retirement', 'plan', 'list'],
  createCommand: ['retirement', 'plan', 'create'],
  fields: [
    { name: 'id', labelKey: 'retirement.field.id', type: 'text', required: true },
    { name: 'entity_id', labelKey: 'retirement.field.entity_id', type: 'entity' },
    { name: 'monthly_expense', labelKey: 'retirement.field.monthly_expense', type: 'number', required: true },
    { name: 'current_age', labelKey: 'retirement.field.current_age', type: 'number', required: true },
    { name: 'retire_age', labelKey: 'retirement.field.retire_age', type: 'number', required: true },
    { name: 'life_expectancy', labelKey: 'retirement.field.life_expectancy', type: 'number', placeholder: '85' },
    { name: 'inflation', labelKey: 'retirement.field.inflation', type: 'number', placeholder: '6.0' },
    { name: 'expected_return', labelKey: 'retirement.field.expected_return', type: 'number', placeholder: '8.0' },
  ],
}
