// Live messages, as described in docs/DATA_SHAPES.md section 6.
// The same shapes will travel over BroadcastChannel, the relay, and WebRTC.

import type { ChordAt } from '../lyrics/chordPieces';
import type { TimerState } from './timer';
import { isImagePart, type ImagePart } from './imageParts';

export type Hide = 'none' | 'clear' | 'black';
/**
 * What a device is. A stage screen (task 2c-02) joins with the screen
 * code like a display, so the relay sees it as a display; it says
 * 'stage' itself so the operator does not count it as the projector.
 */
export type Role = 'display' | 'remote' | 'stage';

export interface SlideContent {
  kind: 'song' | 'bible' | 'empty';
  lines: string[];
  /** One romanized line per entry in `lines`, or null. */
  roman: string[] | null;
  reference: string | null;
  /** The slide's chords, one list per line, moved for the service (task 2c-01). Only stage screens show them. */
  chords?: ChordAt[][] | null;
}

export interface Background {
  /**
   * 'video' (task 2d-01): `value` is a stored video's id (lib/media/videos.ts).
   * Only the output window on the operator's laptop plays it; other screens get black.
   * 'custom' (task 2d-02): `value` is the church's own image's id (lib/media/images.ts);
   * screens on other devices ask for it once (`request-image`) and get it in pieces.
   */
  type: 'color' | 'image' | 'video' | 'custom';
  value: string;
}

/** Black, what screens elsewhere show instead of a video on this laptop. */
const REMOTE_VIDEO_STANDIN: Background = { type: 'color', value: '#000000' };

/**
 * The state as sent to screens on other devices (relay and direct links):
 * a video background stays on this laptop (task 2d-01), so they get black.
 */
export function forOtherDevices(state: StateMessage): StateMessage {
  return state.background.type === 'video' ? { ...state, background: REMOTE_VIDEO_STANDIN } : state;
}

export interface StateMessage {
  type: 'state';
  session: string;
  seq: number;
  hide: Hide;
  slide: SlideContent;
  next: { lines: string[]; chords?: ChordAt[][] | null } | null;
  background: Background;
  textScale: number;
  message: string | null;
  /** For phone remotes (task 1c-04); displays ignore these. */
  title?: string | null;
  /** The slide on screen in its item: 0-based index, and how many. */
  position?: { index: number; count: number } | null;
  /** The item's sections, each with the index of its first slide. */
  sections?: { name: string; label: string | null; start: number }[];
  /** A message to the stage screens only (task 2c-02); the projector never shows it. */
  stageMessage?: string | null;
  /** The service timer (task 2c-03) as it stood when sent, or null. Stage screens always show it; displays when `onScreen`. */
  timer?: TimerState | null;
  /**
   * The follow-along link (task 2d-03) while the operator shows its QR code
   * on the screens, or null. Displays draw the code over the slide.
   */
  followQr?: { link: string; code: string } | null;
}

/**
 * What the congregation's phones get (task 2d-03): the words on screen
 * and little else, through the relay only. No chords, stage message,
 * timer, or background.
 */
export interface FollowMessage {
  type: 'follow';
  hide: Hide;
  title: string | null;
  slide: { kind: 'song' | 'bible' | 'empty'; lines: string[]; roman: string[] | null; reference: string | null };
}

/** The relay tells the operator how many phones follow along (task 2d-03). */
export interface FollowersMessage {
  type: 'followers';
  count: number;
}

/** A remote's command (task 1c-04). The relay drops these from displays. */
export type CmdMessage =
  | { type: 'cmd'; action: 'next' | 'back' }
  | { type: 'cmd'; action: 'goto'; slideIndex: number }
  | { type: 'cmd'; action: 'jump'; section: string }
  | { type: 'cmd'; action: 'hide'; value: Hide };

/**
 * Setting up a direct WebRTC link (task 1c-05), passed through the relay.
 * A device offers; the operator answers; both send ICE candidates. The
 * relay writes the device's true `role` into each offer.
 */
export type SignalMessage =
  | { type: 'rtc-offer'; from: string; role?: Role; sdp: string }
  | { type: 'rtc-answer'; to: string; sdp: string }
  | { type: 'rtc-ice'; from?: string; to?: string; candidate: RTCIceCandidateInit | null };

export type LiveMessage =
  | StateMessage
  | CmdMessage
  | SignalMessage
  | { type: 'hello'; role: Role; id: string }
  | { type: 'heartbeat'; role: Role; id: string }
  | { type: 'bye'; id: string }
  | { type: 'request-state' }
  /** A screen lacks the church's own background image (task 2d-02); the operator sends it. */
  | { type: 'request-image'; id: string }
  | ImagePart
  | FollowMessage
  | FollowersMessage
  | { type: 'ping' };

const KNOWN_TYPES = new Set([
  'state',
  'hello',
  'heartbeat',
  'bye',
  'request-state',
  'ping',
  'cmd',
  'rtc-offer',
  'rtc-answer',
  'rtc-ice',
  'request-image',
  'image-part',
  'follow',
  'followers',
]);

const MAX_SDP = 20_000;

function isSignal(type: string, v: Record<string, unknown>): boolean {
  const id = (x: unknown) => typeof x === 'string' && x.length > 0 && x.length <= 40;
  switch (type) {
    case 'rtc-offer':
      return id(v.from) && typeof v.sdp === 'string' && v.sdp.length <= MAX_SDP;
    case 'rtc-answer':
      return id(v.to) && typeof v.sdp === 'string' && v.sdp.length <= MAX_SDP;
    default: {
      // rtc-ice: from a device (from) or to one (to); null candidate = no more.
      const c = v.candidate;
      return (id(v.from) || id(v.to)) && (c === null || (typeof c === 'object' && c !== undefined));
    }
  }
}

function isCmd(value: Record<string, unknown>): boolean {
  switch (value.action) {
    case 'next':
    case 'back':
      return true;
    case 'goto':
      return typeof value.slideIndex === 'number' && Number.isInteger(value.slideIndex) && value.slideIndex >= 0;
    case 'jump':
      return typeof value.section === 'string' && value.section.length <= 10;
    case 'hide':
      return value.value === 'none' || value.value === 'clear' || value.value === 'black';
    default:
      return false;
  }
}

/** Light runtime check so a malformed or foreign message is dropped, not crashed on. */
export function isLiveMessage(value: unknown): value is LiveMessage {
  if (typeof value !== 'object' || value === null) return false;
  const type = (value as { type?: unknown }).type;
  if (typeof type !== 'string' || !KNOWN_TYPES.has(type)) return false;
  if (type === 'cmd') return isCmd(value as Record<string, unknown>);
  if (type === 'image-part') return isImagePart(value as Record<string, unknown>);
  if (type === 'followers') {
    const count = (value as { count?: unknown }).count;
    return typeof count === 'number' && Number.isInteger(count) && count >= 0;
  }
  if (type === 'follow') {
    const v = value as Partial<FollowMessage>;
    return typeof v.slide === 'object' && v.slide !== null && Array.isArray(v.slide.lines);
  }
  if (type === 'request-image') {
    const id = (value as { id?: unknown }).id;
    return typeof id === 'string' && /^i_[0-9a-f]{1,32}$/.test(id);
  }
  if (type.startsWith('rtc-')) return isSignal(type, value as Record<string, unknown>);
  if ((type === 'hello' || type === 'heartbeat') && !['display', 'remote', 'stage'].includes((value as { role?: unknown }).role as string)) {
    return false;
  }
  if (type === 'state') {
    const v = value as Partial<StateMessage>;
    return (
      typeof v.session === 'string' &&
      typeof v.seq === 'number' &&
      typeof v.slide === 'object' &&
      v.slide !== null &&
      Array.isArray(v.slide.lines)
    );
  }
  return true;
}

/**
 * Should a display apply `incoming`, given the last state it applied?
 * Yes if it has nothing yet, if the operator started a new session
 * (it reloaded, so seq restarted), or if seq moved forward.
 */
export function shouldApply(
  last: Pick<StateMessage, 'session' | 'seq'> | null,
  incoming: Pick<StateMessage, 'session' | 'seq'>,
): boolean {
  if (last === null) return true;
  if (incoming.session !== last.session) return true;
  return incoming.seq > last.seq;
}
