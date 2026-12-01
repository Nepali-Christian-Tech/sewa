<script lang="ts">
  // The live panel collapsed to a narrow rail (task 1d-04): chosen by the
  // operator, or used on its own on narrow windows. It keeps what is
  // needed during a service: the live state (hard rule 7), a thumbnail of
  // the screen, Present, Next and Back, Clear and Black. Background and
  // Message open the full panel.
  import Icon from '../lib/icons/Icon.svelte';
  import type { LiveController } from './live.svelte';
  import { t } from '../lib/i18n/i18n.svelte';
  import { STATUS_KEYS, openOutput, statusParts } from './status';

  interface Props {
    live: LiveController;
    /** True when Next on the last slide can move on to another item. */
    canAdvance?: boolean;
    /** Open the full live panel. */
    onexpand: () => void;
  }

  let { live, canAdvance = false, onexpand }: Props = $props();

  const status = $derived(statusParts(t(STATUS_KEYS[live.status])));
  const atStart = $derived(live.index <= 0);
  const atEnd = $derived(live.index >= live.slides.length - 1 && !canAdvance);

  // The thumbnail is a plain sketch of the screen (colour and first line),
  // not a second fitted slide: fitting text costs layout time on every Next.
  const sent = $derived(live.sent);
  const thumbBlack = $derived(!live.connected || sent === null || sent.hide === 'black');
  const thumbColor = $derived(
    thumbBlack || !sent || sent.background.type === 'image' ? '#000000' : sent.background.value,
  );
  const thumbImage = $derived(!thumbBlack && sent?.background.type === 'image' ? sent.background.value : null);
  const thumbLine = $derived(!thumbBlack && sent?.hide === 'none' ? (sent.slide.lines[0] ?? '') : '');

  function present() {
    // A blocked pop-up: the full panel explains what to do.
    if (!openOutput()) onexpand();
  }
</script>

<aside class="rail" aria-label={t('live.panel')}>
  <button type="button" class="rail-btn" aria-label={t('live.expand')} title={t('live.expand')} onclick={onexpand}>
    <Icon name="expand" />
  </button>

  <p class="status status-{live.status}" role="status" title={status.detail ?? undefined}>
    {status.state}
    {#if status.detail}<span class="visually-hidden"> · {status.detail}</span>{/if}
  </p>

  <div
    class="thumb"
    aria-hidden="true"
    style:background-color={thumbColor}
    style:background-image={thumbImage ? `url("${thumbImage}")` : undefined}
  >
    {#if thumbLine}<span>{thumbLine}</span>{/if}
  </div>

  {#if !live.connected}
    <button type="button" class="rail-btn main next" onclick={present}>
      <Icon name="screenFront" />
      <span class="caption">{live.closedMidService ? t('output.reopen') : t('operator.present')}</span>
    </button>
  {/if}

  <button type="button" class="rail-btn main next" disabled={atEnd} onclick={() => live.next()}>
    <Icon name="next" size={22} />
    <span class="caption">{t('operator.next')}</span>
  </button>
  <button type="button" class="rail-btn main" disabled={atStart} onclick={() => live.back()}>
    <Icon name="back" />
    <span class="caption">{t('operator.back')}</span>
  </button>

  <div class="group">
    <button
      type="button"
      class="rail-btn"
      class:active={live.hide === 'clear'}
      aria-pressed={live.hide === 'clear'}
      aria-label={live.hide === 'clear' ? t('live.showTextAgain') : t('live.clear')}
      title={`${live.hide === 'clear' ? t('live.showTextAgain') : t('live.clear')} (T)`}
      onclick={() => live.toggleHide('clear')}
    >
      <Icon name="clearText" /><kbd aria-hidden="true">T</kbd>
    </button>
    <button
      type="button"
      class="rail-btn"
      class:active={live.hide === 'black'}
      aria-pressed={live.hide === 'black'}
      aria-label={live.hide === 'black' ? t('live.backToSlide') : t('live.black')}
      title={`${live.hide === 'black' ? t('live.backToSlide') : t('live.black')} (B)`}
      onclick={() => live.toggleHide('black')}
    >
      <Icon name="black" /><kbd aria-hidden="true">B</kbd>
    </button>
  </div>

  <div class="group">
    <button
      type="button"
      class="rail-btn"
      aria-label={t('background.heading')}
      title={t('background.heading')}
      onclick={onexpand}
    >
      <Icon name="image" />
    </button>
    <button
      type="button"
      class="rail-btn"
      class:active={live.message !== null}
      aria-label={t('message.heading')}
      title={live.message ?? t('message.heading')}
      onclick={onexpand}
    >
      <Icon name="message" />
    </button>
  </div>
</aside>

<style>
  .rail {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: var(--space-3);
    padding: var(--space-4) var(--space-3);
    background: var(--side);
    border-left: 1px solid var(--line);
    overflow-y: auto;
  }

  .rail-btn {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 2px;
    min-height: var(--control-md);
    padding: var(--space-1);
    background: var(--raised);
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
    cursor: pointer;
  }

  .rail-btn.main {
    min-height: 52px;
  }

  .rail-btn.next {
    min-height: 64px;
    background: var(--accent);
    color: var(--on-accent);
    border-color: var(--accent);
    font-weight: 700;
  }

  .rail-btn.active {
    border: 2px solid var(--accent);
    color: var(--accent);
  }

  /* Disabled is plain grey, as in the full panel (task 1d-01). */
  .rail-btn:disabled {
    background: transparent;
    color: var(--text-dim);
    border: 1px solid var(--line);
    cursor: default;
  }

  .caption {
    font-size: var(--text-small);
    line-height: 1.3;
    text-align: center;
    overflow-wrap: anywhere;
  }

  .group {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding-top: var(--space-3);
    border-top: 1px solid var(--line);
  }

  .group .rail-btn {
    flex-direction: row;
    gap: var(--space-2);
  }

  kbd {
    padding: 0 3px;
    border: 1px solid var(--line-strong);
    border-radius: 4px;
    font-family: inherit;
    font-size: 11px;
    color: var(--text-muted);
  }

  .status {
    margin: 0;
    padding: var(--space-2) var(--space-1);
    border-radius: var(--radius-sm);
    font-size: var(--text-small);
    font-weight: 700;
    line-height: 1.3;
    text-align: center;
    overflow-wrap: anywhere;
  }

  /* The same colours as the full panel's status label. */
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

  .thumb {
    flex: none;
    display: grid;
    place-items: center;
    aspect-ratio: 16 / 9;
    padding: 2px;
    overflow: hidden;
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    background-size: cover;
    background-position: center;
  }

  /* Stacked on a phone (the operator collapsed the panel): one row. */
  @media (max-width: 700px) {
    .rail {
      flex-direction: row;
      flex-wrap: wrap;
      align-items: center;
      border-left: 0;
      border-top: 1px solid var(--line);
    }

    .thumb {
      display: none;
    }

    .group {
      flex-direction: row;
      padding-top: 0;
      border-top: 0;
    }
  }

  .thumb span {
    color: #fff;
    font-size: 8px;
    font-weight: 600;
    line-height: 1.3;
    text-align: center;
    overflow: hidden;
    display: -webkit-box;
    -webkit-line-clamp: 2;
    line-clamp: 2;
    -webkit-box-orient: vertical;
  }
</style>
