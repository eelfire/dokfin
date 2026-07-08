<script>
  let { label, value, subs = [] } = $props()
</script>

<article class="hero-stat">
  <div class="hero-stat-label">{label}</div>
  <div class="hero-stat-value">{value}</div>
  {#if subs.length}
    <div class="hero-stat-subs">
      {#each subs as s (s.label)}
        <span>
          {s.label}
          <b class={s.tone === 'positive' ? 'tone-positive' : s.tone === 'negative' ? 'tone-negative' : ''}>{s.value}</b>
        </span>
      {/each}
    </div>
  {/if}
</article>

<style>
  .hero-stat {
    background: var(--neutral-900);
    border-radius: var(--radius-lg);
    padding: var(--space-4) var(--space-6);
    margin-bottom: var(--space-4);
  }
  .hero-stat-label {
    font-size: 0.72rem;
    color: var(--neutral-300);
    text-transform: uppercase;
    letter-spacing: 0.04em;
  }
  .hero-stat-value {
    font-size: 1.9rem;
    font-weight: 700;
    color: #fff;
    font-variant-numeric: tabular-nums;
    margin-top: var(--space-1);
  }
  .hero-stat-subs {
    display: flex;
    gap: var(--space-4);
    margin-top: var(--space-3);
  }
  .hero-stat-subs span {
    font-size: 0.72rem;
    color: #D4D4D8;
  }
  .hero-stat-subs b {
    font-weight: 700;
    margin-left: 0.3em;
  }
  .tone-positive { color: #4ADE80; }
  .tone-negative { color: #F87171; }
</style>
