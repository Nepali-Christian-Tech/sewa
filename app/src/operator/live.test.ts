import { describe, expect, it, vi } from 'vitest';
import type { StateMessage } from '../lib/live/messages';
import { LiveController, liveStatus, sectionsOf } from './live.svelte';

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

describe('phone remotes (task 1c-04)', () => {
  // Invented sample lines only (CLAUDE.md hard rule 10).
  const slide = (sectionName: string, sectionLabel: string | null, indexInSection: number, orderIndex: number) => ({
    lines: [`${sectionName}-${indexInSection}`],
    roman: null,
    sectionName,
    sectionLabel,
    indexInSection,
    orderIndex,
  });
  // v1 (two slides), c1, v2, c1 again.
  const song = [slide('v1', null, 0, 0), slide('v1', null, 1, 0), slide('c1', 'कोरस', 0, 1), slide('v2', 'पद २', 0, 2), slide('c1', 'कोरस', 0, 3)];

  it('lists each section once with its first slide', () => {
    expect(sectionsOf(song)).toEqual([
      { name: 'v1', label: null, start: 0 },
      { name: 'c1', label: 'कोरस', start: 2 },
      { name: 'v2', label: 'पद २', start: 3 },
    ]);
    expect(sectionsOf([{ lines: ['x'], roman: null }])).toEqual([]);
  });

  it('jumps, sets Clear or Black exactly, and sends position and title', () => {
    const live = new LiveController();
    const relayed: StateMessage[] = [];
    live.attachRelay({ send: (m) => m.type === 'state' && relayed.push(m) });
    live.show('item:a', song, 0);
    live.setTitle('नमूना');
    live.jump('c1');
    expect(live.index).toBe(2);
    live.goto(3);
    live.jump('c1');
    expect(live.index).toBe(4); // the next chorus after verse 2
    live.setHide('black');
    expect(live.hide).toBe('black');
    live.jump('v1'); // a jump shows the slide, like a chip
    expect(live.hide).toBe('none');
    const last = relayed.at(-1);
    expect(last?.title).toBe('नमूना');
    expect(last?.position).toEqual({ index: 0, count: 5 });
    expect(last?.sections?.map((s) => s.name)).toEqual(['v1', 'c1', 'v2']);
  });
});

describe('direct links (task 1c-05)', () => {
  it('takes commands over a direct link only from a remote', () => {
    const live = new LiveController();
    const commands: string[] = [];
    live.onCommand = (c) => commands.push(c.action);
    live.fromDirect({ type: 'cmd', action: 'next' }, 'display');
    live.fromDirect({ type: 'cmd', action: 'back' }, 'remote');
    expect(commands).toEqual(['back']);
    live.fromDirect({ type: 'heartbeat', role: 'remote', id: 'p1' }, 'display');
    expect(live.devices.p1?.role).toBe('display'); // the relay's word, not the device's
  });

  it('sends states over direct links as well as the relay', () => {
    const live = new LiveController();
    const relayed: string[] = [];
    const direct: string[] = [];
    live.attachRelay(
      { send: (m) => relayed.push(m.type) },
      { broadcast: (m) => direct.push(m.type), onSignal: async () => {} },
    );
    live.show('item:a', [{ lines: ['x'], roman: null }], 0);
    expect(relayed).toContain('state');
    expect(direct).toContain('state');
  });
});

describe('stage screens (task 2c-02)', () => {
  it('sends chords, the next slide’s chords, and the stage message; the projector part is unchanged', () => {
    const live = new LiveController();
    const relayed: StateMessage[] = [];
    live.attachRelay({ send: (m) => m.type === 'state' && relayed.push(m) });
    const chords = [[{ at: 0, chord: 'G' }]];
    live.show('item:a', [{ lines: ['पहिलो'], roman: null, chords }, { lines: ['दोस्रो'], roman: null, chords: null }], 0);
    live.setStageMessage('  एक पटक फेरि  ');
    const last = relayed.at(-1);
    expect(last?.slide.chords).toEqual(chords);
    expect(last?.next).toEqual({ lines: ['दोस्रो'] });
    expect(last?.stageMessage).toBe('एक पटक फेरि');
    expect(last?.message).toBeNull();
    live.setStageMessage(null);
    expect(relayed.at(-1)?.stageMessage).toBeNull();
  });

  it('never counts a stage screen as the output being open', async () => {
    const live = new LiveController();
    const stop = live.start();
    const stage = new BroadcastChannel('webpresent-live');
    stage.postMessage({ type: 'hello', role: 'stage', id: 's1' });
    await vi.waitFor(() => expect(live.stageConnected).toBe(true));
    expect(live.connected).toBe(false);
    expect(live.status).toBe('notPresenting');
    stage.close();
    stop();
  });

  it('counts stage screens on the relay and over direct links apart from displays', () => {
    const live = new LiveController();
    live.fromRelay({ type: 'hello', role: 'stage', id: 'a' });
    live.fromDirect({ type: 'heartbeat', role: 'stage', id: 'b' }, 'display');
    live.fromDirect({ type: 'heartbeat', role: 'stage', id: 'c' }, 'remote'); // a remote stays a remote
    expect(live.deviceCounts).toEqual({ display: 0, remote: 1, stage: 2 });
    expect(live.stageConnected).toBe(true);
  });
});

describe('service timer (task 2c-03)', () => {
  it('sends the timer as it stands, pauses, shows on screen, and stops', () => {
    vi.useFakeTimers({ toFake: ['Date'] });
    try {
      const live = new LiveController();
      const relayed: StateMessage[] = [];
      live.attachRelay({ send: (m) => m.type === 'state' && relayed.push(m) });
      live.startCountdown(5);
      expect(relayed.at(-1)?.timer).toEqual({ mode: 'down', running: true, ms: 300_000, onScreen: false });
      vi.advanceTimersByTime(10_000);
      live.toggleTimer(); // pause at 4:50
      expect(relayed.at(-1)?.timer).toEqual({ mode: 'down', running: false, ms: 290_000, onScreen: false });
      vi.advanceTimersByTime(60_000);
      live.setTimerOnScreen(true);
      expect(relayed.at(-1)?.timer).toMatchObject({ running: false, ms: 290_000, onScreen: true });
      live.toggleTimer();
      vi.advanceTimersByTime(5_000);
      live.show('item:a', [{ lines: ['x'], roman: null }], 0); // any later state carries the time reached
      expect(relayed.at(-1)?.timer).toMatchObject({ running: true, ms: 285_000 });
      live.startCountUp();
      expect(relayed.at(-1)?.timer).toEqual({ mode: 'up', running: true, ms: 0, onScreen: true });
      live.stopTimer();
      expect(relayed.at(-1)?.timer).toBeNull();
    } finally {
      vi.useRealTimers();
    }
  });
});

describe('video backgrounds (task 2d-01)', () => {
  it('plays on this laptop only: other devices get black', () => {
    const live = new LiveController();
    const relayed: StateMessage[] = [];
    const direct: StateMessage[] = [];
    live.attachRelay(
      { send: (m) => m.type === 'state' && relayed.push(m) },
      { broadcast: (m) => m.type === 'state' && direct.push(m), onSignal: async () => {} },
    );
    live.setLook({ type: 'video', value: 'v_1' }, 1);
    expect(live.sent?.background).toEqual({ type: 'video', value: 'v_1' }); // the local output and preview
    expect(relayed.at(-1)?.background).toEqual({ type: 'color', value: '#000000' });
    expect(direct.at(-1)?.background).toEqual({ type: 'color', value: '#000000' });
    live.setLook({ type: 'image', value: 'backgrounds/dawn.svg' }, 1);
    expect(relayed.at(-1)?.background).toEqual({ type: 'image', value: 'backgrounds/dawn.svg' });
  });
});

describe('own background images (task 2d-02)', () => {
  it('sends the image in pieces when chosen and when asked, once per few seconds', async () => {
    const live = new LiveController();
    const parts: { id: string; index: number }[] = [];
    live.readImage = async () => 'A'.repeat(50_000);
    live.attachRelay({ send: (m) => m.type === 'image-part' && parts.push({ id: m.id, index: m.index }) });
    live.setLook({ type: 'custom', value: 'i_ab' }, 1);
    await vi.waitFor(() => expect(parts).toEqual([{ id: 'i_ab', index: 0 }, { id: 'i_ab', index: 1 }]));
    live.fromRelay({ type: 'request-image', id: 'i_ab' }); // just sent: not again
    await new Promise((r) => setTimeout(r, 10));
    expect(parts).toHaveLength(2);
    expect(live.sent?.background).toEqual({ type: 'custom', value: 'i_ab' });
  });
});

describe('follow along on phones (task 2d-03)', () => {
  it('sends phones the words only, through the relay, and only when they change', () => {
    const live = new LiveController();
    const follows: unknown[] = [];
    const direct: string[] = [];
    live.attachRelay(
      { send: (m) => m.type === 'follow' && follows.push(m) },
      { broadcast: (m) => direct.push(m.type), onSignal: async () => {} },
    );
    live.setTitle('नमूना');
    live.show('item:a', [{ lines: ['पहिलो'], roman: null, chords: [[{ at: 0, chord: 'G' }]] }], 0);
    expect(follows.at(-1)).toEqual({
      type: 'follow',
      hide: 'none',
      title: 'नमूना',
      slide: { kind: 'song', lines: ['पहिलो'], roman: null, reference: null },
    });
    const before = follows.length;
    live.startCountUp(); // the timer and the background mean nothing to a phone
    live.setStageMessage('x');
    live.setLook({ type: 'color', value: '#000000' }, 1);
    expect(follows).toHaveLength(before);
    live.toggleHide('black');
    expect(follows.at(-1)).toMatchObject({ hide: 'black' });
    expect(direct).not.toContain('follow'); // phones are on the relay only
  });

  it('keeps the count from the relay and puts the QR code on the screens', () => {
    const live = new LiveController();
    live.attachRelay({ send: () => {} });
    live.fromRelay({ type: 'followers', count: 42 });
    expect(live.followers).toBe(42);
    live.setFollowQr({ link: 'https://x/follow.html#code=ABC234', code: 'ABC 234' });
    expect(live.sent?.followQr).toEqual({ link: 'https://x/follow.html#code=ABC234', code: 'ABC 234' });
    live.attachRelay(null);
    expect(live.followers).toBe(0);
  });
});
