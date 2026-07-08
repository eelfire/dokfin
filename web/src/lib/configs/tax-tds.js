import { Percent } from 'lucide-svelte'

export default {
  icon: Percent,
  titleKey: 'tax_tds.title',
  command: ['tax', 'tds'],
  fields: [
    { name: 'fy', labelKey: 'field.fy', type: 'text', placeholder: '2024-25' },
  ],
}
