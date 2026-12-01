// How a screen gets its slides: the output window (tasks 1a, 1c-03) and the
// stage screen (task 2c-02) both use this.
//
// Three ways to open a screen:
// - from the operator on the same laptop (no hash): slides arrive over
//   BroadcastChannel, never the network (CLAUDE.md hard rule 1);
// - `#code=ABC123` on any other screen: slides arrive over the relay,
//   view only;
// - `#join`: asks for the code first (the page shows JoinForm).
// On another screen the last slide stays up while the connection comes
// back. A direct link to the operator (WebRTC, task 1c-05) is set up
// through the relay when it can be, so on the same Wi-Fi the slides keep
// coming if the internet drops.
//
// A `.svelte.ts` file may use runes ($state) outside a component; the
// class fields below are reactive, so pages can read them in markup.
import { openLiveChannel, type LiveChannel } from './channel';
import { newId } from './id';
import { shouldApply, type LiveMessage, type StateMessage } from './messages';
import { RelayClient, relayUrl, type RelayStatus } from './relay';
import { DeviceLink } from './p2p';
import { codeFromHash, isCode, normalizeCode } from './codes';
import { ApiClient } from '../api/client';
import { t } from '../i18n/i18n.svelte';
import { hasBackgroundImage, receiveImagePart } from '../media/backgroundImages.svelte';

const HEARTBEAT_MS = 2000;
/** A screen asks again for a missing background image at most this often (task 2d-02). */
const ASK_IMAGE_MS = 6000;

export class ScreenConnection {
  /** The last state applied, or null before the first one. */
  live = $state.raw<StateMessage | null>(null);
  /** Local window, a screen on the relay, or the code form. */
  mode = $state<'local' | 'relay' | 'join'>('local');
  /** The relay connection, on another screen. 'wrong': the code opens nothing. */
  relayStatus = $state<RelayStatus | 'wrong'>('connecting');
  /** A direct link to the operator is open. */
  direct = $state(false);
  /** The code form. */
  codeInput = $state('');
  joinProblem = $state<string | null>(null);
  checking = $state(false);

  readonly #id = newId();
  readonly #api = new ApiClient(import.meta.env.BASE_URL);
  #channel: LiveChannel | null = null;
  #relay: RelayClient | null = null;
  #link: DeviceLink | null = null;
  #everOpen = false;
  /** When this screen last asked for each missing own image. */
  #askedImage = new Map<string, number>();

  /**
   * `role`: 'display' for the projector, 'stage' for a stage screen, so the
   * operator can tell them apart (only a display means "output open").
   */
  constructor(private readonly role: 'display' | 'stage') {}

  /** Starts from the page's address (see above). Returns a cleanup function. */
  start(): () => void {
    const wanted = codeFromHash(location.hash);
    if (wanted === 'join') this.mode = 'join';
    else if (wanted) this.#startRelay(wanted);
    else this.#startLocal();

    const heartbeat = setInterval(this.#beat, HEARTBEAT_MS);
    const sayBye = () => this.#channel?.send({ type: 'bye', id: this.#id });
    window.addEventListener('pagehide', sayBye);
    document.addEventListener('visibilitychange', this.#beat);
    return () => {
      sayBye();
      clearInterval(heartbeat);
      window.removeEventListener('pagehide', sayBye);
      document.removeEventListener('visibilitychange', this.#beat);
      this.#channel?.close();
      this.#link?.close();
    };
  }

  /** The code form was sent: check the code, then connect. */
  async join(): Promise<void> {
    const code = normalizeCode(this.codeInput);
    if (!isCode(code)) {
      this.joinProblem = t('display.badCode');
      return;
    }
    this.checking = true;
    const result = await this.#api.roomExists(code);
    this.checking = false;
    if (result.ok) {
      this.joinProblem = null;
      history.replaceState(null, '', `#code=${code}`);
      this.#startRelay(code);
    } else {
      this.joinProblem = result.error === 'not_found' ? t('display.wrongCode') : t('display.offline');
    }
  }

  // Arrow functions as fields keep `this` when passed as callbacks.
  #onLive = (message: LiveMessage) => {
    if (message.type === 'state' && shouldApply(this.live, message)) {
      this.live = message;
      this.#askForImage(message);
    }
    if (message.type === 'image-part') receiveImagePart(message);
    // Answer the operator's ping at once (see operator/live.svelte.ts).
    if (message.type === 'ping') this.#beat();
    if (message.type === 'rtc-answer' || message.type === 'rtc-ice') void this.#link?.onSignal(message);
  };

  #beat = () => {
    this.#channel?.send({ type: 'heartbeat', role: this.role, id: this.#id });
    this.#link?.send({ type: 'heartbeat', role: this.role, id: this.#id });
    // Still waiting for the own background image? Ask again (throttled).
    if (this.live) this.#askForImage(this.live);
  };

  /**
   * A display on another device that shows the church's own image but does
   * not have it yet asks the operator for it (task 2d-02). The local
   * window reads it from this laptop's IndexedDB instead, and a stage
   * screen shows no background.
   */
  #askForImage(state: StateMessage) {
    const background = state.background;
    if (this.role !== 'display' || this.mode !== 'relay' || background.type !== 'custom') return;
    const id = background.value;
    if (hasBackgroundImage(id)) return;
    const last = this.#askedImage.get(id) ?? -Infinity;
    if (Date.now() - last < ASK_IMAGE_MS) return;
    this.#askedImage.set(id, Date.now());
    // Over one path: the direct link if open, else the relay.
    if (this.direct) this.#link?.send({ type: 'request-image', id });
    else this.#channel?.send({ type: 'request-image', id });
  }

  /** Announce ourselves and ask for the current slide. */
  #greet() {
    this.#channel?.send({ type: 'hello', role: this.role, id: this.#id });
    this.#channel?.send({ type: 'request-state' });
  }

  #startLocal() {
    this.#channel = openLiveChannel(this.#onLive);
    // If the operator window is open it answers at once, which is how a reload restores.
    this.#greet();
  }

  #startRelay(code: string) {
    this.mode = 'relay';
    this.relayStatus = 'connecting';
    this.#everOpen = false;
    const relay = new RelayClient(relayUrl(location.href, code), this.#onLive, (status) => {
      this.relayStatus = status;
      if (status === 'open') {
        this.#everOpen = true;
        this.#greet();
        void this.#link?.start();
      }
      // Never connected: is the code wrong, or are we offline?
      if (status === 'reconnecting' && !this.#everOpen) void this.#checkCode(code);
      if (status === 'ended') {
        this.live = null;
        this.#link?.close();
      }
    });
    this.#relay = relay;
    this.#channel = relay;
    this.#link = new DeviceLink(
      this.#id,
      (signal) => {
        if (!relay.isOpen) return false;
        relay.send(signal);
        return true;
      },
      this.#onLive,
      (open) => {
        this.direct = open;
        // Over the new link too: hello, and the slide (in case the relay is gone).
        if (open) {
          this.#link?.send({ type: 'hello', role: this.role, id: this.#id });
          this.#link?.send({ type: 'request-state' });
        }
      },
    );
  }

  async #checkCode(code: string) {
    const result = await this.#api.roomExists(code);
    if (!result.ok && result.error === 'not_found') {
      this.#relay?.close();
      this.#relay = null;
      this.#link?.close();
      this.#link = null;
      this.#channel = null;
      this.relayStatus = 'wrong';
      this.mode = 'join';
      this.codeInput = code;
      this.joinProblem = t('display.wrongCode');
    }
  }
}
