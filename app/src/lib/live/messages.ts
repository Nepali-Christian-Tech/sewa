// Live messages, as described in docs/DATA_SHAPES.md section 6.
// The same shapes will travel over BroadcastChannel, the relay, and WebRTC.

export type Hide = 'none' | 'clear' | 'black';
export type Role = 'display' | 'remote';

export interface SlideContent {
  kind: 'song' | 'bible' | 'empty';
  lines: string[];
  /** One romanized line per entry in `lines`, or null. */
  roman: string[] | null;
  reference: string | null;
}

export interface Background {
  type: 'color' | 'image';
  value: string;
}

export interface StateMessage {
  type: 'state';
  session: string;
  seq: number;
  hide: Hide;
  slide: SlideContent;
  next: { lines: string[] } | null;
  background: Background;
  textScale: number;
  message: string | null;
  /** For phone remotes (task 1c-04); displays ignore these. */
  title?: string | null;
  /** The slide on screen in its item: 0-based index, and how many. */
  position?: { index: number; count: number } | null;
  /** The item's sections, each with the index of its first slide. */
  sections?: { name: string; label: string | null; start: number }[];
}

/** A remote's command (task 1c-04). The relay drops these from displays. */
export type CmdMessage =
  | { type: 'cmd'; action: 'next' | 'back' }
  | { type: 'cmd'; action: 'goto'; slideIndex: number }
  | { type: 'cmd'; action: 'jump'; section: string }
  | { type: 'cmd'; action: 'hide'; value: Hide };

export type LiveMessage =
  | StateMessage
  | CmdMessage
  | { type: 'hello'; role: Role; id: string }
  | { type: 'heartbeat'; role: Role; id: string }
  | { type: 'bye'; id: string }
  | { type: 'request-state' }
  | { type: 'ping' };

const KNOWN_TYPES = new Set(['state', 'hello', 'heartbeat', 'bye', 'request-state', 'ping', 'cmd']);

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
  if ((type === 'hello' || type === 'heartbeat') && !['display', 'remote'].includes((value as { role?: unknown }).role as string)) {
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
