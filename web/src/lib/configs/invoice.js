import { FileText } from 'lucide-svelte'

export default {
  icon: FileText,
  titleKey: 'invoice.title',
  listCommand: ['invoice', 'list'],
  createCommand: ['invoice', 'create'],
  fields: [
    { name: 'id', labelKey: 'invoice.field.id', type: 'text', required: true },
    { name: 'invoice_no', labelKey: 'invoice.field.invoice_no', type: 'text', required: true },
    { name: 'book_id', labelKey: 'invoice.field.book_id', type: 'book', required: true, arg: 'book' },
    { name: 'customer', labelKey: 'invoice.field.customer', type: 'text', required: true },
    { name: 'customer_gstin', labelKey: 'invoice.field.customer_gstin', type: 'text' },
    { name: 'date', labelKey: 'invoice.field.date', type: 'date', required: true },
    { name: 'due_date', labelKey: 'invoice.field.due_date', type: 'date' },
    { name: 'items', labelKey: 'invoice.field.items', type: 'text', required: true, placeholder: 'Consulting:9983:1:50000:18' },
  ],
}
