import { Eye } from 'lucide-svelte'

export default {
  icon: Eye,
  titleKey: 'chit_detail.title',
  idLabelKey: 'field.chit_id',
  sections: [
    { titleKey: 'chit_detail.section.members', command: ['chit', 'members'] },
    { titleKey: 'chit_detail.section.auctions', command: ['chit', 'auctions'] },
  ],
}
