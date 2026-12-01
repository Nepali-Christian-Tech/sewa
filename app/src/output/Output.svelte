<script lang="ts">
  // The output window. Shows the slide only, no interface.
  // How the slides arrive (this laptop, another screen by code, or the
  // code form) is in lib/live/screen.svelte.ts, shared with the stage screen.
  import { onMount } from 'svelte';
  import SlideView from '../lib/slide/SlideView.svelte';
  import JoinForm from '../lib/live/JoinForm.svelte';
  import { ScreenConnection } from '../lib/live/screen.svelte';
  import { keepScreenOn } from '../lib/live/wakeLock';
  import { t } from '../lib/i18n/i18n.svelte';
  import { preloadBackgrounds } from '../lib/slide/backgrounds';

  const HINT_MS = 4000;
  const CURSOR_IDLE_MS = 2000;

  const screen = new ScreenConnection('display');
  let hintVisible = $state(true);
  let cursorHidden = $state(false);

  onMount(() => {
    document.title = t('output.title');
    // Built-in images load now, so a background change shows at once.
    preloadBackgrounds();
    const stopWake = keepScreenOn();
    const stopScreen = screen.start();

    const hintTimer = setTimeout(() => (hintVisible = false), HINT_MS);
    onPointerMove(); // start the idle timer even if the mouse never moves

    return () => {
      stopScreen();
      stopWake();
      clearTimeout(hintTimer);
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
    if (screen.mode === 'join') return; // typing a code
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
    idleTimer = setTimeout(() => (cursorHidden = screen.mode !== 'join'), CURSOR_IDLE_MS);
  }
</script>

<svelte:window
  ondblclick={() => screen.mode !== 'join' && toggleFullscreen()}
  onkeydown={onKeydown}
  onpointermove={onPointerMove}
/>

<main class:cursor-hidden={cursorHidden}>
  {#if screen.mode === 'join'}
    <JoinForm
      title={t('display.joinTitle')}
      bind:code={screen.codeInput}
      problem={screen.joinProblem}
      checking={screen.checking}
      onjoin={() => void screen.join()}
    />
  {:else}
    <SlideView state={screen.live} />

    {#if screen.mode === 'relay'}
      {#if screen.relayStatus === 'ended'}
        <p class="centre" role="status">{t('display.ended')}</p>
      {:else if !screen.live && screen.relayStatus !== 'open'}
        <p class="centre" role="status">{t('display.connecting')}</p>
      {:else if screen.relayStatus === 'reconnecting' && !screen.direct}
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
</style>
