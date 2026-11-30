<script lang="ts">
  // Right panel: live status, live preview, Back/Next, and Clear/Black.
  // The status label and preview are built from the same state that was
  // sent to the output, so they always match it (CLAUDE.md hard rule 7).
  import SlideView from '../lib/slide/SlideView.svelte';
  import type { LiveController } from './live.svelte';
  import { t, type MessageKey } from '../lib/i18n/i18n.svelte';

  interface Props {
    live: LiveController;
    /** True when Next on the last slide can move on to another item. */
    canAdvance?: boolean;
  }

  let { live, canAdvance = false }: Props = $props();

  const OUTPUT_WINDOW_NAME = 'webpresent-output';
  let popupBlocked = $state(false);

  const STATUS_KEYS: Record<typeof live.status, MessageKey> = {
    notPresenting: 'status.notPresenting',
    textShowing: 'status.textShowing',
    textCleared: 'status.textCleared',
    black: 'status.black',
    noSlide: 'status.noSlide',
  };

  function present() {
    // Same window name each time: pressing again reuses the open window.
    const win = window.open('output.html', OUTPUT_WINDOW_NAME, 'popup,width=960,height=540');
    popupBlocked = win === null;
    win?.focus();
  }

  const atStart = $derived(live.index <= 0);
  const atEnd = $derived(live.index >= live.slides.length - 1 && !canAdvance);
</script>

<aside class="panel" aria-label={t('live.panel')}>
  <p class="status status-{live.status}" role="status">{t(STATUS_KEYS[live.status])}</p>

  <div class="preview">
    <SlideView state={live.sent} />
    {#if !live.connected}
      <div class="present-overlay">
        <button type="button" class="present" onclick={present}>{t('operator.present')}</button>
      </div>
    {/if}
  </div>
  {#if popupBlocked && !live.connected}
    <p class="warning" role="alert">{t('operator.popupBlocked')}</p>
  {/if}

  <div class="step">
    <button type="button" class="back" onclick={() => live.back()} disabled={atStart}>
      {t('operator.back')}
    </button>
    <button type="button" class="next" onclick={() => live.next()} disabled={atEnd}>
      {t('operator.next')}
    </button>
  </div>

  <!-- Hide group, kept apart from Next so it is not pressed by mistake. -->
  <div class="hide" role="group" aria-labelledby="hide-label">
    <span class="hide-label" id="hide-label">{t('live.hideGroup')}</span>
    <button
      type="button"
      class="hide-btn"
      class:active={live.hide === 'clear'}
      aria-pressed={live.hide === 'clear'}
      onclick={() => live.toggleHide('clear')}
    >
      {live.hide === 'clear' ? t('live.showTextAgain') : t('live.clear')}
      <kbd>T</kbd>
    </button>
    <button
      type="button"
      class="hide-btn"
      class:active={live.hide === 'black'}
      aria-pressed={live.hide === 'black'}
      onclick={() => live.toggleHide('black')}
    >
      {live.hide === 'black' ? t('live.backToSlide') : t('live.black')}
      <kbd>B</kbd>
    </button>
  </div>
</aside>

<style>
  .panel {
    display: flex;
    flex-direction: column;
    gap: var(--space-6);
    padding: var(--space-6);
    background: var(--side);
    border-left: 1px solid var(--line);
    overflow-y: auto;
  }

  /* A solid label, readable at a glance from across the room. */
  .status {
    margin: 0;
    padding: var(--space-3) var(--space-4);
    border-radius: var(--radius-md);
    font-size: var(--text-label);
    font-weight: 700;
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
    text-align: center;
  }

  .status-textShowing {
    background: var(--accent);
    color: var(--on-accent);
  }

  .status-textCleared {
    background: var(--raised);
    color: var(--text);
    border: 2px solid var(--accent);
  }

  .status-black {
    background: #000;
    color: var(--text);
    border: 2px solid var(--line-strong);
  }

  .status-noSlide {
    background: var(--raised);
    color: var(--text);
    border: 2px solid var(--line-strong);
  }

  .status-notPresenting {
    background: var(--raised);
    color: var(--text-muted);
    border: 2px dashed var(--line-strong);
  }

  .preview {
    position: relative;
    aspect-ratio: 16 / 9;
    border-radius: var(--radius-md);
    overflow: hidden;
    border: 1px solid var(--line);
    /* Preview text is small; let it scale with the box. */
    font-size: 12px;
  }

  .present-overlay {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    background: rgb(15 17 20 / 0.72);
  }

  .present {
    height: var(--control-main);
    padding: 0 var(--space-8);
    border: 0;
    border-radius: var(--radius-lg);
    background: var(--accent);
    color: var(--on-accent);
    font-weight: 700;
    font-size: 16px;
    cursor: pointer;
  }

  .warning {
    margin: 0;
    color: var(--accent);
    font-size: var(--text-secondary);
  }

  .step {
    display: grid;
    grid-template-columns: 1fr 2fr;
    gap: var(--space-4);
  }

  .step button {
    height: var(--control-main);
    border-radius: var(--radius-lg);
    font-weight: 600;
    cursor: pointer;
  }

  .back {
    background: var(--raised);
    border: 1px solid var(--line);
  }

  .next {
    background: var(--accent);
    color: var(--on-accent);
    border: 0;
    font-size: 16px;
  }

  button:disabled {
    opacity: 0.45;
    cursor: default;
  }

  .hide {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-3) var(--space-6);
    padding-top: var(--space-4);
    border-top: 1px solid var(--line);
  }

  .hide-label {
    grid-column: 1 / -1;
    font-size: var(--text-label);
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
    color: var(--text-muted);
  }

  .hide-btn {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-3);
    min-height: var(--control-hide);
    padding: var(--space-2) var(--space-3);
    background: var(--raised);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-md);
    font-size: var(--text-secondary);
    cursor: pointer;
  }

  .hide-btn.active {
    border: 2px solid var(--accent);
    color: var(--accent);
  }

  kbd {
    padding: 0 var(--space-1);
    border: 1px solid var(--line-strong);
    border-radius: 4px;
    font-family: inherit;
    font-size: var(--text-label);
    color: var(--text-muted);
  }
</style>
