// The live relay client (task 1c-02): one WebSocket to the server's room,
// reconnecting by itself. Used by the operator next to BroadcastChannel,
// and by remote displays and phones (tasks 1c-03 and 1c-04).
//
// The relay is never needed to present (CLAUDE.md hard rule 1): sending
// while it is down simply does nothing; local outputs keep working.
import { isLiveMessage, type LiveMessage } from './messages';

export type RelayStatus =
  /** First connection attempt. */
  | 'connecting'
  | 'open'
  /** Lost; trying again with a growing pause. */
  | 'reconnecting'
  /** The room ended (the operator stopped, or it expired). No more tries. */
  | 'ended'
  /** Another operator window took over this room. No more tries. */
  | 'replaced';

/** Close codes the server uses (server/src/relay.rs). */
export const CLOSE_ENDED = 4000;
export const CLOSE_REPLACED = 4001;
/** Pauses between tries: 1 s, 2 s, 3 s, then every 5 s. */
export const RETRY_MS = [1000, 2000, 3000, 5000];

/** The parts of WebSocket used here, so tests can pass a fake. */
export interface SocketLike {
  readyState: number;
  onopen: ((event: Event) => void) | null;
  onmessage: ((event: MessageEvent) => void) | null;
  onclose: ((event: CloseEvent) => void) | null;
  onerror: ((event: Event) => void) | null;
  send(data: string): void;
  close(code?: number, reason?: string): void;
}

export type SocketFactory = (url: string) => SocketLike;

const OPEN = 1;

/** `ws://` or `wss://` address of a room key, next to the app's page. */
export function relayUrl(pageUrl: string, key: string): string {
  const url = new URL(`ws/session/${encodeURIComponent(key)}`, new URL('./', pageUrl));
  url.protocol = url.protocol === 'https:' ? 'wss:' : 'ws:';
  url.hash = '';
  url.search = '';
  return url.toString();
}

export class RelayClient {
  status: RelayStatus = 'connecting';
  #socket: SocketLike | null = null;
  #tries = 0;
  #timer: ReturnType<typeof setTimeout> | null = null;
  #stopped = false;

  constructor(
    private readonly url: string,
    private readonly onMessage: (message: LiveMessage) => void,
    private readonly onStatus: (status: RelayStatus) => void = () => {},
    private readonly makeSocket: SocketFactory = (u) => new WebSocket(u),
  ) {
    this.#connect();
  }

  get isOpen(): boolean {
    return this.#socket?.readyState === OPEN;
  }

  /** Sends if connected; otherwise drops it (the next state replaces it). */
  send(message: LiveMessage): void {
    if (this.isOpen) this.#socket?.send(JSON.stringify(message));
  }

  /** Waiting between tries: try now instead (the room was just restored). */
  retryNow(): void {
    if (this.#stopped || this.#socket || !this.#timer) return;
    clearTimeout(this.#timer);
    this.#timer = null;
    this.#connect();
  }

  /** Stops for good (Stop sharing, or the page closing). */
  close(): void {
    this.#stopped = true;
    if (this.#timer) clearTimeout(this.#timer);
    this.#socket?.close(1000, 'bye');
    this.#socket = null;
  }

  #setStatus(status: RelayStatus) {
    this.status = status;
    this.onStatus(status);
  }

  #connect() {
    if (this.#stopped) return;
    let socket: SocketLike;
    try {
      socket = this.makeSocket(this.url);
    } catch {
      this.#retry();
      return;
    }
    this.#socket = socket;
    socket.onopen = () => {
      this.#tries = 0;
      this.#setStatus('open');
    };
    socket.onmessage = (event) => {
      if (typeof event.data !== 'string') return;
      let data: unknown;
      try {
        data = JSON.parse(event.data);
      } catch {
        return;
      }
      if (isLiveMessage(data)) this.onMessage(data);
    };
    socket.onclose = (event) => {
      if (this.#socket !== socket || this.#stopped) return;
      this.#socket = null;
      if (event.code === CLOSE_ENDED) this.#end('ended');
      else if (event.code === CLOSE_REPLACED) this.#end('replaced');
      else this.#retry();
    };
    // An error is always followed by a close, which decides what to do.
    socket.onerror = () => {};
  }

  #end(status: 'ended' | 'replaced') {
    this.#stopped = true;
    this.#setStatus(status);
  }

  #retry() {
    if (this.#stopped) return;
    this.#setStatus('reconnecting');
    const wait = RETRY_MS[Math.min(this.#tries, RETRY_MS.length - 1)] ?? 8000;
    this.#tries += 1;
    this.#timer = setTimeout(() => {
      this.#timer = null;
      this.#connect();
    }, wait);
  }
}
