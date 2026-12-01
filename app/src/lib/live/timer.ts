// The service timer (task 2c-03): pure functions, unit tested.
//
// The operator sends the timer as it stands at the moment of sending; each
// screen counts on from when the state arrived. Screens never compare
// clocks with the operator, so a laptop and a phone whose clocks differ by
// minutes still show the same time.

export interface TimerState {
  /** 'down': counts down to zero, then shows the time over; 'up': counts up from zero. */
  mode: 'down' | 'up';
  running: boolean;
  /** When sent: the time left ('down', negative when over) or the time passed ('up'), in ms. */
  ms: number;
  /** Also shown on the main screen, not only the stage screen. */
  onScreen: boolean;
}

/** The timer's value `elapsed` ms after it was sent (or read). */
export function timerValue(timer: TimerState, elapsed: number): number {
  if (!timer.running) return timer.ms;
  return timer.mode === 'down' ? timer.ms - elapsed : timer.ms + elapsed;
}

/**
 * "4:59", "1:02:03", or "−0:12" for a countdown that has run over. A
 * countdown rounds up, so it shows 5:00 when started and 0:00 only at zero.
 */
export function formatTimer(ms: number, mode: TimerState['mode']): string {
  const seconds = mode === 'down' ? Math.ceil(ms / 1000) : Math.floor(ms / 1000);
  const over = seconds < 0;
  const total = Math.abs(seconds);
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = String(total % 60).padStart(2, '0');
  const text = h > 0 ? `${h}:${String(m).padStart(2, '0')}:${s}` : `${m}:${s}`;
  // U+2212, the minus sign, reads better than a hyphen at a distance.
  return over ? `−${text}` : text;
}

/** A countdown that has passed zero: screens show it in red. */
export function isOver(ms: number, mode: TimerState['mode']): boolean {
  return mode === 'down' && Math.ceil(ms / 1000) < 0;
}
