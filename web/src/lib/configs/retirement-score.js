import { Gauge } from 'lucide-svelte'

export default {
  icon: Gauge,
  titleKey: 'retirement_score.title',
  command: ['retirement', 'score'],
  fields: [
    { name: 'monthly_expense', labelKey: 'field.monthly_expense', type: 'number' },
    { name: 'current_age', labelKey: 'field.current_age', type: 'number', placeholder: '40' },
    { name: 'retire_age', labelKey: 'field.retire_age', type: 'number', placeholder: '60' },
    { name: 'life_expectancy', labelKey: 'field.life_expectancy', type: 'number', placeholder: '85' },
    { name: 'inflation', labelKey: 'field.inflation', type: 'number', placeholder: '6.0' },
  ],
}
