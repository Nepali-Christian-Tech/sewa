<script lang="ts">
  // Clock in the top bar: hours and minutes, in the interface's digits.
  import { localDigits } from '../lib/i18n/i18n.svelte';

  let now = $state(new Date());

  $effect(() => {
    // Every 10 seconds is enough for a minute display and cheap on old laptops.
    const timer = setInterval(() => (now = new Date()), 10_000);
    return () => clearInterval(timer);
  });

  const text = $derived(
    localDigits(`${String(now.getHours()).padStart(2, '0')}:${String(now.getMinutes()).padStart(2, '0')}`),
  );
</script>

<time class="clock" datetime={now.toISOString()}>{text}</time>

<style>
  .clock {
    font-variant-numeric: tabular-nums;
    font-weight: 600;
    color: var(--text-muted);
    white-space: nowrap;
  }
</style>
