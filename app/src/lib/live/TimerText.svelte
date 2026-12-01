<script lang="ts">
  // The service timer as text (task 2c-03), counting on by itself from
  // when this snapshot arrived. Used on the stage screen, the main screen,
  // and the operator's live panel.
  import { localDigits } from '../i18n/i18n.svelte';
  import { formatTimer, isOver, timerValue, type TimerState } from './timer';

  interface Props {
    timer: TimerState;
  }

  let { timer }: Props = $props();

  let elapsed = $state(0);

  // A new snapshot (a new object) starts counting from zero again.
  $effect(() => {
    const snapshot = timer;
    elapsed = 0;
    if (!snapshot.running) return;
    const start = performance.now();
    // Twice a second keeps the seconds steady; cheap on old laptops.
    const tick = setInterval(() => (elapsed = performance.now() - start), 500);
    return () => clearInterval(tick);
  });

  const value = $derived(timerValue(timer, elapsed));
</script>

<span class="timer" class:over={isOver(value, timer.mode)} class:paused={!timer.running}
  >{localDigits(formatTimer(value, timer.mode))}</span
>

<style>
  .timer {
    font-variant-numeric: tabular-nums;
  }

  .over {
    /* A page can set its own red (the operator's light theme needs a darker one). */
    color: var(--timer-over, #ff8a80);
  }

  .paused {
    opacity: 0.65;
  }
</style>
