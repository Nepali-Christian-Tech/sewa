<script lang="ts">
  // The service timer in the live panel (task 2c-03): count down from a
  // number of minutes, or count up; pause, stop, and show it on the main
  // screen too. Stage screens always show it.
  import TimerText from '../lib/live/TimerText.svelte';
  import { t } from '../lib/i18n/i18n.svelte';
  import type { LiveController } from './live.svelte';

  interface Props {
    live: LiveController;
  }

  let { live }: Props = $props();

  let minutes = $state(5);
  /** What the screens were sent: the text here counts exactly as theirs does. */
  const sent = $derived(live.sent?.timer ?? null);
</script>

{#if live.timer && sent}
  <div class="running">
    <span class="value" role="timer" aria-label={t('timer.heading')}><TimerText timer={sent} /></span>
    <button type="button" class="small" onclick={() => live.toggleTimer()}
      >{live.timer.running ? t('timer.pause') : t('timer.resume')}</button
    >
    <button type="button" class="small" onclick={() => live.stopTimer()}>{t('timer.stop')}</button>
  </div>
  <label class="check">
    <input
      type="checkbox"
      checked={live.timer.onScreen}
      onchange={(e) => live.setTimerOnScreen(e.currentTarget.checked)}
    />
    {t('timer.onScreen')}
  </label>
{:else}
  <form
    class="start"
    onsubmit={(e) => {
      e.preventDefault();
      if (minutes > 0) live.startCountdown(minutes);
    }}
  >
    <label class="visually-hidden" for="timer-minutes">{t('timer.minutes')}</label>
    <input id="timer-minutes" type="number" min="1" max="600" step="1" bind:value={minutes} />
    <span class="unit" aria-hidden="true">{t('timer.minutesShort')}</span>
    <button type="submit" class="small" disabled={!(minutes > 0)}>{t('timer.countdown')}</button>
    <button type="button" class="small" onclick={() => live.startCountUp()}>{t('timer.countUp')}</button>
  </form>
{/if}

<style>
  .running,
  .start {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }

  .value {
    min-width: 4.5ch;
    font-size: var(--text-title);
    font-weight: 700;
    /* The operator's own red, readable in both themes. */
    --timer-over: var(--danger);
  }

  input[type='number'] {
    width: 4.5em;
    height: var(--control-sm);
    padding: 0 var(--space-2);
    background: var(--bg);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
  }

  .unit {
    margin-left: calc(-1 * var(--space-2));
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  .check {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin-top: var(--space-2);
    font-size: var(--text-secondary);
  }

  .small {
    height: var(--control-sm);
    padding: 0 var(--space-4);
    background: var(--raised);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    font-size: var(--text-secondary);
    cursor: pointer;
  }
</style>
