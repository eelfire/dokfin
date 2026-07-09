import { BookOpen } from 'lucide-svelte'

export default {
  icon: BookOpen,
  titleKey: 'ledger_book.title',
  listCommand: ['ledger', 'book', 'list'],
  createCommand: ['ledger', 'book', 'create'],
  updateCommand: ['ledger', 'book', 'update'],
  deleteCommand: ['ledger', 'book', 'delete'],
  fields: [
    { name: 'id', labelKey: 'ledger_book.field.id', type: 'text', required: true },
    { name: 'name', labelKey: 'ledger_book.field.name', type: 'text', required: true },
    { name: 'entity_id', labelKey: 'ledger_book.field.entity_id', type: 'entity' },
    { name: 'currency', labelKey: 'ledger_book.field.currency', type: 'text', placeholder: 'INR' },
    { name: 'fiscal_year_start', labelKey: 'ledger_book.field.fiscal_year_start', type: 'text', placeholder: '04-01' },
  ],
}
