// Other screens and phones (task 1c-02): the operator's relay room.
//
// Start makes a room on the server and connects to it; the room's keys are
// kept in localStorage so a reload during a service reconnects to the same
// room, and the screens and phones already joined stay joined. Stop ends
// the room (after a confirmation in the panel, hard rule 6).
//
// Rooms live in the server's memory. If the server restarts (a deploy),
// the connection drops and the room is gone: the operator then asks for
// the same room back (same keys), and the screens and phones, which keep
// trying their code, get in again by themselves.
//
// Presenting never depends on this (hard rule 1): if the relay is down,
// the projector on this laptop keeps working over BroadcastChannel.
import type { ApiClient, RoomKeys } from '../lib/api/client';
import { RelayClient, relayUrl, type RelayStatus } from '../lib/live/relay';
import { OperatorHub } from '../lib/live/p2p';
import type { LiveController } from './live.svelte';

const STORAGE_KEY = 'webpresent.room';
/** Rooms last a day on the server; older saved keys are not tried. */
const KEYS_MAX_AGE_MS = 24 * 60 * 60 * 1000;

export type DevicesStatus = 'off' | 'starting' | 'failed' | 'tooMany' | RelayStatus;

interface Saved extends RoomKeys {
  savedAt: number;
}

function load(): Saved | null {
  try {
    const saved = JSON.parse(localStorage.getItem(STORAGE_KEY) ?? 'null') as Saved | null;
    if (saved && Date.now() - saved.savedAt < KEYS_MAX_AGE_MS) return saved;
  } catch {
    // Blocked or damaged storage: start fresh.
  }
  return null;
}

function save(keys: RoomKeys | null) {
  try {
    if (keys) localStorage.setItem(STORAGE_KEY, JSON.stringify({ ...keys, savedAt: Date.now() }));
    else localStorage.removeItem(STORAGE_KEY);
  } catch {
    // Not saved: a reload would need Start again; nothing else breaks.
  }
}

export class DevicesController {
  keys = $state.raw<RoomKeys | null>(null);
  status = $state<DevicesStatus>('off');
  #relay: RelayClient | null = null;
  #hub: OperatorHub | null = null;
  #checking = false;

  constructor(
    private readonly api: ApiClient,
    private readonly live: LiveController,
  ) {}

  /** On page load: reconnect to the room from before a reload, if any. */
  resume() {
    const saved = load();
    if (saved) this.#connect(saved);
  }

  async start() {
    if (this.keys) return;
    this.status = 'starting';
    const result = await this.api.createRoom();
    if (!result.ok) {
      this.status = result.error === 'too_many_attempts' ? 'tooMany' : 'failed';
      return;
    }
    save(result.data);
    this.#connect(result.data);
  }

  /** Ends the room for every device (the panel asks first). */
  async stop() {
    const keys = this.keys;
    this.#disconnect();
    save(null);
    this.status = 'off';
    if (keys) await this.api.endRoom(keys.operatorToken);
  }

  /** Closes this page's connection only; the room waits for a reload. */
  close() {
    this.#hub?.close();
    this.#relay?.close();
    this.#relay = null;
  }

  #connect(keys: RoomKeys) {
    this.keys = keys;
    this.status = 'connecting';
    const relay = new RelayClient(
      relayUrl(location.href, keys.operatorToken),
      (message) => this.live.fromRelay(message),
      (status) => {
        this.status = status;
        if (status === 'open') this.live.relayOpened();
        if (status === 'reconnecting') void this.#restoreIfGone(keys);
        if (status === 'ended') {
          // Expired or stopped elsewhere: forget it; Start makes a new one.
          this.#disconnect();
          save(null);
          this.status = 'ended';
        }
      },
    );
    this.#relay = relay;
    // Direct links (task 1c-05) are set up through the relay and keep
    // working on the same Wi-Fi if the internet drops.
    const hub = new OperatorHub(
      (signal) => relay.send(signal),
      (message, role) => this.live.fromDirect(message, role),
      (count) => (this.live.directCount = count),
    );
    this.#hub = hub;
    this.live.attachRelay(relay, hub);
  }

  /** Lost: if the server no longer knows the room, ask for it back. */
  async #restoreIfGone(keys: RoomKeys) {
    if (this.#checking) return;
    this.#checking = true;
    try {
      const found = await this.api.roomExists(keys.operatorToken);
      if (found.ok || found.error !== 'not_found' || this.keys !== keys) return;
      const restored = await this.api.createRoom(keys);
      // Taken by someone else (very unlikely): this room is over.
      if (!restored.ok && restored.error === 'conflict') {
        this.#disconnect();
        save(null);
        this.status = 'ended';
      }
      // Restored: connect now rather than after the relay's pause. Keys
      // saved by an older app get their follow code (task 2d-03) here.
      if (restored.ok) {
        if (restored.data.followCode && restored.data.followCode !== keys.followCode) {
          this.keys = restored.data;
          save(restored.data);
        }
        this.#relay?.retryNow();
      }
    } finally {
      this.#checking = false;
    }
  }

  #disconnect() {
    this.live.attachRelay(null);
    this.#hub?.close();
    this.#hub = null;
    this.#relay?.close();
    this.#relay = null;
    this.keys = null;
  }
}
