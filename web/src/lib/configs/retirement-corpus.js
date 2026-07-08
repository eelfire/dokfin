import { Landmark } from 'lucide-svelte'

export default {
  icon: Landmark,
  titleKey: 'retirement_corpus.title',
  command: ['retirement', 'corpus'],
  fields: [
    { name: 'monthly_expense', labelKey: 'field.monthly_expense', type: 'number', required: true },
    { name: 'current_age', labelKey: 'field.current_age', type: 'number', required: true },
    { name: 'retire_age', labelKey: 'field.retire_age', type: 'number', required: true },
    { name: 'life_expectancy', labelKey: 'field.life_expectancy', type: 'number', placeholder: '85' },
    { name: 'inflation', labelKey: 'field.inflation', type: 'number', placeholder: '6.0' },
    { name: 'expected_return', labelKey: 'field.expected_return', type: 'number', placeholder: '8.0' },
    { name: 'safety_margin_pct', labelKey: 'field.safety_margin_pct', type: 'number', placeholder: '25' },
  ],
}
