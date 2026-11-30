<script lang="ts">
  // The projector window. Shows the slide only, no interface.
  // It never fetches anything: every slide arrives over BroadcastChannel.
  import { onMount } from 'svelte';
  import SlideView from '../lib/slide/SlideView.svelte';
  import { openLiveChannel } from '../lib/live/channel';
  import { newId } from '../lib/live/id';
  import { shouldApply, type StateMessage } from '../lib/live/messages';
  import { t } from '../lib/i18n/i18n.svelte';
  import { preloadBackgrounds } from '../lib/slide/backgrounds';

  const HEARTBEAT_MS = 2000;
  const HINT_MS = 4000;
  const CURSOR_IDLE_MS = 2000;

  let live = $state<StateMessage | null>(null);
  let hintVisible = $state(true);
  let cursorHidden = $state(false);

  onMount(() => {
    document.title = t('output.title');
    // Built-in images load now, so a background change shows at once.
    preloadBackgrounds();
    const id = newId();

    const beat = () => channel.send({ type: 'heartbeat', role: 'display', id });
    const channel = openLiveChannel((message) => {
      if (message.type === 'state' && shouldApply(live, message)) live = message;
      // Answer the operator's ping at once (see live.svelte.ts).
      if (message.type === 'ping') beat();
    });

    // Announce ourselves and ask for the current slide. If the operator
    // window is open it answers at once, which is how a reload restores.
    channel.send({ type: 'hello', role: 'display', id });
    channel.send({ type: 'request-state' });

    const heartbeat = setInterval(beat, HEARTBEAT_MS);
    const sayBye = () => channel.send({ type: 'bye', id });
    window.addEventListener('pagehide', sayBye);
    document.addEventListener('visibilitychange', beat);

    const hintTimer = setTimeout(() => (hintVisible = false), HINT_MS);
    onPointerMove(); // start the idle timer even if the mouse never moves

    return () => {
      sayBye();
      clearInterval(heartbeat);
      clearTimeout(hintTimer);
      window.removeEventListener('pagehide', sayBye);
      document.removeEventListener('visibilitychange', beat);
      channel.close();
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
    idleTimer = setTimeout(() => (cursorHidden = true), CURSOR_IDLE_MS);
  }
</script>

<svelte:window ondblclick={toggleFullscreen} onkeydown={onKeydown} onpointermove={onPointerMove} />

<main class:cursor-hidden={cursorHidden}>
  <SlideView state={live} />

  <p class="hint" class:hidden={!hintVisible} aria-hidden={!hintVisible}>
    {t('output.fullscreenHint')}
  </p>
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
</style>
