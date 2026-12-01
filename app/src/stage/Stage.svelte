<script lang="ts">
  // The stage screen (task 2c-02): for musicians and the preacher, never the
  // congregation. The slide on screen with its chords (moved for the
  // service), the next slide, the clock, what the projector shows, and a
  // message to the stage only. It joins like the output window: on this
  // laptop with no network, or by the screen code (lib/live/screen.svelte.ts).
  import { onMount } from 'svelte';
  import ChordLines from './ChordLines.svelte';
  import TimerText from '../lib/live/TimerText.svelte';
  import JoinForm from '../lib/live/JoinForm.svelte';
  import { ScreenConnection } from '../lib/live/screen.svelte';
  import { keepScreenOn } from '../lib/live/wakeLock';
  import { localDigits, t, type MessageKey } from '../lib/i18n/i18n.svelte';

  const screen = new ScreenConnection('stage');
  let now = $state(new Date());

  onMount(() => {
    document.title = t('stage.title');
    const stopWake = keepScreenOn();
    const stopScreen = screen.start();
    // Every few seconds is enough for a minute clock, and cheap on old laptops.
    const clock = setInterval(() => (now = new Date()), 5000);
    return () => {
      stopScreen();
      stopWake();
      clearInterval(clock);
    };
  });

  const clock = $derived(
    localDigits(`${String(now.getHours()).padStart(2, '0')}:${String(now.getMinutes()).padStart(2, '0')}`),
  );
  const live = $derived(screen.live);
  const slide = $derived(live && live.slide.kind !== 'empty' ? live.slide : null);
  /** What the projector shows now, so the band knows when the words are up. */
  const shown = $derived.by((): { key: MessageKey; tone: 'on' | 'off' } | null => {
    if (!live) return null;
    if (live.hide === 'black') return { key: 'stage.black', tone: 'off' };
    if (live.hide === 'clear') return { key: 'stage.cleared', tone: 'off' };
    return slide ? { key: 'stage.showing', tone: 'on' } : null;
  });
  const position = $derived(
    live?.position ? localDigits(`${live.position.index + 1} / ${live.position.count}`) : null,
  );

  function toggleFullscreen() {
    if (document.fullscreenElement) void document.exitFullscreen();
    else document.documentElement.requestFullscreen().catch(() => {});
  }

  function onKeydown(event: KeyboardEvent) {
    if (screen.mode === 'join') return; // typing a code
    if (event.key === 'f' || event.key === 'F' || event.key === 'Enter') {
      event.preventDefault();
      toggleFullscreen();
    }
  }
</script>

<svelte:window ondblclick={() => screen.mode !== 'join' && toggleFullscreen()} onkeydown={onKeydown} />

<main>
  {#if screen.mode === 'join'}
    <JoinForm
      title={t('stage.joinTitle')}
      bind:code={screen.codeInput}
      problem={screen.joinProblem}
      checking={screen.checking}
      onjoin={() => void screen.join()}
    />
  {:else}
    <header>
      <time class="clock" datetime={now.toISOString()}>{clock}</time>
      {#if live?.timer}
        <!-- The service timer (task 2c-03), always on the stage. -->
        <span class="stage-timer" role="timer" aria-label={t('timer.heading')}><TimerText timer={live.timer} /></span>
      {/if}
      <p class="title">
        {#if live?.title}<span>{live.title}</span>{/if}
        {#if position}<span class="position">{position}</span>{/if}
      </p>
      {#if shown}
        <p class="shown {shown.tone}" role="status">{t(shown.key)}</p>
      {/if}
    </header>

    {#if live?.stageMessage}
      <p class="stage-message" role="status">{live.stageMessage}</p>
    {/if}

    <section class="current" class:dim={live?.hide !== 'none'} aria-label={t('stage.current')}>
      {#if slide}
        <div class="words">
          <ChordLines lines={slide.lines} chords={slide.chords} />
        </div>
        {#if slide.reference}<p class="reference">{slide.reference}</p>{/if}
      {:else}
        <p class="waiting">{live ? t('stage.nothing') : t('stage.waiting')}</p>
      {/if}
    </section>

    <section class="next" aria-label={t('stage.next')}>
      <span class="next-label">{t('stage.next')}</span>
      {#if live?.next}
        <div class="words">
          <ChordLines lines={live.next.lines} chords={live.next.chords} />
        </div>
      {:else if slide}
        <p class="last">{t('stage.last')}</p>
      {/if}
    </section>

    {#if screen.mode === 'relay'}
      {#if screen.relayStatus === 'ended'}
        <p class="corner" role="status">{t('display.ended')}</p>
      {:else if !live && screen.relayStatus !== 'open'}
        <p class="corner" role="status">{t('display.connecting')}</p>
      {:else if screen.relayStatus === 'reconnecting' && !screen.direct}
        <p class="corner" role="status">{t('display.reconnecting')}</p>
      {/if}
    {/if}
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
    display: flex;
    flex-direction: column;
    background: #0b0d10;
    color: #fff;
    user-select: none;
    -webkit-user-select: none;
    touch-action: manipulation;
  }

  header {
    display: flex;
    align-items: center;
    gap: 2vw;
    padding: 1.2vh 2vw;
    border-bottom: 1px solid #262b33;
  }

  .clock {
    font-size: clamp(22px, 6vh, 72px);
    font-weight: 700;
    font-variant-numeric: tabular-nums;
    line-height: 1;
  }

  .stage-timer {
    padding: 0.1em 0.45em;
    border: 2px solid #3a414b;
    border-radius: 0.25em;
    color: #ffc266;
    font-size: clamp(22px, 6vh, 72px);
    font-weight: 700;
    line-height: 1;
  }

  .title {
    flex: 1;
    display: flex;
    gap: 1.5vw;
    align-items: baseline;
    min-width: 0;
    margin: 0;
    color: #c8cdd3;
    font-size: clamp(14px, 2.8vh, 32px);
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .position {
    color: #9aa3ad;
    font-variant-numeric: tabular-nums;
  }

  .shown {
    margin: 0;
    padding: 0.3em 0.8em;
    border-radius: 999px;
    font-size: clamp(13px, 2.4vh, 28px);
    font-weight: 700;
    white-space: nowrap;
  }

  .shown.on {
    background: #123d26;
    color: #7ee2a8;
  }

  .shown.off {
    background: #4a1a1a;
    color: #ffb4a8;
  }

  .stage-message {
    margin: 0;
    padding: 1.2vh 2vw;
    background: #f5a524;
    color: #1a1203;
    font-size: clamp(18px, 4.5vh, 54px);
    font-weight: 700;
    text-align: center;
    overflow-wrap: anywhere;
  }

  .current {
    flex: 1;
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 1.5vh;
    min-height: 0;
    padding: 2vh 3vw;
    overflow: hidden;
    text-align: center;
  }

  .current .words {
    font-size: clamp(22px, min(7vh, 4.4vw), 84px);
    font-weight: 600;
    line-height: 1.35;
  }

  .current.dim .words {
    opacity: 0.5;
  }

  .reference {
    margin: 0;
    color: #c8cdd3;
    font-size: clamp(14px, 3vh, 36px);
  }

  .waiting {
    margin: 0;
    color: #9aa3ad;
    font-size: clamp(16px, 3.5vh, 40px);
  }

  .next {
    display: flex;
    align-items: center;
    gap: 2vw;
    min-height: 12vh;
    padding: 1.5vh 3vw;
    background: #14181d;
    border-top: 1px solid #262b33;
    color: #b8c0c9;
  }

  .next-label {
    flex: none;
    color: #9aa3ad;
    font-size: clamp(12px, 2.2vh, 26px);
    font-weight: 700;
    text-transform: none;
  }

  .next .words {
    flex: 1;
    font-size: clamp(16px, min(4vh, 2.6vw), 48px);
    line-height: 1.3;
    text-align: center;
  }

  .last {
    margin: 0;
    color: #9aa3ad;
    font-size: clamp(14px, 2.6vh, 30px);
  }

  .corner {
    position: absolute;
    right: 12px;
    bottom: 8px;
    margin: 0;
    color: rgb(255 255 255 / 0.6);
    font-size: 13px;
  }
</style>
