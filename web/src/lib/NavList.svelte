<script>
  import { t } from './i18n'

  let { groups, pages, currentRoute, iconFor } = $props()
</script>

<nav>
  {#each groups as g (g.labelKey ?? 'home')}
    {#if g.labelKey}<small>{$t(g.labelKey)}</small>{/if}
    <ul>
      {#each g.paths as path (path)}
        {@const Icon = iconFor(path)}
        <li>
          <a href={`#${path}`} aria-current={currentRoute === path ? 'page' : undefined}>
            {#if Icon}<Icon size={16} aria-hidden="true" />{/if}
            <span>{$t(pages[path].navKey)}</span>
          </a>
        </li>
      {/each}
    </ul>
  {/each}
</nav>
