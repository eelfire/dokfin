import { TrendingUp } from 'lucide-svelte'

export default {
  icon: TrendingUp,
  titleKey: 'holding.title',
  listCommand: ['portfolio', 'holding', 'list'],
  createCommand: ['portfolio', 'holding', 'add'],
  updateCommand: ['portfolio', 'holding', 'update'],
  deleteCommand: ['portfolio', 'holding', 'delete'],
  fields: [
    { name: 'id', labelKey: 'holding.field.id', type: 'text', required: true },
    { name: 'name', labelKey: 'holding.field.name', type: 'text', required: true },
    { name: 'type', labelKey: 'holding.field.type', type: 'select', required: true, options: ['stock', 'mf', 'fd', 'ppf', 'nps', 'bond', 'crypto', 'esop', 'chit', 'sgb'] },
    { name: 'entity_id', labelKey: 'holding.field.entity_id', type: 'entity' },
    { name: 'symbol', labelKey: 'holding.field.symbol', type: 'text' },
    { name: 'quantity', labelKey: 'holding.field.quantity', type: 'number' },
    { name: 'avg_price', labelKey: 'holding.field.avg_price', type: 'number' },
    { name: 'buy_date', labelKey: 'holding.field.buy_date', type: 'date' },
    { name: 'broker', labelKey: 'holding.field.broker', type: 'text' },
  ],
}
