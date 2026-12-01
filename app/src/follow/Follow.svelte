<script lang="ts">
  // The follow-along page (task 2d-03): the congregation's phones show the
  // words on screen, opened by the QR code. View only, and as light as can
  // be for a few hundred phones: one relay connection, no direct link, no
  // heartbeats. The relay gives a joining phone the current words itself,
  // so phones never ask the operator for anything.
  import { onMount } from 'svelte';
  import JoinForm from '../lib/live/JoinForm.svelte';
  import { RelayClient, relayUrl, type RelayStatus } from '../lib/live/relay';
  import { codeFromHash, isCode, normalizeCode } from '../lib/live/codes';
  import { keepScreenOn } from '../lib/live/wakeLock';
  import { ApiClient } from '../lib/api/client';
  import { t } from '../lib/i18n/i18n.svelte';
  import type { FollowMessage } from '../lib/live/messages';

  /** Text sizes a reader can choose, as a multiple of the base size. */
  const SIZES = [0.8, 1, 1.25, 1.55, 1.9];
  const SIZE_KEY = 'webpresent.followSize';

  const api = new ApiClient(import.meta.env.BASE_URL);
  let words = $state.raw<FollowMessage | null>(null);
  let mode = $state<'join' | 'follow'>('follow');
  let status = $state<RelayStatus>('connecting');
  let code = $state('');
  let problem = $state<string | null>(null);
  let checking = $state(false);
  let size = $state(readSize());
  let relay: RelayClient | null = null;
  let everOpen = $state(false);

  function readSize(): number {
    try {
      const saved = Number(localStorage.getItem(SIZE_KEY));
      return SIZES.includes(saved) ? saved : 1;
    } catch {
      return 1;
    }
  }

  function changeSize(step: number) {
    const index = Math.min(SIZES.length - 1, Math.max(0, SIZES.indexOf(size) + step));
    size = SIZES[index] ?? 1;
    try {
      localStorage.setItem(SIZE_KEY, String(size));
    } catch {
      // Private browsing: the size lasts until the page closes.
    }
  }

  function connect(wanted: string) {
    mode = 'follow';
    status = 'connecting';
    everOpen = false;
    relay = new RelayClient(
      relayUrl(location.href, wanted),
      (message) => {
        if (message.type === 'follow') words = message;
      },
      (next) => {
        status = next;
        if (next === 'open') everOpen = true;
        // Never connected: is the code wrong, or is the church full?
        if (next === 'reconnecting' && !everOpen) void check(wanted);
        if (next === 'ended') words = null;
      },
    );
  }

  async function check(wanted: string) {
    const result = await api.roomExists(wanted);
    if (!result.ok && result.error === 'not_found') {
      relay?.close();
      relay = null;
      mode = 'join';
      code = wanted;
      problem = t('display.wrongCode');
    }
  }

  async function join() {
    const wanted = normalizeCode(code);
    if (!isCode(wanted)) {
      problem = t('display.badCode');
      return;
    }
    checking = true;
    const result = await api.roomExists(wanted);
    checking = false;
    if (!result.ok) {
      problem = result.error === 'not_found' ? t('display.wrongCode') : t('display.offline');
      return;
    }
    problem = null;
    history.replaceState(null, '', `#code=${wanted}`);
    connect(wanted);
  }

  onMount(() => {
    document.title = t('follow.title');
    const stopWake = keepScreenOn();
    const wanted = codeFromHash(location.hash);
    if (wanted && wanted !== 'join') connect(wanted);
    else mode = 'join';
    return () => {
      stopWake();
      relay?.close();
    };
  });

  const showing = $derived(words !== null && words.hide === 'none' && words.slide.lines.length > 0);
</script>

<main>
  {#if mode === 'join'}
    <JoinForm title={t('follow.joinTitle')} bind:code {problem} {checking} onjoin={() => void join()} />
  {:else}
    <header>
      <p class="title">{words?.title ?? t('follow.title')}</p>
      <div class="sizes" role="group" aria-label={t('follow.textSize')}>
        <button type="button" aria-label={t('follow.smaller')} disabled={size === SIZES[0]} onclick={() => changeSize(-1)}
          >A−</button
        >
        <button
          type="button"
          aria-label={t('follow.larger')}
          disabled={size === SIZES[SIZES.length - 1]}
          onclick={() => changeSize(1)}>A+</button
        >
      </div>
    </header>

    <!-- aria-live: a screen reader reads each new slide. -->
    <section class="words" style:--size={size} aria-live="polite">
      {#if showing && words}
        {#each words.slide.lines as line, i (i)}
          <p class="line">{line}</p>
          {#if words.slide.roman?.[i]}<p class="roman">{words.slide.roman[i]}</p>{/if}
        {/each}
        {#if words.slide.reference}<p class="reference">{words.slide.reference}</p>{/if}
      {:else if status === 'ended'}
        <p class="note">{t('display.ended')}</p>
      {:else if !words && status !== 'open'}
        <p class="note">{t('display.connecting')}</p>
      {:else}
        <p class="note">{t('follow.waiting')}</p>
      {/if}
    </section>

    {#if status === 'reconnecting' && everOpen}
      <p class="corner" role="status">{t('display.reconnecting')}</p>
    {/if}
  {/if}
</main>

<style>
  main {
    min-height: 100dvh;
    background: #0b0d10;
    color: #f2f4f6;
  }

  header {
    position: sticky;
    top: 0;
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 10px 16px;
    background: #14181d;
    border-bottom: 1px solid #262b33;
  }

  .title {
    flex: 1;
    min-width: 0;
    margin: 0;
    color: #c8cdd3;
    font-size: 15px;
    font-weight: 600;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .sizes {
    display: flex;
    gap: 8px;
  }

  .sizes button {
    min-width: 44px;
    height: 40px;
    background: #1d2229;
    color: #f2f4f6;
    border: 1px solid #3a414b;
    border-radius: 8px;
    font: inherit;
    font-weight: 700;
    cursor: pointer;
  }

  .sizes button:disabled {
    opacity: 0.4;
  }

  .sizes button:focus-visible {
    outline: 3px solid #f5a524;
    outline-offset: 2px;
  }

  .words {
    padding: 24px 16px 48px;
    font-size: calc(22px * var(--size));
    line-height: 1.6;
    text-align: center;
  }

  .line {
    margin: 0 0 0.35em;
    font-weight: 600;
    overflow-wrap: anywhere;
  }

  .roman {
    margin: -0.2em 0 0.5em;
    color: #b8c0c9;
    font-size: 0.75em;
  }

  .reference {
    margin: 0.8em 0 0;
    color: #c8cdd3;
    font-size: 0.75em;
  }

  .note {
    margin: 2em 0 0;
    color: #9aa3ad;
    font-size: 18px;
  }

  .corner {
    position: fixed;
    right: 12px;
    bottom: 8px;
    margin: 0;
    color: rgb(255 255 255 / 0.6);
    font-size: 13px;
  }
</style>
