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
}

export type LiveMessage =
  | StateMessage
  | { type: 'hello'; role: Role; id: string }
  | { type: 'heartbeat'; role: Role; id: string }
  | { type: 'bye'; id: string }
  | { type: 'request-state' }
  | { type: 'ping' };

const KNOWN_TYPES = new Set(['state', 'hello', 'heartbeat', 'bye', 'request-state', 'ping']);

/** Light runtime check so a malformed or foreign message is dropped, not crashed on. */
export function isLiveMessage(value: unknown): value is LiveMessage {
  if (typeof value !== 'object' || value === null) return false;
  const type = (value as { type?: unknown }).type;
  if (typeof type !== 'string' || !KNOWN_TYPES.has(type)) return false;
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
