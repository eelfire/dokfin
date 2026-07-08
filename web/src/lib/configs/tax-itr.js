import { FileSpreadsheet } from 'lucide-svelte'

export default {
  icon: FileSpreadsheet,
  titleKey: 'tax_itr.title',
  command: ['tax', 'itr', 'estimate'],
  fields: [
    { name: 'fy', labelKey: 'field.fy', type: 'text', placeholder: '2024-25' },
  ],
}
