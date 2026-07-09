import { ListTree } from 'lucide-svelte'

export default {
  icon: ListTree,
  titleKey: 'ledger_account.title',
  listCommand: ['ledger', 'account', 'list'],
  listFilter: { name: 'book_id', labelKey: 'ledger_account.field.book_id', arg: 'book' },
  createCommand: ['ledger', 'account', 'create'],
  updateCommand: ['ledger', 'account', 'update'],
  deleteCommand: ['ledger', 'account', 'delete'],
  fields: [
    { name: 'id', labelKey: 'ledger_account.field.id', type: 'text', required: true },
    { name: 'book_id', labelKey: 'ledger_account.field.book_id', type: 'book', required: true, arg: 'book', editable: false },
    { name: 'name', labelKey: 'ledger_account.field.name', type: 'text', required: true },
    { name: 'type', labelKey: 'ledger_account.field.type', type: 'select', required: true, options: ['asset', 'liability', 'income', 'expense', 'equity'] },
    { name: 'parent_id', labelKey: 'ledger_account.field.parent_id', type: 'text' },
  ],
}
