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

describe('commands from remotes', () => {
  it('accepts only well-formed commands', () => {
    expect(isLiveMessage({ type: 'cmd', action: 'next' })).toBe(true);
    expect(isLiveMessage({ type: 'cmd', action: 'goto', slideIndex: 3 })).toBe(true);
    expect(isLiveMessage({ type: 'cmd', action: 'goto', slideIndex: -1 })).toBe(false);
    expect(isLiveMessage({ type: 'cmd', action: 'jump', section: 'c1' })).toBe(true);
    expect(isLiveMessage({ type: 'cmd', action: 'hide', value: 'black' })).toBe(true);
    expect(isLiveMessage({ type: 'cmd', action: 'hide', value: 'purple' })).toBe(false);
    expect(isLiveMessage({ type: 'cmd', action: 'delete-everything' })).toBe(false);
    expect(isLiveMessage({ type: 'hello', role: 'operator', id: 'x' })).toBe(false);
  });
});

describe('direct link setup messages', () => {
  it('checks offers, answers, and candidates', () => {
    expect(isLiveMessage({ type: 'rtc-offer', from: 'd1', sdp: 'v=0' })).toBe(true);
    expect(isLiveMessage({ type: 'rtc-offer', sdp: 'v=0' })).toBe(false);
    expect(isLiveMessage({ type: 'rtc-offer', from: 'd1', sdp: 'x'.repeat(20_001) })).toBe(false);
    expect(isLiveMessage({ type: 'rtc-answer', to: 'd1', sdp: 'v=0' })).toBe(true);
    expect(isLiveMessage({ type: 'rtc-ice', from: 'd1', candidate: { candidate: 'c' } })).toBe(true);
    expect(isLiveMessage({ type: 'rtc-ice', to: 'd1', candidate: null })).toBe(true);
    expect(isLiveMessage({ type: 'rtc-ice', candidate: null })).toBe(false);
  });
});
