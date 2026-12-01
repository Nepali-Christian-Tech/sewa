<script lang="ts">
  // Display popover (docs/DESIGN.md section 2): how slides are built and
  // sized. For a song: lines per slide, text size, romanized lines. For a
  // Bible passage: verses per slide, reference on slide, text size.
  // Settings belong to the service list, so they apply to the whole service.
  import { localDigits, t } from '../lib/i18n/i18n.svelte';
  import type { ListSettings } from '../lib/lists/types';

  interface Props {
    kind: 'song' | 'bible';
    settings: ListSettings;
    onchange: (change: Partial<ListSettings>) => void;
    /**
     * Moving a song's chords for this service (task 2c-01): the steps, the
     * key as sung (or the steps, with no key written), and the change.
     * Missing when the song has no chords or is not in the service list.
     */
    transpose?: { steps: number; shown: string; onchange: (steps: number) => void } | null;
  }

  let { kind, settings, onchange, transpose = null }: Props = $props();

  const SCALE_MIN = 0.6;
  const SCALE_MAX = 1.6;
  const SCALE_STEP = 0.1;

  let open = $state(false);
  let wrap: HTMLDivElement;

  /** Round so repeated steps do not drift (0.1 + 0.2 is not 0.3 in floating point). */
  const roundScale = (n: number) => Math.round(Math.min(SCALE_MAX, Math.max(SCALE_MIN, n)) * 10) / 10;
  const percent = $derived(localDigits(Math.round(settings.textScale * 100)));

  function nudge(delta: number) {
    onchange({ textScale: roundScale(settings.textScale + delta) });
  }

  function onFocusOut(event: FocusEvent) {
    if (!wrap.contains(event.relatedTarget as Node | null)) open = false;
  }

  function onKeydown(event: KeyboardEvent) {
    if (event.key === 'Escape' && open) {
      event.preventDefault();
      event.stopPropagation();
      open = false;
      wrap.querySelector<HTMLButtonElement>('.display-btn')?.focus();
    }
  }
</script>

<div class="wrap" bind:this={wrap} onfocusout={onFocusOut} onkeydown={onKeydown} role="presentation">
  <button
    type="button"
    class="display-btn"
    aria-haspopup="true"
    aria-expanded={open}
    onclick={() => (open = !open)}>{t('display.button')}</button
  >

  {#if open}
    <div class="popover" role="group" aria-label={t('display.button')}>
      {#if kind === 'song'}
        <div class="row" role="group" aria-label={t('display.linesPerSlide')}>
          <span class="label">{t('display.linesPerSlide')}</span>
          <div class="buttons">
            {#each [2, 4, 6] as n (n)}
              <button type="button" aria-pressed={settings.linesPerSlide === n} onclick={() => onchange({ linesPerSlide: n })}
                >{localDigits(n)}</button
              >
            {/each}
          </div>
        </div>
      {:else}
        <div class="row" role="group" aria-label={t('bible.versesPerSlide')}>
          <span class="label">{t('bible.versesPerSlide')}</span>
          <div class="buttons">
            {#each [1, 2, 3] as n (n)}
              <button type="button" aria-pressed={settings.versesPerSlide === n} onclick={() => onchange({ versesPerSlide: n })}
                >{localDigits(n)}</button
              >
            {/each}
          </div>
        </div>
      {/if}

      <div class="row" role="group" aria-label={t('display.textSize')}>
        <span class="label">{t('display.textSize')}</span>
        <div class="buttons">
          <button
            type="button"
            aria-label={t('display.smaller')}
            title={t('display.smaller')}
            disabled={settings.textScale <= SCALE_MIN}
            onclick={() => nudge(-SCALE_STEP)}>A−</button
          >
          <button
            type="button"
            class="size"
            title={t('display.resetSize')}
            aria-label={`${t('display.resetSize')} (${percent}%)`}
            onclick={() => onchange({ textScale: 1 })}>{percent}%</button
          >
          <button
            type="button"
            aria-label={t('display.larger')}
            title={t('display.larger')}
            disabled={settings.textScale >= SCALE_MAX}
            onclick={() => nudge(SCALE_STEP)}>A+</button
          >
        </div>
      </div>

      {#if kind === 'song' && transpose}
        <div class="row" role="group" aria-label={t('display.chords')}>
          <span class="label">{t('display.chords')}</span>
          <div class="buttons">
            <button
              type="button"
              aria-label={t('display.down')}
              title={t('display.down')}
              disabled={transpose.steps <= -11}
              onclick={() => transpose?.onchange(transpose.steps - 1)}>−</button
            >
            <button
              type="button"
              class="size"
              title={t('display.resetKey')}
              aria-label={`${t('display.resetKey')} (${transpose.shown})`}
              onclick={() => transpose?.onchange(0)}>{transpose.shown}</button
            >
            <button
              type="button"
              aria-label={t('display.up')}
              title={t('display.up')}
              disabled={transpose.steps >= 11}
              onclick={() => transpose?.onchange(transpose.steps + 1)}>+</button
            >
          </div>
        </div>
      {/if}

      {#if kind === 'song'}
        <label class="toggle">
          <input type="checkbox" checked={settings.showRoman} onchange={(e) => onchange({ showRoman: e.currentTarget.checked })} />
          {t('display.roman')}
        </label>
      {:else}
        <label class="toggle">
          <input
            type="checkbox"
            checked={settings.showReference}
            onchange={(e) => onchange({ showReference: e.currentTarget.checked })}
          />
          {t('bible.showReference')}
        </label>
      {/if}
    </div>
  {/if}
</div>

<style>
  .wrap {
    position: relative;
  }

  button {
    height: var(--control-sm);
    min-width: var(--control-sm);
    padding: 0 var(--space-3);
    background: var(--raised);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    cursor: pointer;
    white-space: nowrap;
  }

  button:hover:not(:disabled) {
    border-color: var(--line-strong);
  }

  button:disabled {
    opacity: 0.45;
    cursor: default;
  }

  .display-btn[aria-expanded='true'],
  [aria-pressed='true'] {
    border-color: var(--accent);
    color: var(--accent);
  }

  .popover {
    position: absolute;
    top: calc(100% + var(--space-2));
    right: 0;
    z-index: 15;
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
    width: max-content;
    min-width: 260px;
    padding: var(--space-6);
    background: var(--panel);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-lg);
    box-shadow: 0 12px 32px rgb(0 0 0 / 0.5);
  }

  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
  }

  .label {
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  .buttons {
    display: flex;
    gap: var(--space-2);
  }

  .size {
    min-width: 64px;
  }

  .toggle {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    font-size: var(--text-secondary);
    cursor: pointer;
  }

  .toggle input {
    accent-color: var(--accent);
  }
</style>
