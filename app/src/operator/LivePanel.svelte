<script lang="ts">
  // Right panel: live status, live preview, Back/Next, Clear/Black,
  // background swatches, a message to the screen, and one to the stage (task 2c-02).
  // The status label and preview are built from the same state that was
  // sent to the output, so they always match it (CLAUDE.md hard rule 7).
  import SlideView from '../lib/slide/SlideView.svelte';
  import Icon from '../lib/icons/Icon.svelte';
  import MessageField from './MessageField.svelte';
  import TimerControl from './TimerControl.svelte';
  import VideoBackgrounds from './VideoBackgrounds.svelte';
  import { BACKGROUNDS, sameBackground } from '../lib/slide/backgrounds';
  import type { Background } from '../lib/live/messages';
  import type { LiveController } from './live.svelte';
  import { t } from '../lib/i18n/i18n.svelte';
  import { STATUS_KEYS, closeOutput, openOutput, statusParts } from './status';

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

  let popupBlocked = $state(false);

  function present() {
    popupBlocked = !openOutput();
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
      onclick={oncollapse}><Icon name="collapse" /></button
    >
  </div>

  {#if live.closedMidService}
    <p class="warning closed" role="alert">{t('output.closedWarning')}</p>
  {/if}

  <div class="preview">
    <SlideView state={live.sent} still />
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
        <Icon name="screenFront" />
      </button>
      <button
        type="button"
        class="icon-btn"
        aria-label={t('output.close')}
        title={t('output.close')}
        onclick={closeOutput}
      >
        <Icon name="screenClose" />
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
    <VideoBackgrounds {background} {onbackground} />
  </div>

  <div class="section">
    <span class="section-label">{t('message.heading')}</span>
    <MessageField
      id="message-input"
      current={live.message}
      addLabel={t('message.add')}
      placeholder={t('message.placeholder')}
      sendLabel={t('message.show')}
      nowLabel={t('message.onScreen')}
      onset={(text) => live.setMessage(text)}
    />
  </div>

  <div class="section">
    <span class="section-label">{t('timer.heading')}</span>
    <TimerControl {live} />
  </div>

  {#if live.stageConnected || live.stageMessage}
    <!-- To the stage screens only (task 2c-02); shown while one is open. -->
    <div class="section">
      <span class="section-label">{t('stageMessage.heading')}</span>
      <MessageField
        id="stage-message-input"
        current={live.stageMessage}
        addLabel={t('stageMessage.add')}
        placeholder={t('stageMessage.placeholder')}
        sendLabel={t('stageMessage.show')}
        nowLabel={t('stageMessage.onStage')}
        onset={(text) => live.setStageMessage(text)}
      />
    </div>
  {/if}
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
    display: grid;
    place-items: center;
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

  kbd {
    padding: 0 var(--space-1);
    border: 1px solid var(--line-strong);
    border-radius: 4px;
    font-family: inherit;
    font-size: var(--text-label);
    color: var(--text-muted);
  }
</style>
