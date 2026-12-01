// The operator's live state: which slide is showing, whether text is
// hidden, and whether an output window is connected. Every change is sent
// at once over BroadcastChannel (no network, CLAUDE.md hard rule 1), and,
// while other devices are connected (task 1c-02), over the relay too. The
// relay is extra: nothing waits for it.
//
// A class with $state fields: Svelte makes each field reactive, so any
// component reading `live.index` re-renders when it changes.
import { untrack } from 'svelte';
import { openLiveChannel, type LiveChannel } from '../lib/live/channel';
import { jumpTarget, matchName } from './jump';
import { newId } from '../lib/live/id';
import {
  forOtherDevices,
  type Background,
  type CmdMessage,
  type FollowMessage,
  type Hide,
  type LiveMessage,
  type Role,
  type StateMessage,
} from '../lib/live/messages';
import type { ChordAt } from '../lib/lyrics/chordPieces';
import { timerValue, type TimerState } from '../lib/live/timer';
import { splitImage } from '../lib/live/imageParts';
import { imageBase64 } from '../lib/media/images';

/** One image is sent at most this often, however many screens ask at once (task 2d-02). */
const IMAGE_RESEND_MS = 5000;

/** The relay as the live controller uses it (lib/live/relay.ts). */
export interface RelayLink {
  send(message: LiveMessage): void;
}

/** Direct links to devices (lib/live/p2p.ts, task 1c-05). */
export interface DirectLinks {
  broadcast(message: LiveMessage): void;
  onSignal(message: Extract<LiveMessage, { type: 'rtc-offer' | 'rtc-answer' | 'rtc-ice' }>): Promise<void>;
}

/** A display counts as connected while its last heartbeat is this recent. */
const DISPLAY_TIMEOUT_MS = 5000;
/** How often the operator asks displays to answer with a heartbeat. */
const PING_MS = 2000;

/**
 * What the live controller needs from a slide. Lyrics slides and Bible
 * slides both fit: TypeScript checks shapes, not names, so any object
 * with these fields is accepted.
 */
export interface LiveSlide {
  lines: string[];
  roman: string[] | null;
  kind?: 'bible';
  /** Bible reference shown under the verse, or null. */
  reference?: string | null;
  /** Lyrics slides only: the chords, moved for the service (task 2c-01), for stage screens. */
  chords?: ChordAt[][] | null;
  /** Lyrics slides only: where the slide is in the song (for remotes' jumps). */
  sectionName?: string;
  sectionLabel?: string | null;
  indexInSection?: number;
  orderIndex?: number;
}

/** Pure: the item's sections, each with its first slide, for remotes (task 1c-04). */
export function sectionsOf(slides: LiveSlide[]): { name: string; label: string | null; start: number }[] {
  const seen = new Set<string>();
  const sections: { name: string; label: string | null; start: number }[] = [];
  slides.forEach((slide, index) => {
    if (slide.sectionName === undefined || seen.has(slide.sectionName)) return;
    seen.add(slide.sectionName);
    sections.push({ name: slide.sectionName, label: slide.sectionLabel ?? null, start: index });
  });
  return sections;
}

export type LiveStatus = 'notPresenting' | 'textShowing' | 'textCleared' | 'black' | 'noSlide';

/** Pure: what the status label says. Exported for tests. */
export function liveStatus(connected: boolean, hide: Hide, hasSlide: boolean): LiveStatus {
  if (!connected) return 'notPresenting';
  if (hide === 'black') return 'black';
  if (hide === 'clear') return 'textCleared';
  return hasSlide ? 'textShowing' : 'noSlide';
}

export class LiveController {
  /**
   * Which item is on screen. The middle panel may show a different item;
   * opening it does not change the screen until a tile is clicked.
   */
  itemKey = $state<string | null>(null);
  // $state.raw: slides are replaced whole, never edited in place, and must
  // stay plain objects so postMessage can copy them.
  slides = $state.raw<LiveSlide[]>([]);
  index = $state(0);
  hide = $state<Hide>('none');
  /** The last state sent. The live preview renders exactly this. */
  sent = $state.raw<StateMessage | null>(null);
  /** Service background and text size nudge, from the list settings. */
  background = $state.raw<Background>({ type: 'color', value: '#16233f' });
  textScale = $state(1);
  /** A short notice shown over the slide until removed, or null. */
  message = $state<string | null>(null);
  /** A message to the stage screens only (task 2c-02), or null. */
  stageMessage = $state<string | null>(null);
  /**
   * The service timer (task 2c-03), or null. `ms` is its value at
   * `since` (Date.now() on this laptop); while running it moves on from there.
   */
  timer = $state.raw<(TimerState & { since: number }) | null>(null);
  /** The title of what is on screen, for phone remotes (set by the page). */
  title = $state<string | null>(null);

  /**
   * Called when Next is pressed on the last slide. The page uses it to
   * move on to the next item in the service list.
   */
  onEnd: (() => void) | null = null;

  /** Display id → time of its last hello or heartbeat. */
  displays = $state<Record<string, number>>({});
  /**
   * Stage screens on this laptop (task 2c-02): id → last heartbeat. Kept
   * apart from `displays`, so a stage window alone never reads as
   * "output open" (hard rule 7).
   */
  stages = $state<Record<string, number>>({});
  now = $state(Date.now());

  connected = $derived(Object.values(this.displays).some((seen) => this.now - seen < DISPLAY_TIMEOUT_MS));
  /**
   * An output has been connected at some point since this page loaded.
   * Not connected now but connected before means it closed mid-service,
   * which the live panel shows as a warning.
   */
  everConnected = $state(false);

  /** Devices on the relay (task 1c-02): id → role and last hello or heartbeat. */
  devices = $state<Record<string, { role: Role; seen: number }>>({});
  /** Displays and remotes heard from recently. */
  deviceCounts = $derived.by(() => {
    const counts = { display: 0, remote: 0, stage: 0 };
    for (const device of Object.values(this.devices)) {
      if (this.now - device.seen < DISPLAY_TIMEOUT_MS) counts[device.role] += 1;
    }
    return counts;
  });
  /** A stage screen is open, here or on the relay: the stage message is worth offering. */
  stageConnected = $derived(
    Object.values(this.stages).some((seen) => this.now - seen < DISPLAY_TIMEOUT_MS) || this.deviceCounts.stage > 0,
  );
  /** Phones following along (task 2d-03), as the relay last said. */
  followers = $state(0);
  /** The follow-along QR code shown on the screens (task 2d-03), or null. */
  followQr = $state.raw<{ link: string; code: string } | null>(null);
  /** The last follow message sent, as text: an unchanged one is not sent again. */
  #lastFollow = '';
  /** When each own background image was last sent to other devices (task 2d-02). */
  #imageSentAt = new Map<string, number>();
  /** Reads an own image as base64; tests replace it. */
  readImage: (id: string) => Promise<string | null> = imageBase64;
  /** A remote's command (task 1c-04); set by the page. */
  onCommand: ((command: CmdMessage) => void) | null = null;
  #relay: RelayLink | null = null;
  #direct: DirectLinks | null = null;
  /** How many devices have a direct link open (task 1c-05). */
  directCount = $state(0);
  closedMidService = $derived(this.everConnected && !this.connected);
  status = $derived(liveStatus(this.connected, this.hide, this.slides.length > 0));

  // A new session on every load, so displays accept our states even though
  // seq starts again from 1 (docs/DATA_SHAPES.md section 6).
  #session = newId();
  #seq = 0;
  #channel: LiveChannel;

  constructor() {
    this.#channel = openLiveChannel((message) => {
      switch (message.type) {
        case 'request-state':
          if (this.sent) this.#channel.send(this.sent);
          break;
        case 'hello':
        case 'heartbeat':
          this.now = Date.now();
          if (message.role === 'stage') {
            this.stages[message.id] = Date.now();
            break;
          }
          this.displays[message.id] = Date.now();
          this.everConnected = true;
          break;
        case 'bye':
          delete this.displays[message.id];
          delete this.stages[message.id];
          break;
      }
    });
  }

  /**
   * Announce this operator session and start the presence clock.
   * Sending the (empty) state at once makes any output window that is
   * still open from before a reload drop its old slide and match us.
   * Returns a cleanup function.
   */
  start(): () => void {
    this.#send();
    const clock = setInterval(() => (this.now = Date.now()), 1000);
    // Displays answer a ping at once. Their own heartbeat timer can be
    // slowed to once a minute by the browser when their window is hidden
    // or covered, but message events still arrive promptly.
    const ping = setInterval(() => {
      this.#channel.send({ type: 'ping' });
      this.#relay?.send({ type: 'ping' });
      this.#direct?.broadcast({ type: 'ping' });
    }, PING_MS);
    this.#channel.send({ type: 'ping' });
    return () => {
      clearInterval(clock);
      clearInterval(ping);
      this.#channel.close();
    };
  }

  /**
   * The slides of an item were rebuilt (for example, lines per slide
   * changed). If that item is on screen, update the screen in place.
   */
  updateSlides(itemKey: string, slides: LiveSlide[]) {
    // untrack: when called from an $effect, reading state here must not
    // make that effect re-run on every slide change.
    untrack(() => {
      if (itemKey !== this.itemKey) return;
      this.slides = slides;
      this.index = clamp(this.index, slides.length);
      this.#send();
    });
  }

  /**
   * Put a slide of an item on screen. By default this lifts Clear and
   * Black: clicking a tile or a chip means "show this". Moving on with
   * Next passes `reveal = false`, so Clear or Black stays on.
   */
  show(itemKey: string, slides: LiveSlide[], index: number, reveal = true) {
    this.itemKey = itemKey;
    this.slides = slides;
    this.index = clamp(index, slides.length);
    if (reveal) this.hide = 'none';
    this.#send();
  }

  /**
   * Put back what was on screen before a reload or crash (task 1a-11):
   * the same slide, the same Clear or Black, the same message, in one send.
   */
  restore(itemKey: string, slides: LiveSlide[], index: number, hide: Hide, message: string | null) {
    this.itemKey = itemKey;
    this.slides = slides;
    this.index = clamp(index, slides.length);
    this.hide = hide;
    this.message = message;
    this.#send();
  }

  /** True when `itemKey`'s slide `index` is the one on screen. */
  isLive(itemKey: string | null, index: number): boolean {
    return itemKey !== null && itemKey === this.itemKey && index === this.index;
  }

  /** Move without changing Clear or Black, so a stray key cannot reveal text. */
  goto(index: number) {
    const target = clamp(index, this.slides.length);
    if (target === this.index) return;
    this.index = target;
    this.#send();
  }

  next() {
    if (this.index >= this.slides.length - 1 && this.onEnd) this.onEnd();
    else this.goto(this.index + 1);
  }

  back() {
    this.goto(this.index - 1);
  }

  /**
   * Background and text size for the whole service. Sends only when
   * something changed, so calling it from an effect is cheap.
   */
  setLook(background: Background, textScale: number) {
    untrack(() => {
      const same =
        this.background.type === background.type &&
        this.background.value === background.value &&
        this.textScale === textScale;
      if (same) return;
      this.background = { ...background };
      this.textScale = textScale;
      this.#send();
      // Screens elsewhere get the church's own image now, before they ask (task 2d-02).
      if (background.type === 'custom') void this.sendImage(background.value);
    });
  }

  /** Show a notice over the slide, or remove it with null. */
  setMessage(text: string | null) {
    const trimmed = text?.trim() ?? '';
    this.message = trimmed === '' ? null : trimmed;
    this.#send();
  }

  /** A message to the stage screens only (task 2c-02), or null to remove it. */
  setStageMessage(text: string | null) {
    const trimmed = text?.trim() ?? '';
    this.stageMessage = trimmed === '' ? null : trimmed;
    this.#send();
  }

  /** Start a countdown of `minutes` (task 2c-03). */
  startCountdown(minutes: number) {
    const ms = Math.round(Math.max(0, Math.min(minutes, 600)) * 60_000);
    this.timer = { mode: 'down', running: true, ms, onScreen: this.timer?.onScreen ?? false, since: Date.now() };
    this.#send();
  }

  /** Start counting up from zero (task 2c-03). */
  startCountUp() {
    this.timer = { mode: 'up', running: true, ms: 0, onScreen: this.timer?.onScreen ?? false, since: Date.now() };
    this.#send();
  }

  /** Pause or carry on, keeping the time reached. */
  toggleTimer() {
    const timer = this.timer;
    if (!timer) return;
    const now = Date.now();
    this.timer = { ...timer, ms: timerValue(timer, now - timer.since), running: !timer.running, since: now };
    this.#send();
  }

  /** Show the timer on the main screen too, or only on stage screens. */
  setTimerOnScreen(onScreen: boolean) {
    if (!this.timer || this.timer.onScreen === onScreen) return;
    this.timer = { ...this.timer, onScreen };
    this.#send();
  }

  /** Stop and remove the timer from every screen. */
  stopTimer() {
    this.timer = null;
    this.#send();
  }

  /** The page tells us the on-screen item's title; remotes show it. */
  setTitle(title: string | null) {
    if (title === this.title) return;
    this.title = title;
    this.#send();
  }

  /** A remote sets Clear, Black, or neither exactly (task 1c-04). */
  setHide(value: Hide) {
    if (value === this.hide) return;
    this.hide = value;
    this.#send();
  }

  /**
   * A remote's section chip: the same rule as the operator's chips
   * (jump.ts), and like a chip it shows the slide (lifts Clear and Black).
   */
  jump(section: string) {
    if (this.itemKey === null) return;
    const positions = this.slides.map((s) => ({
      sectionName: s.sectionName ?? '',
      indexInSection: s.indexInSection ?? 0,
      orderIndex: s.orderIndex ?? 0,
    }));
    const target = jumpTarget(positions, this.index, matchName(section));
    if (target !== null) this.show(this.itemKey, this.slides, target);
  }

  /** Clear and Black are toggles; turning one on turns the other off. */
  toggleHide(value: 'clear' | 'black') {
    this.hide = this.hide === value ? 'none' : value;
    this.#send();
  }

  #send() {
    const slide = this.slides[this.index];
    const next = this.slides[this.index + 1];
    this.#seq += 1;
    const message: StateMessage = {
      type: 'state',
      session: this.#session,
      seq: this.#seq,
      hide: this.hide,
      slide: slide
        ? {
            kind: slide.kind === 'bible' ? 'bible' : 'song',
            lines: slide.lines,
            roman: slide.roman,
            reference: slide.reference ?? null,
            // Only when the slide has chords, so other messages stay as they were.
            chords: slide.chords ?? undefined,
          }
        : { kind: 'empty', lines: [], roman: null, reference: null },
      next: next ? { lines: next.lines, chords: next.chords ?? undefined } : null,
      background: this.background,
      textScale: this.textScale,
      message: this.message,
      title: this.title,
      position: slide ? { index: this.index, count: this.slides.length } : null,
      sections: sectionsOf(this.slides),
      stageMessage: this.stageMessage,
      timer: this.#timerNow(),
      followQr: this.followQr,
    };
    this.sent = message;
    this.#channel.send(message);
    // Other devices never get this laptop's video background (task 2d-01).
    const elsewhere = forOtherDevices(message);
    this.#relay?.send(elsewhere);
    this.#direct?.broadcast(elsewhere);
    this.#sendFollow(message);
  }

  /** The timer as it stands now, for sending: screens count on from when it arrives. */
  #timerNow(): TimerState | null {
    const timer = this.timer;
    if (!timer) return null;
    return { mode: timer.mode, running: timer.running, ms: timerValue(timer, Date.now() - timer.since), onScreen: timer.onScreen };
  }

  /**
   * The words for the congregation's phones (task 2d-03), through the relay
   * only, and only when what a phone shows changed: a timer tick or a
   * background change sends nothing to hundreds of phones.
   */
  #sendFollow(state: StateMessage) {
    if (!this.#relay) return;
    const follow: FollowMessage = {
      type: 'follow',
      hide: state.hide,
      title: state.title ?? null,
      slide: state.slide.kind === 'empty'
        ? { kind: 'empty', lines: [], roman: null, reference: null }
        : { kind: state.slide.kind, lines: state.slide.lines, roman: state.slide.roman, reference: state.slide.reference },
    };
    const text = JSON.stringify(follow);
    if (text === this.#lastFollow) return;
    this.#lastFollow = text;
    this.#relay.send(follow);
  }

  /** Show the follow-along QR code on every screen (task 2d-03), or null to take it off. */
  setFollowQr(qr: { link: string; code: string } | null) {
    this.followQr = qr;
    this.#send();
  }

  /**
   * Sends one of the church's own images, in pieces, to screens on other
   * devices (task 2d-02). At most once every few seconds per image, so
   * twenty screens asking together cost one send.
   */
  async sendImage(id: string): Promise<void> {
    if (!this.#relay && !this.#direct) return;
    const last = this.#imageSentAt.get(id) ?? -Infinity;
    if (Date.now() - last < IMAGE_RESEND_MS) return;
    this.#imageSentAt.set(id, Date.now());
    const base64 = await this.readImage(id);
    if (!base64) return;
    for (const part of splitImage(id, base64)) {
      this.#relay?.send(part);
      this.#direct?.broadcast(part);
    }
  }

  /** Connect or disconnect the relay, and the direct links that go with it. */
  attachRelay(relay: RelayLink | null, direct: DirectLinks | null = null) {
    this.#relay = relay;
    this.#direct = direct;
    if (!relay) {
      this.devices = {};
      this.directCount = 0;
      this.followers = 0;
      this.#lastFollow = '';
    }
  }

  /** The relay (re)connected: devices get the current state at once. */
  relayOpened() {
    // The relay may have restarted and lost the phones' words: send them again.
    this.#lastFollow = '';
    if (this.sent) this.#sendFollow(this.sent);
    if (this.sent) this.#relay?.send(forOtherDevices(this.sent));
    this.#relay?.send({ type: 'ping' });
  }

  /** A message from a device on the relay. */
  fromRelay(message: LiveMessage) {
    switch (message.type) {
      case 'request-state':
        if (this.sent) this.#relay?.send(forOtherDevices(this.sent));
        break;
      case 'hello':
      case 'heartbeat':
        this.devices[message.id] = { role: message.role, seen: Date.now() };
        this.now = Date.now();
        break;
      case 'bye':
        delete this.devices[message.id];
        break;
      case 'cmd':
        this.onCommand?.(message);
        break;
      case 'followers':
        this.followers = message.count;
        break;
      case 'request-image':
        void this.sendImage(message.id);
        break;
      case 'rtc-offer':
      case 'rtc-ice':
        void this.#direct?.onSignal(message);
        break;
    }
  }

  /**
   * A message over a direct link. `role` is what the relay said the device
   * is when the link was made, so a display cannot send commands this way.
   */
  fromDirect(message: LiveMessage, role: Role) {
    switch (message.type) {
      case 'request-state':
        if (this.sent) this.#direct?.broadcast(forOtherDevices(this.sent));
        break;
      case 'hello':
      case 'heartbeat':
        // A screen may say it is a stage screen; it is still view-only.
        this.devices[message.id] = {
          role: role === 'display' && message.role === 'stage' ? 'stage' : role,
          seen: Date.now(),
        };
        this.now = Date.now();
        break;
      case 'bye':
        delete this.devices[message.id];
        break;
      case 'cmd':
        if (role === 'remote') this.onCommand?.(message);
        break;
      case 'request-image':
        void this.sendImage(message.id);
        break;
    }
  }
}

function clamp(index: number, length: number): number {
  return Math.min(Math.max(index, 0), Math.max(length - 1, 0));
}
