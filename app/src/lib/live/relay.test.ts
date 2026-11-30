import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { CLOSE_ENDED, CLOSE_REPLACED, RelayClient, relayUrl, type RelayStatus, type SocketLike } from './relay';
import type { LiveMessage } from './messages';

class FakeSocket implements SocketLike {
  readyState = 0;
  sent: string[] = [];
  onopen: ((event: Event) => void) | null = null;
  onmessage: ((event: MessageEvent) => void) | null = null;
  onclose: ((event: CloseEvent) => void) | null = null;
  onerror: ((event: Event) => void) | null = null;
  send(data: string) {
    this.sent.push(data);
  }
  close() {
    this.readyState = 3;
  }
  open() {
    this.readyState = 1;
    this.onopen?.(new Event('open'));
  }
  receive(data: string) {
    this.onmessage?.({ data } as MessageEvent);
  }
  drop(code = 1006) {
    this.readyState = 3;
    this.onclose?.({ code } as CloseEvent);
  }
}

let sockets: FakeSocket[];
let statuses: RelayStatus[];
let received: LiveMessage[];

function client() {
  return new RelayClient(
    'ws://x/ws/session/K',
    (m) => received.push(m),
    (s) => statuses.push(s),
    () => {
      const socket = new FakeSocket();
      sockets.push(socket);
      return socket;
    },
  );
}

beforeEach(() => {
  vi.useFakeTimers();
  sockets = [];
  statuses = [];
  received = [];
});
afterEach(() => vi.useRealTimers());

describe('relay client', () => {
  it('builds the WebSocket address next to the page', () => {
    expect(relayUrl('https://example.org/app/index.html#x', 'AB CD')).toBe('wss://example.org/app/ws/session/AB%20CD');
    expect(relayUrl('http://127.0.0.1:8787/', 'K')).toBe('ws://127.0.0.1:8787/ws/session/K');
  });

  it('sends only while open and passes on live messages only', () => {
    const relay = client();
    relay.send({ type: 'ping' });
    expect(sockets[0]?.sent).toEqual([]);
    sockets[0]?.open();
    relay.send({ type: 'ping' });
    expect(sockets[0]?.sent).toEqual(['{"type":"ping"}']);
    sockets[0]?.receive('{"type":"request-state"}');
    sockets[0]?.receive('not json');
    sockets[0]?.receive('{"type":"unknown"}');
    expect(received).toEqual([{ type: 'request-state' }]);
    expect(statuses).toEqual(['open']);
  });

  it('reconnects with growing pauses, and stops when the room ends', () => {
    const relayRetry = client();
    sockets[0]?.drop();
    expect(statuses).toEqual(['reconnecting']);
    vi.advanceTimersByTime(999);
    expect(sockets.length).toBe(1);
    vi.advanceTimersByTime(1);
    expect(sockets.length).toBe(2);
    sockets[1]?.drop();
    vi.advanceTimersByTime(2000);
    expect(sockets.length).toBe(3);
    sockets[2]?.drop();
    // Restored elsewhere: try at once instead of waiting.
    relayRetry?.retryNow();
    expect(sockets.length).toBe(4);
    sockets[3]?.open();
    sockets[3]?.drop(CLOSE_ENDED);
    vi.advanceTimersByTime(60_000);
    expect(sockets.length).toBe(4);
    expect(statuses.at(-1)).toBe('ended');
  });

  it('stops when replaced or closed', () => {
    const relay = client();
    sockets[0]?.open();
    sockets[0]?.drop(CLOSE_REPLACED);
    expect(statuses.at(-1)).toBe('replaced');
    const other = client();
    other.close();
    sockets[1]?.drop();
    vi.advanceTimersByTime(60_000);
    expect(sockets.length).toBe(2);
    expect(relay.isOpen).toBe(false);
  });
});
