import { HandCoins } from 'lucide-svelte'

export default {
  icon: HandCoins,
  titleKey: 'budget_contribute.title',
  createCommand: ['budget', 'contribute'],
  fields: [
    { name: 'budget_id', labelKey: 'budget_contribute.field.budget_id', type: 'text', required: true },
    { name: 'contributor', labelKey: 'budget_contribute.field.contributor', type: 'entity', required: true },
    { name: 'amount', labelKey: 'budget_contribute.field.amount', type: 'number', required: true },
  ],
}
