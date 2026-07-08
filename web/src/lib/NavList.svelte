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

<style>
  /* Pico CSS defaults nav > ul to a horizontal flex row (built for top navbars) and
     only overrides it to block/vertical when nested inside <aside> — this component
     needs to look right regardless of ancestor (it's also used standalone on the
     mobile /more page), so it sets its own layout instead of relying on that. */
  nav, ul, li {
    display: block;
  }

  small {
    display: block;
    margin: 1.25rem 0 0.35rem;
    padding: 0 0.6rem;
    font-size: 0.7rem;
    font-weight: 600;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: var(--pico-muted-color);
  }

  ul {
    list-style: none;
    padding: 0;
    margin: 0;
  }

  a {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    padding: 0.4rem 0.6rem;
    border-radius: var(--pico-border-radius);
    color: var(--pico-color);
    text-decoration: none;
    border-left: 3px solid transparent;
  }

  a :global(svg) {
    flex-shrink: 0;
    opacity: 0.75;
  }

  a:hover {
    background: var(--pico-muted-border-color);
  }

  a[aria-current='page'] {
    background: color-mix(in srgb, var(--pico-primary) 12%, transparent);
    border-left-color: var(--pico-primary);
    color: var(--pico-primary);
    font-weight: 600;
  }

  a[aria-current='page'] :global(svg) {
    opacity: 1;
  }
</style>
