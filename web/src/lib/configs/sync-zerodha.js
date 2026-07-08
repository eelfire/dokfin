import { UploadCloud } from 'lucide-svelte'

export default {
  icon: UploadCloud,
  titleKey: 'sync_zerodha.title',
  command: ['sync', 'zerodha'],
  fields: [
    { name: 'book_id', labelKey: 'ledger_account.field.book_id', type: 'text', required: true, arg: 'book' },
  ],
}
