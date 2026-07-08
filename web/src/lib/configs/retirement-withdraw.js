import { ArrowDownToLine } from 'lucide-svelte'

export default {
  icon: ArrowDownToLine,
  titleKey: 'retirement_withdraw.title',
  command: ['retirement', 'withdraw'],
  fields: [
    { name: 'corpus', labelKey: 'field.corpus', type: 'number', required: true },
    { name: 'rate', labelKey: 'field.rate', type: 'number', required: true },
    { name: 'years', labelKey: 'field.years', type: 'number', placeholder: '30' },
  ],
}
