<script lang="ts">
  // Right panel: live status, live preview, Back/Next, Clear/Black,
  // background swatches, and a message to the screen.
  // The status label and preview are built from the same state that was
  // sent to the output, so they always match it (CLAUDE.md hard rule 7).
  import SlideView from '../lib/slide/SlideView.svelte';
  import { BACKGROUNDS, sameBackground } from '../lib/slide/backgrounds';
  import type { Background } from '../lib/live/messages';
  import type { LiveController } from './live.svelte';
  import { t } from '../lib/i18n/i18n.svelte';
  import { OUTPUT_WINDOW_NAME, STATUS_KEYS, statusParts } from './status';

  interface Props {
    live: LiveController;
    /** True when Next on the last slide can move on to another item. */
    canAdvance?: boolean;
    /** The service list's background, and how to change it. */
    background: Background;
    onbackground: (background: Background) => void;
    /** Collapse the panel; its status then shows in the top bar. */
    oncollapse: () => void;
  }

  let { live, canAdvance = false, background, onbackground, oncollapse }: Props = $props();

  let messageOpen = $state(false);
  let messageDraft = $state('');
  let messageInput = $state<HTMLInputElement>();

  function openMessage() {
    messageOpen = true;
    messageDraft = live.message ?? '';
    // Wait for the input to appear, then focus it.
    queueMicrotask(() => messageInput?.focus());
  }

  function showMessage(event: SubmitEvent) {
    event.preventDefault();
    live.setMessage(messageDraft);
    messageOpen = false;
  }

  function removeMessage() {
    live.setMessage(null);
    messageDraft = '';
    messageOpen = false;
  }

  function onMessageKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape') {
      event.preventDefault();
      messageOpen = false;
    }
  }

  let popupBlocked = $state(false);

  function present() {
    // Same window name each time: pressing again reuses the open window.
    const win = window.open('output.html', OUTPUT_WINDOW_NAME, 'popup,width=960,height=540');
    popupBlocked = win === null;
    win?.focus();
  }

  /**
   * Close the output window. Opening by name with no URL returns the
   * window that is already open, even after this page reloaded and lost
   * its handle to it.
   */
  function closeOutput() {
    window.open('', OUTPUT_WINDOW_NAME)?.close();
  }

  const atStart = $derived(live.index <= 0);
  const atEnd = $derived(live.index >= live.slides.length - 1 && !canAdvance);
  /** Nothing has been shown yet, so Back and Next have nothing to move through. */
  const nothingChosen = $derived(live.slides.length === 0);
  const status = $derived(statusParts(t(STATUS_KEYS[live.status])));
</script>

<aside class="panel" aria-label={t('live.panel')}>
  <div class="status-row">
    <p class="status status-{live.status}" role="status">
      <span class="status-state">{status.state}</span>
      {#if status.detail}
        <span class="status-detail">{status.detail}</span>
      {/if}
    </p>
    <button
      type="button"
      class="collapse"
      aria-label={t('live.collapse')}
      title={t('live.collapse')}
      onclick={oncollapse}>»</button
    >
  </div>

  {#if live.closedMidService}
    <p class="warning closed" role="alert">{t('output.closedWarning')}</p>
  {/if}

  <div class="preview">
    <SlideView state={live.sent} />
    {#if !live.connected}
      <div class="present-overlay">
        <button type="button" class="present" onclick={present}>
          {live.closedMidService ? t('output.reopen') : t('operator.present')}
        </button>
      </div>
    {/if}
  </div>
  {#if popupBlocked && !live.connected}
    <p class="warning" role="alert">{t('operator.popupBlocked')}</p>
  {/if}
  {#if live.connected}
    <div class="output-row">
      <span>{t('output.open')}</span>
      <!-- Icon buttons: the two labels do not fit beside the text in Nepali.
           The name is in aria-label (screen readers) and title (hover). -->
      <button
        type="button"
        class="icon-btn"
        aria-label={t('output.show')}
        title={t('output.show')}
        onclick={present}
      >
        <svg aria-hidden="true" viewBox="0 0 24 24" width="18" height="18">
          <rect x="3" y="4" width="18" height="13" rx="2" />
          <path d="M8 21h8M12 17v4M12 13V8M9.5 10.5 12 8l2.5 2.5" />
        </svg>
      </button>
      <button
        type="button"
        class="icon-btn"
        aria-label={t('output.close')}
        title={t('output.close')}
        onclick={closeOutput}
      >
        <svg aria-hidden="true" viewBox="0 0 24 24" width="18" height="18">
          <rect x="3" y="4" width="18" height="13" rx="2" />
          <path d="M8 21h8M12 17v4M9.5 8l5 5M14.5 8l-5 5" />
        </svg>
      </button>
    </div>
  {/if}

  <div class="step">
    <button type="button" class="back" onclick={() => live.back()} disabled={atStart}>
      {t('operator.back')}
    </button>
    <button type="button" class="next" onclick={() => live.next()} disabled={atEnd}>
      {t('operator.next')}
    </button>
    {#if nothingChosen}
      <p class="step-hint">{t('live.pickSlideHint')}</p>
    {/if}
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

  <div class="section" role="group" aria-labelledby="background-label">
    <span class="section-label" id="background-label">{t('background.heading')}</span>
    <div class="swatches">
      {#each BACKGROUNDS as option (option.background.value)}
        {@const chosen = sameBackground(option.background, background)}
        <button
          type="button"
          class="swatch"
          class:chosen
          aria-pressed={chosen}
          aria-label={t(option.name)}
          title={t(option.name)}
          style:background-color={option.swatch}
          style:background-image={option.background.type === 'image' ? `url("${option.background.value}")` : undefined}
          onclick={() => onbackground(option.background)}
        ></button>
      {/each}
    </div>
  </div>

  <div class="section">
    <span class="section-label" id="message-label">{t('message.heading')}</span>
    {#if live.message && !messageOpen}
      <p class="message-now"><span class="visually-hidden">{t('message.onScreen')}</span>{live.message}</p>
      <div class="message-actions">
        <button type="button" class="small" onclick={openMessage}>{t('message.edit')}</button>
        <button type="button" class="small" onclick={removeMessage}>{t('message.remove')}</button>
      </div>
    {:else if messageOpen}
      <form class="message-form" onsubmit={showMessage}>
        <label class="visually-hidden" for="message-input">{t('message.label')}</label>
        <input
          id="message-input"
          bind:this={messageInput}
          bind:value={messageDraft}
          maxlength="120"
          autocomplete="off"
          placeholder={t('message.placeholder')}
          onkeydown={onMessageKeydown}
        />
        <div class="message-actions">
          <button type="submit" class="small primary" disabled={messageDraft.trim() === ''}>{t('message.show')}</button>
          <button type="button" class="small" onclick={() => (messageOpen = false)}>{t('common.cancel')}</button>
        </div>
      </form>
    {:else}
      <button type="button" class="small" onclick={openMessage}>{t('message.add')}</button>
    {/if}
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

  .status-row {
    display: flex;
    gap: var(--space-3);
  }

  .collapse {
    flex: none;
    width: var(--control-md);
    background: var(--raised);
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
    cursor: pointer;
  }

  .warning.closed {
    padding: var(--space-3) var(--space-4);
    border: 2px solid var(--accent);
    border-radius: var(--radius-md);
    font-weight: 600;
  }

  .output-row {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  .output-row span {
    margin-right: auto;
  }

  .icon-btn {
    flex: none;
    display: grid;
    place-items: center;
    width: var(--control-sm);
    height: var(--control-sm);
    padding: 0;
    background: var(--raised);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    cursor: pointer;
  }

  .icon-btn svg {
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  /* A solid label, readable at a glance from across the room.
     Two lines: the state in bold, its detail under it. */
  .status {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    justify-content: center;
    margin: 0;
    padding: var(--space-2) var(--space-4);
    border-radius: var(--radius-md);
    text-align: center;
    line-height: 1.4;
  }

  .status-state {
    font-size: var(--text-body);
    font-weight: 700;
  }

  .status-detail {
    font-size: var(--text-small);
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
    /* A black label in both themes, like the screen it describes. */
    background: #000;
    color: #fff;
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
    /* Never shrink: the panel is a flex column, and on a short window it
       would squash this box (its contents are absolutely positioned, so
       it has no minimum height). The panel scrolls instead. */
    flex: none;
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

  /* Disabled Back and Next turn plain grey, so an amber Next always means
     "pressing this does something". The text stays readable. */
  .step button:disabled {
    opacity: 1;
    background: transparent;
    color: var(--text-dim);
    border: 1px solid var(--line);
  }

  .step-hint {
    grid-column: 1 / -1;
    margin: 0;
    color: var(--text-muted);
    font-size: var(--text-secondary);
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

  .section {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    padding-top: var(--space-4);
    border-top: 1px solid var(--line);
  }

  .section-label {
    font-size: var(--text-label);
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
    color: var(--text-muted);
  }

  .swatches {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: var(--space-3);
  }

  .swatch {
    aspect-ratio: 16 / 9;
    border: 2px solid var(--line-strong);
    border-radius: var(--radius-sm);
    background-size: cover;
    background-position: center;
    cursor: pointer;
  }

  .swatch.chosen {
    border-color: var(--accent);
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }

  .message-now {
    margin: 0;
    padding: var(--space-3);
    background: var(--raised);
    border-left: 3px solid var(--accent);
    border-radius: var(--radius-sm);
    font-size: var(--text-secondary);
    overflow-wrap: anywhere;
  }

  .message-form {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
  }

  .message-form input {
    height: var(--control-md);
    padding: 0 var(--space-3);
    background: var(--bg);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
  }

  .message-actions {
    display: flex;
    gap: var(--space-3);
  }

  .small {
    align-self: flex-start;
    height: var(--control-sm);
    padding: 0 var(--space-4);
    background: var(--raised);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    font-size: var(--text-secondary);
    cursor: pointer;
  }

  .small.primary {
    background: var(--accent);
    color: var(--on-accent);
    border-color: var(--accent);
    font-weight: 700;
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
