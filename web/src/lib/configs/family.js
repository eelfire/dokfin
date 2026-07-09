import { Heart } from 'lucide-svelte'

export default {
  icon: Heart,
  titleKey: 'family.title',
  listCommand: ['family', 'list'],
  createCommand: ['family', 'create'],
  updateCommand: ['family', 'update'],
  deleteCommand: ['family', 'delete'],
  fields: [
    { name: 'id', labelKey: 'family.field.id', type: 'text', required: true },
    { name: 'name', labelKey: 'family.field.name', type: 'text', required: true },
    { name: 'relation', labelKey: 'family.field.relation', type: 'text', required: true },
    { name: 'entity_id', labelKey: 'family.field.entity_id', type: 'entity' },
    { name: 'pan', labelKey: 'family.field.pan', type: 'text' },
    { name: 'dob', labelKey: 'family.field.dob', type: 'date' },
  ],
}
