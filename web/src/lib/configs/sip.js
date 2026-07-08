import { Repeat } from 'lucide-svelte'

export default {
  icon: Repeat,
  titleKey: 'sip.title',
  listCommand: ['sip', 'list'],
  createCommand: ['sip', 'create'],
  fields: [
    { name: 'id', labelKey: 'sip.field.id', type: 'text', required: true },
    { name: 'holding_id', labelKey: 'sip.field.holding_id', type: 'text', required: true, arg: 'holding' },
    { name: 'amount', labelKey: 'sip.field.amount', type: 'number', required: true },
    { name: 'frequency', labelKey: 'sip.field.frequency', type: 'select', required: true, options: ['monthly', 'quarterly'] },
    { name: 'sip_date', labelKey: 'sip.field.sip_date', type: 'number', required: true, arg: 'sip-date' },
    { name: 'start_date', labelKey: 'sip.field.start_date', type: 'date', required: true },
    { name: 'end_date', labelKey: 'sip.field.end_date', type: 'date', arg: 'end-date' },
  ],
}
