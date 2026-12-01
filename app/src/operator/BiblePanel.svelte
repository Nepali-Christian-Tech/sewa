<script lang="ts">
  // Bible panel: the middle panel for a passage (docs/DESIGN.md section 4).
  // Reference title, translation chip, the Display popover (verses per
  // slide, reference on slide, text size), previous and next chapter,
  // then the verse tiles.
  // Opening another chapter never changes the screen; clicking a tile does.
  // Task 2a-01: a second translation shown under the first, chosen here
  // and remembered on this device.
  import { t } from '../lib/i18n/i18n.svelte';
  import type { TranslationInfo } from '../lib/bible/types';
  import type { ListSettings } from '../lib/lists/types';
  import type { LiveController, LiveSlide } from './live.svelte';
  import DisplayPopover from './DisplayPopover.svelte';
  import SlideTiles from './SlideTiles.svelte';

  interface Props {
    live: LiveController;
    itemKey: string;
    title: string;
    translationName: string;
    /** Translations that can be shown second (not the passage's own). */
    translations: TranslationInfo[];
    /** The chosen second translation's id, or null for none. */
    second: string | null;
    onsecond: (id: string | null) => void;
    slides: LiveSlide[];
    labels: string[];
    settings: ListSettings;
    onsettings: (change: Partial<ListSettings>) => void;
    /** null hides the button (no chapter there). */
    onprevious: (() => void) | null;
    onnext: (() => void) | null;
  }

  let {
    live,
    itemKey,
    title,
    translationName,
    translations,
    second,
    onsecond,
    slides,
    labels,
    settings,
    onsettings,
    onprevious,
    onnext,
  }: Props = $props();
</script>

<header class="title-row">
  <div class="heading">
    <h1>{title}</h1>
    <span class="chip" title={t('bible.translation')}>{translationName}</span>
    {#if translations.length > 0}
      <label class="second">
        <span>{t('bible.secondTranslation')}</span>
        <select
          value={second ?? ''}
          onchange={(e) => onsecond(e.currentTarget.value === '' ? null : e.currentTarget.value)}
        >
          <option value="">{t('bible.secondNone')}</option>
          {#each translations as tr (tr.id)}
            <option value={tr.id} lang={tr.lang}>{tr.name}</option>
          {/each}
        </select>
      </label>
    {/if}
  </div>
  <DisplayPopover kind="bible" {settings} onchange={onsettings} />
</header>

<nav class="chapters" aria-label={title}>
  {#if onprevious}
    <button type="button" onclick={onprevious}>← {t('bible.previousChapter')}</button>
  {/if}
  {#if onnext}
    <button type="button" class="next" onclick={onnext}>{t('bible.nextChapter')} →</button>
  {/if}
</nav>

<SlideTiles {live} {itemKey} {slides} {labels} />

<style>
  .title-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: var(--space-4);
    flex-wrap: wrap;
  }

  .heading {
    display: flex;
    align-items: center;
    gap: var(--space-3);
    min-width: 0;
    flex-wrap: wrap;
  }

  .second {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--text-muted);
    font-size: var(--text-small);
  }

  .second select {
    height: var(--control-sm);
    padding: 0 var(--space-2);
    background: var(--raised);
    color: var(--text);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    font: inherit;
    font-size: var(--text-secondary);
  }

  h1 {
    margin: 0;
    font-size: var(--text-title);
    font-weight: 600;
  }

  .chip {
    padding: var(--space-1) var(--space-3);
    border: 1px solid var(--line-strong);
    border-radius: 999px;
    color: var(--text-muted);
    font-size: var(--text-small);
    white-space: nowrap;
  }

  button {
    height: var(--control-sm);
    padding: 0 var(--space-3);
    background: var(--raised);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    cursor: pointer;
    white-space: nowrap;
  }

  button:hover {
    border-color: var(--line-strong);
  }

  .chapters {
    display: flex;
    gap: var(--space-3);
  }

  .chapters .next {
    margin-left: auto;
  }
</style>
