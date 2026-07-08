<script>
  let { value = $bindable('') } = $props()
</script>

<div class="amount-input">
  <span class="amount-currency">₹</span>
  <input
    type="text"
    inputmode="decimal"
    autocomplete="off"
    placeholder="0"
    bind:value
    oninput={(e) => {
      e.target.value = e.target.value.replace(/[^0-9.]/g, '')
      value = e.target.value
    }}
  />
</div>

<style>
  .amount-input {
    display: flex;
    align-items: baseline;
    justify-content: center;
    gap: 0.25rem;
    margin-bottom: var(--space-4);
  }
  .amount-currency {
    font-size: 1.3rem;
    color: var(--neutral-300);
  }
  input {
    font-size: 2.3rem;
    font-weight: 700;
    color: var(--neutral-900);
    border: none;
    outline: none;
    width: 100%;
    text-align: center;
    font-variant-numeric: tabular-nums;
    background: transparent;
  }
</style>
