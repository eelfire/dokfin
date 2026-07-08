import { LineChart } from 'lucide-svelte'

export default {
  icon: LineChart,
  titleKey: 'tax_capital_gains.title',
  command: ['tax', 'capital-gains'],
  fields: [
    { name: 'fy', labelKey: 'field.fy', type: 'text', placeholder: '2024-25' },
  ],
}
