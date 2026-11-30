import { describe, expect, it } from 'vitest';
import { isLiveMessage, shouldApply } from './messages';

describe('shouldApply', () => {
  it('applies the first state', () => {
    expect(shouldApply(null, { session: 'a', seq: 5 })).toBe(true);
  });

  it('applies a higher seq in the same session', () => {
    expect(shouldApply({ session: 'a', seq: 5 }, { session: 'a', seq: 6 })).toBe(true);
  });

  it('ignores an equal or lower seq in the same session', () => {
    expect(shouldApply({ session: 'a', seq: 5 }, { session: 'a', seq: 5 })).toBe(false);
    expect(shouldApply({ session: 'a', seq: 5 }, { session: 'a', seq: 4 })).toBe(false);
  });

  it('applies a new session even when its seq restarted', () => {
    expect(shouldApply({ session: 'a', seq: 128 }, { session: 'b', seq: 1 })).toBe(true);
  });
});

describe('isLiveMessage', () => {
  const state = {
    type: 'state',
    session: 'a',
    seq: 1,
    hide: 'none',
    slide: { kind: 'song', lines: ['line'], roman: null, reference: null },
    next: null,
    background: { type: 'color', value: '#16233f' },
    textScale: 1,
    message: null,
  };

  it('accepts known messages', () => {
    expect(isLiveMessage(state)).toBe(true);
    expect(isLiveMessage({ type: 'request-state' })).toBe(true);
    expect(isLiveMessage({ type: 'ping' })).toBe(true);
    expect(isLiveMessage({ type: 'heartbeat', role: 'display', id: 'x' })).toBe(true);
  });

  it('rejects junk', () => {
    expect(isLiveMessage(null)).toBe(false);
    expect(isLiveMessage('state')).toBe(false);
    expect(isLiveMessage({ type: 'unknown' })).toBe(false);
    expect(isLiveMessage({ ...state, slide: null })).toBe(false);
    expect(isLiveMessage({ ...state, seq: '1' })).toBe(false);
  });
});
