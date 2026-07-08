import { HeartPulse } from 'lucide-svelte'

export default {
  icon: HeartPulse,
  titleKey: 'tax_80d.title',
  command: ['tax', 'check80d'],
  fields: [
    { name: 'fy', labelKey: 'field.fy', type: 'text', placeholder: '2024-25' },
  ],
}
