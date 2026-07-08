import { CheckSquare } from 'lucide-svelte'

export default {
  icon: CheckSquare,
  titleKey: 'tax_80c.title',
  command: ['tax', 'check80c'],
  fields: [
    { name: 'fy', labelKey: 'field.fy', type: 'text', placeholder: '2024-25' },
  ],
}
