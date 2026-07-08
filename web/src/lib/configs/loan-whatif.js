import { HelpCircle } from 'lucide-svelte'

export default {
  icon: HelpCircle,
  titleKey: 'loan_whatif.title',
  command: ['loan', 'whatif'],
  fields: [
    { name: 'loan_id', labelKey: 'field.loan_id', type: 'text', required: true, positional: true },
    { name: 'prepayment', labelKey: 'field.prepayment', type: 'number', required: true },
  ],
}
