import { Eye } from 'lucide-svelte'

export default {
  icon: Eye,
  titleKey: 'expense_detail.title',
  idLabelKey: 'field.split_id',
  sections: [
    { titleKey: 'expense_detail.section.lines', command: ['expense', 'show'] },
  ],
  action: { labelKey: 'action.settle', command: ['expense', 'settle'] },
}
