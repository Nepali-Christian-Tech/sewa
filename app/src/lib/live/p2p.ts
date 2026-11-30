// Direct links between a device and the operator (task 1c-05): a WebRTC
// data channel, set up through the relay, carrying the same live messages.
//
// Why: once connected, a direct link keeps working on the same Wi-Fi even
// if the internet (and so the relay) drops in the middle of a service.
//
// No STUN or TURN server is used: only addresses on the local network are
// offered, so nothing about the devices goes to a third party. Devices on
// different networks simply stay on the relay, which is the fallback.
//
// The device starts: it offers a channel; the operator answers. Each side
// keeps using the relay too; the operator sends states over both (devices
// drop repeats by `seq`), while a remote sends each command over exactly
// one path (direct if open, else relay) so a tap never happens twice.
import { isLiveMessage, type LiveMessage, type Role, type SignalMessage } from './messages';

const RTC_CONFIG: RTCConfiguration = { iceServers: [] };
/** A link not open this long after offering is given up and tried later. */
const CONNECT_TIMEOUT_MS = 15_000;
/** How long to wait before offering again after a link failed or closed. */
const RETRY_MS = 20_000;

type PeerFactory = (config: RTCConfiguration) => RTCPeerConnection;
const makePeer: PeerFactory = (config) => new RTCPeerConnection(config);

/** Direct links exist only where the browser has WebRTC. */
export const directLinksSupported = (): boolean => typeof RTCPeerConnection !== 'undefined';

function parse(data: unknown): LiveMessage | null {
  if (typeof data !== 'string') return null;
  try {
    const value: unknown = JSON.parse(data);
    return isLiveMessage(value) ? value : null;
  } catch {
    return null;
  }
}

/** A display's or remote's side: offers a link to the operator and keeps it up. */
export class DeviceLink {
  open = false;
  #pc: RTCPeerConnection | null = null;
  #channel: RTCDataChannel | null = null;
  #timer: ReturnType<typeof setTimeout> | null = null;
  #stopped = false;

  constructor(
    private readonly id: string,
    /** Sends a signal through the relay; false if the relay is not open. */
    private readonly signal: (message: SignalMessage) => boolean,
    private readonly onMessage: (message: LiveMessage) => void,
    private readonly onOpenChange: (open: boolean) => void,
    private readonly factory: PeerFactory = makePeer,
  ) {}

  /** Offer a link now, unless one is open or being set up. */
  async start(): Promise<void> {
    if (this.#stopped || this.#pc || !directLinksSupported()) return;
    const pc = this.factory(RTC_CONFIG);
    this.#pc = pc;
    const channel = pc.createDataChannel('live', { ordered: true });
    this.#channel = channel;
    channel.onopen = () => this.#setOpen(true);
    channel.onclose = () => this.#fail();
    channel.onmessage = (event) => {
      const message = parse(event.data);
      if (message) this.onMessage(message);
    };
    pc.onicecandidate = (event) => {
      this.signal({ type: 'rtc-ice', from: this.id, candidate: event.candidate?.toJSON() ?? null });
    };
    pc.onconnectionstatechange = () => {
      if (pc.connectionState === 'failed' || pc.connectionState === 'closed') this.#fail();
    };
    try {
      const offer = await pc.createOffer();
      await pc.setLocalDescription(offer);
      if (!this.signal({ type: 'rtc-offer', from: this.id, sdp: offer.sdp ?? '' })) return this.#fail();
    } catch {
      return this.#fail();
    }
    this.#timer = setTimeout(() => {
      if (!this.open) this.#fail();
    }, CONNECT_TIMEOUT_MS);
  }

  /** A signal from the relay; only those addressed to this device matter. */
  async onSignal(message: SignalMessage): Promise<void> {
    const pc = this.#pc;
    if (!pc || !('to' in message) || message.to !== this.id) return;
    try {
      if (message.type === 'rtc-answer') {
        await pc.setRemoteDescription({ type: 'answer', sdp: message.sdp });
      } else if (message.type === 'rtc-ice' && message.candidate) {
        await pc.addIceCandidate(message.candidate);
      }
    } catch {
      // A bad or late signal: the timeout gives up and tries again later.
    }
  }

  /** Sends directly if the link is open; returns whether it did. */
  send(message: LiveMessage): boolean {
    if (!this.open || this.#channel?.readyState !== 'open') return false;
    this.#channel.send(JSON.stringify(message));
    return true;
  }

  close(): void {
    this.#stopped = true;
    this.#teardown();
  }

  #setOpen(open: boolean) {
    if (this.open === open) return;
    this.open = open;
    this.onOpenChange(open);
  }

  #teardown() {
    if (this.#timer) clearTimeout(this.#timer);
    this.#timer = null;
    const pc = this.#pc;
    this.#pc = null;
    this.#channel = null;
    if (pc) {
      pc.onicecandidate = null;
      pc.onconnectionstatechange = null;
      pc.close();
    }
    this.#setOpen(false);
  }

  /** Lost or never made: clean up and offer again a little later. */
  #fail() {
    if (!this.#pc && !this.open) return;
    this.#teardown();
    if (!this.#stopped) this.#timer = setTimeout(() => void this.start(), RETRY_MS);
  }
}

interface Peer {
  pc: RTCPeerConnection;
  channel: RTCDataChannel | null;
  /** As written in by the relay: only a `remote` may send commands. */
  role: Role;
}

/** The operator's side: answers devices' offers and sends to every open link. */
export class OperatorHub {
  #peers = new Map<string, Peer>();

  constructor(
    private readonly signal: (message: SignalMessage) => void,
    private readonly onMessage: (message: LiveMessage, role: Role) => void,
    private readonly onCountChange: (open: number) => void = () => {},
    private readonly factory: PeerFactory = makePeer,
  ) {}

  /** How many direct links are open. */
  get openCount(): number {
    let n = 0;
    for (const peer of this.#peers.values()) if (peer.channel?.readyState === 'open') n += 1;
    return n;
  }

  async onSignal(message: SignalMessage): Promise<void> {
    if (!directLinksSupported()) return;
    if (message.type === 'rtc-offer') return this.#answer(message.from, message.role ?? 'display', message.sdp);
    if (message.type === 'rtc-ice' && message.from) {
      const peer = this.#peers.get(message.from);
      if (peer && message.candidate) await peer.pc.addIceCandidate(message.candidate).catch(() => {});
    }
  }

  async #answer(from: string, role: Role, sdp: string) {
    this.#drop(from); // a new offer replaces an old link with the same device
    const pc = this.factory(RTC_CONFIG);
    const peer: Peer = { pc, channel: null, role };
    this.#peers.set(from, peer);
    pc.ondatachannel = (event) => {
      const channel = event.channel;
      peer.channel = channel;
      channel.onopen = () => this.onCountChange(this.openCount);
      channel.onclose = () => {
        if (this.#peers.get(from) === peer) this.#drop(from);
      };
      channel.onmessage = (e) => {
        const message = parse(e.data);
        if (message) this.onMessage(message, peer.role);
      };
    };
    pc.onicecandidate = (event) => {
      this.signal({ type: 'rtc-ice', to: from, candidate: event.candidate?.toJSON() ?? null });
    };
    pc.onconnectionstatechange = () => {
      if ((pc.connectionState === 'failed' || pc.connectionState === 'closed') && this.#peers.get(from) === peer) {
        this.#drop(from);
      }
    };
    try {
      await pc.setRemoteDescription({ type: 'offer', sdp });
      const answer = await pc.createAnswer();
      await pc.setLocalDescription(answer);
      this.signal({ type: 'rtc-answer', to: from, sdp: answer.sdp ?? '' });
    } catch {
      this.#drop(from);
    }
  }

  /** Sends to every open direct link. */
  broadcast(message: LiveMessage): void {
    const text = JSON.stringify(message);
    for (const peer of this.#peers.values()) {
      if (peer.channel?.readyState === 'open') peer.channel.send(text);
    }
  }

  close(): void {
    for (const id of [...this.#peers.keys()]) this.#drop(id);
  }

  #drop(id: string) {
    const peer = this.#peers.get(id);
    if (!peer) return;
    this.#peers.delete(id);
    peer.pc.onicecandidate = null;
    peer.pc.onconnectionstatechange = null;
    peer.pc.close();
    this.onCountChange(this.openCount);
  }
}
