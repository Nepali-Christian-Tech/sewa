import { describe, expect, it } from 'vitest';
import { formatTimer, isOver, timerValue, type TimerState } from './timer';

const down: TimerState = { mode: 'down', running: true, ms: 300_000, onScreen: false };

describe('service timer (task 2c-03)', () => {
  it('counts on from when the state arrived', () => {
    expect(timerValue(down, 1500)).toBe(298_500);
    expect(timerValue({ ...down, mode: 'up', ms: 1000 }, 1500)).toBe(2500);
    expect(timerValue({ ...down, running: false }, 99_000)).toBe(300_000);
  });

  it('shows minutes and seconds, and hours when long', () => {
    expect(formatTimer(300_000, 'down')).toBe('5:00');
    expect(formatTimer(299_001, 'down')).toBe('5:00'); // a countdown rounds up
    expect(formatTimer(299_000, 'down')).toBe('4:59');
    expect(formatTimer(0, 'down')).toBe('0:00');
    expect(formatTimer(59_999, 'up')).toBe('0:59'); // counting up rounds down
    expect(formatTimer(3_723_000, 'up')).toBe('1:02:03');
  });

  it('shows the time over a countdown with a minus sign, in red', () => {
    expect(formatTimer(-12_000, 'down')).toBe('−0:12');
    expect(isOver(-12_000, 'down')).toBe(true);
    expect(isOver(-500, 'down')).toBe(false); // still shows 0:00
    expect(formatTimer(-500, 'down')).toBe('0:00');
    expect(isOver(-12_000, 'up')).toBe(false);
  });
});
