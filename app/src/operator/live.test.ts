import { describe, expect, it, vi } from 'vitest';
import type { StateMessage } from '../lib/live/messages';
import { LiveController, liveStatus } from './live.svelte';

describe('liveStatus', () => {
  it('says not presenting whenever no output is connected', () => {
    expect(liveStatus(false, 'none', true)).toBe('notPresenting');
    expect(liveStatus(false, 'black', true)).toBe('notPresenting');
  });

  it('follows the hide state when an output is connected', () => {
    expect(liveStatus(true, 'none', true)).toBe('textShowing');
    expect(liveStatus(true, 'clear', true)).toBe('textCleared');
    expect(liveStatus(true, 'black', true)).toBe('black');
  });

  it('never says text is showing when no slide has been chosen', () => {
    expect(liveStatus(true, 'none', false)).toBe('noSlide');
    expect(liveStatus(true, 'black', false)).toBe('black');
  });
});

describe('LiveController state messages', () => {
  // Node has BroadcastChannel too, so this listens like an output window would.
  async function lastState(act: (live: LiveController) => void): Promise<StateMessage> {
    const received: StateMessage[] = [];
    const listener = new BroadcastChannel('webpresent-live');
    listener.onmessage = (event: MessageEvent) => {
      if (event.data?.type === 'state') received.push(event.data as StateMessage);
    };
    const live = new LiveController();
    act(live);
    await vi.waitFor(() => expect(received.length).toBeGreaterThan(0));
    await new Promise((r) => setTimeout(r, 20)); // let the last message arrive
    listener.close();
    return received[received.length - 1] as StateMessage;
  }

  it('sends background, text size, and message with the slide', async () => {
    const state = await lastState((live) => {
      live.show('k', [{ lines: ['एक'], roman: ['Ek'] }], 0);
      live.setLook({ type: 'image', value: 'backgrounds/dawn.svg' }, 1.2);
      live.setMessage('  Notice  ');
    });
    expect(state.slide).toEqual({ kind: 'song', lines: ['एक'], roman: ['Ek'], reference: null });
    expect(state.background).toEqual({ type: 'image', value: 'backgrounds/dawn.svg' });
    expect(state.textScale).toBe(1.2);
    expect(state.message).toBe('Notice');
  });

  it('sends Bible slides with their kind and reference, and clears an empty message', async () => {
    const state = await lastState((live) => {
      live.show('k', [{ kind: 'bible', lines: ['पद'], roman: null, reference: 'यूहन्ना ३:१६' }], 0);
      live.setMessage('x');
      live.setMessage('   ');
    });
    expect(state.slide).toEqual({ kind: 'bible', lines: ['पद'], roman: null, reference: 'यूहन्ना ३:१६' });
    expect(state.message).toBeNull();
  });
});

describe('LiveController.restore', () => {
  it('puts back the slide, hide state, and message in one send', async () => {
    const received: StateMessage[] = [];
    const listener = new BroadcastChannel('webpresent-live');
    listener.onmessage = (event: MessageEvent) => {
      if (event.data?.type === 'state') received.push(event.data as StateMessage);
    };
    const live = new LiveController();
    const slides = [{ lines: ['एक'], roman: null }, { lines: ['दुई'], roman: null }];
    live.restore('item:i2', slides, 1, 'black', 'Notice');
    await vi.waitFor(() => expect(received.length).toBe(1));
    listener.close();
    expect(received[0]).toMatchObject({ hide: 'black', message: 'Notice', slide: { lines: ['दुई'] } });
    expect(live.itemKey).toBe('item:i2');
    expect(live.index).toBe(1);
  });
});
