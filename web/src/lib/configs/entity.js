import { Users } from 'lucide-svelte'

export default {
  icon: Users,
  titleKey: 'entity.title',
  listCommand: ['entity', 'list'],
  createCommand: ['entity', 'create'],
  updateCommand: ['entity', 'update'],
  deleteCommand: ['entity', 'delete'],
  fields: [
    { name: 'id', labelKey: 'entity.field.id', type: 'text', required: true },
    { name: 'name', labelKey: 'entity.field.name', type: 'text', required: true },
    { name: 'type', labelKey: 'entity.field.type', type: 'select', required: true, options: ['individual', 'huf', 'company', 'trust'] },
    { name: 'pan', labelKey: 'entity.field.pan', type: 'text' },
    { name: 'aadhaar', labelKey: 'entity.field.aadhaar', type: 'text' },
    { name: 'dob', labelKey: 'entity.field.dob', type: 'date' },
    { name: 'parent_entity_id', labelKey: 'entity.field.parent_entity_id', type: 'entity' },
  ],
}
