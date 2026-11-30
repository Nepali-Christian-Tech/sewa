<script lang="ts">
  // The output window. Shows the slide only, no interface.
  //
  // Three ways to open it:
  // - from the operator on the same laptop (no hash): slides arrive over
  //   BroadcastChannel, never the network (CLAUDE.md hard rule 1);
  // - `#code=ABC123` on any other screen (task 1c-03): slides arrive over
  //   the relay, as a view-only display;
  // - `#join`: asks for the code first.
  // On another screen the last slide stays up while the connection comes
  // back; a small note in the corner says so. A direct link to the
  // operator (WebRTC, task 1c-05) is set up through the relay when it can
  // be, so on the same Wi-Fi the slides keep coming if the internet drops.
  import { onMount } from 'svelte';
  import SlideView from '../lib/slide/SlideView.svelte';
  import { openLiveChannel, type LiveChannel } from '../lib/live/channel';
  import { newId } from '../lib/live/id';
  import { shouldApply, type LiveMessage, type StateMessage } from '../lib/live/messages';
  import { RelayClient, relayUrl, type RelayStatus } from '../lib/live/relay';
  import { DeviceLink } from '../lib/live/p2p';
  import { codeFromHash, isCode, normalizeCode } from '../lib/live/codes';
  import { keepScreenOn } from '../lib/live/wakeLock';
  import { ApiClient } from '../lib/api/client';
  import { t } from '../lib/i18n/i18n.svelte';
  import { preloadBackgrounds } from '../lib/slide/backgrounds';

  const HEARTBEAT_MS = 2000;
  const HINT_MS = 4000;
  const CURSOR_IDLE_MS = 2000;

  let live = $state<StateMessage | null>(null);
  let hintVisible = $state(true);
  let cursorHidden = $state(false);

  /** Local window, a remote screen, or the code form. */
  let mode = $state<'local' | 'relay' | 'join'>('local');
  /** The relay connection, on a remote screen. 'wrong': the code opens nothing. */
  let relayStatus = $state<RelayStatus | 'wrong'>('connecting');
  let codeInput = $state('');
  let joinProblem = $state<string | null>(null);
  let checking = $state(false);

  const api = new ApiClient(import.meta.env.BASE_URL);
  const id = newId();
  let channel: LiveChannel | null = null;
  let relay: RelayClient | null = null;
  let link: DeviceLink | null = null;
  /** A direct link to the operator is open. */
  let direct = $state(false);
  let everOpen = false;

  function onLive(message: LiveMessage) {
    if (message.type === 'state' && shouldApply(live, message)) live = message;
    // Answer the operator's ping at once (see live.svelte.ts).
    if (message.type === 'ping') beat();
    if (message.type === 'rtc-answer' || message.type === 'rtc-ice') void link?.onSignal(message);
  }

  const beat = () => {
    channel?.send({ type: 'heartbeat', role: 'display', id });
    link?.send({ type: 'heartbeat', role: 'display', id });
  };

  /** Announce ourselves and ask for the current slide. */
  function greet() {
    channel?.send({ type: 'hello', role: 'display', id });
    channel?.send({ type: 'request-state' });
  }

  function startLocal() {
    channel = openLiveChannel(onLive);
    // If the operator window is open it answers at once, which is how a reload restores.
    greet();
  }

  function startRelay(code: string) {
    mode = 'relay';
    relayStatus = 'connecting';
    everOpen = false;
    relay = new RelayClient(relayUrl(location.href, code), onLive, (status) => {
      relayStatus = status;
      if (status === 'open') {
        everOpen = true;
        greet();
        void link?.start();
      }
      // Never connected: is the code wrong, or are we offline?
      if (status === 'reconnecting' && !everOpen) void checkCode(code);
      if (status === 'ended') {
        live = null;
        link?.close();
      }
    });
    channel = relay;
    link = new DeviceLink(
      id,
      (signal) => {
        if (!relay?.isOpen) return false;
        relay.send(signal);
        return true;
      },
      onLive,
      (open) => {
        direct = open;
        // Over the new link too: hello, and the slide (in case the relay is gone).
        if (open) {
          link?.send({ type: 'hello', role: 'display', id });
          link?.send({ type: 'request-state' });
        }
      },
    );
  }

  async function checkCode(code: string) {
    const result = await api.roomExists(code);
    if (!result.ok && result.error === 'not_found') {
      relay?.close();
      relay = null;
      link?.close();
      link = null;
      channel = null;
      relayStatus = 'wrong';
      mode = 'join';
      codeInput = code;
      joinProblem = t('display.wrongCode');
    }
  }

  async function join(event: SubmitEvent) {
    event.preventDefault();
    const code = normalizeCode(codeInput);
    if (!isCode(code)) {
      joinProblem = t('display.badCode');
      return;
    }
    checking = true;
    const result = await api.roomExists(code);
    checking = false;
    if (result.ok) {
      joinProblem = null;
      history.replaceState(null, '', `#code=${code}`);
      startRelay(code);
    } else {
      joinProblem = result.error === 'not_found' ? t('display.wrongCode') : t('display.offline');
    }
  }

  onMount(() => {
    document.title = t('output.title');
    // Built-in images load now, so a background change shows at once.
    preloadBackgrounds();
    const stopWake = keepScreenOn();

    const wanted = codeFromHash(location.hash);
    if (wanted === 'join') mode = 'join';
    else if (wanted) startRelay(wanted);
    else startLocal();

    const heartbeat = setInterval(beat, HEARTBEAT_MS);
    const sayBye = () => channel?.send({ type: 'bye', id });
    window.addEventListener('pagehide', sayBye);
    document.addEventListener('visibilitychange', beat);

    const hintTimer = setTimeout(() => (hintVisible = false), HINT_MS);
    onPointerMove(); // start the idle timer even if the mouse never moves

    return () => {
      sayBye();
      stopWake();
      clearInterval(heartbeat);
      clearTimeout(hintTimer);
      window.removeEventListener('pagehide', sayBye);
      document.removeEventListener('visibilitychange', beat);
      channel?.close();
      link?.close();
    };
  });

  function toggleFullscreen() {
    if (document.fullscreenElement) {
      void document.exitFullscreen();
    } else {
      // Can be refused (no user gesture, or a browser that blocks it).
      document.documentElement.requestFullscreen().catch(() => {});
    }
  }

  function onKeydown(event: KeyboardEvent) {
    if (mode === 'join') return; // typing a code
    // F on a keyboard, OK (Enter) on a TV remote.
    if (event.key === 'f' || event.key === 'F' || event.key === 'Enter') {
      event.preventDefault();
      toggleFullscreen();
    }
  }

  let idleTimer: ReturnType<typeof setTimeout> | undefined;
  function onPointerMove() {
    cursorHidden = false;
    clearTimeout(idleTimer);
    idleTimer = setTimeout(() => (cursorHidden = mode !== 'join'), CURSOR_IDLE_MS);
  }
</script>

<svelte:window
  ondblclick={() => mode !== 'join' && toggleFullscreen()}
  onkeydown={onKeydown}
  onpointermove={onPointerMove}
/>

<main class:cursor-hidden={cursorHidden}>
  {#if mode === 'join'}
    <form class="join" onsubmit={join}>
      <h1>{t('display.joinTitle')}</h1>
      <label for="join-code">{t('display.codeLabel')}</label>
      <!-- svelte-ignore a11y_autofocus: the only thing to do on this screen -->
      <input
        id="join-code"
        bind:value={codeInput}
        autocomplete="off"
        autocapitalize="characters"
        spellcheck="false"
        maxlength="12"
        autofocus
      />
      {#if joinProblem}<p class="problem" role="alert">{joinProblem}</p>{/if}
      <button type="submit" disabled={checking}>{t('display.show')}</button>
    </form>
  {:else}
    <SlideView state={live} />

    {#if mode === 'relay'}
      {#if relayStatus === 'ended'}
        <p class="centre" role="status">{t('display.ended')}</p>
      {:else if !live && relayStatus !== 'open'}
        <p class="centre" role="status">{t('display.connecting')}</p>
      {:else if relayStatus === 'reconnecting' && !direct}
        <!-- Small, so the congregation is not distracted; the last slide stays up. -->
        <p class="corner" role="status">{t('display.reconnecting')}</p>
      {/if}
    {/if}

    <p class="hint" class:hidden={!hintVisible} aria-hidden={!hintVisible}>
      {t('output.fullscreenHint')}
    </p>
  {/if}
</main>

<style>
  :global(html),
  :global(body) {
    overflow: hidden;
  }

  main {
    position: fixed;
    inset: 0;
    background: #000;
    /* No text selection, no double-tap zoom (double-tap means fullscreen). */
    user-select: none;
    -webkit-user-select: none;
    touch-action: manipulation;
  }

  main.cursor-hidden {
    cursor: none;
  }

  .hint {
    position: absolute;
    left: 50%;
    bottom: 5vh;
    transform: translateX(-50%);
    margin: 0;
    padding: var(--space-3) var(--space-6);
    border-radius: var(--radius-md);
    background: rgb(0 0 0 / 0.6);
    color: #fff;
    font-size: 18px;
    opacity: 1;
    transition: opacity 800ms ease;
    pointer-events: none;
  }

  .hint.hidden {
    opacity: 0;
  }

  .centre {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    margin: 0;
    color: #c8cdd3;
    font-size: 22px;
  }

  .corner {
    position: absolute;
    right: 12px;
    bottom: 8px;
    margin: 0;
    color: rgb(255 255 255 / 0.55);
    font-size: 13px;
  }

  .join {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-4);
    padding: var(--space-6);
    color: #fff;
    user-select: text;
    -webkit-user-select: text;
  }

  .join h1 {
    margin: 0;
    font-size: 26px;
    text-align: center;
  }

  .join label {
    font-size: 16px;
  }

  .join input {
    width: min(320px, 100%);
    height: 64px;
    padding: 0 var(--space-4);
    background: #111;
    color: #fff;
    border: 2px solid #5b6675;
    border-radius: var(--radius-md);
    font: inherit;
    font-size: 32px;
    letter-spacing: 0.15em;
    text-align: center;
    text-transform: uppercase;
  }

  .join input:focus-visible {
    outline: 3px solid #f5a524;
    outline-offset: 2px;
  }

  .join button {
    height: 56px;
    padding: 0 var(--space-8);
    background: #f5a524;
    color: #1a1203;
    border: 0;
    border-radius: var(--radius-md);
    font-size: 20px;
    font-weight: 700;
    cursor: pointer;
  }

  .join button:disabled {
    opacity: 0.5;
  }

  .problem {
    margin: 0;
    color: #ff8a80;
    font-weight: 600;
    text-align: center;
  }
</style>
