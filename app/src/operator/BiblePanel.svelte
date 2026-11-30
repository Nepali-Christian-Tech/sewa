<script lang="ts">
  // Bible panel: the middle panel for a passage (docs/DESIGN.md section 4).
  // Reference title, translation chip, verses per slide, reference on
  // slide, previous and next chapter, then the verse tiles.
  // Opening another chapter never changes the screen; clicking a tile does.
  import { t } from '../lib/i18n/i18n.svelte';
  import type { LiveController, LiveSlide } from './live.svelte';
  import SlideTiles from './SlideTiles.svelte';

  interface Props {
    live: LiveController;
    itemKey: string;
    title: string;
    translationName: string;
    slides: LiveSlide[];
    labels: string[];
    versesPerSlide: number;
    showReference: boolean;
    /** null hides the button (no chapter there). */
    onprevious: (() => void) | null;
    onnext: (() => void) | null;
    onversesperslide: (n: number) => void;
    onshowreference: (on: boolean) => void;
  }

  let {
    live,
    itemKey,
    title,
    translationName,
    slides,
    labels,
    versesPerSlide,
    showReference,
    onprevious,
    onnext,
    onversesperslide,
    onshowreference,
  }: Props = $props();
</script>

<header class="title-row">
  <div class="heading">
    <h1>{title}</h1>
    <span class="chip" title={t('bible.translation')}>{translationName}</span>
  </div>
  <div class="tools">
    <div class="group" role="group" aria-label={t('bible.versesPerSlide')}>
      <span class="tool-label">{t('bible.versesPerSlide')}</span>
      {#each [1, 2, 3] as n (n)}
        <button type="button" aria-pressed={versesPerSlide === n} onclick={() => onversesperslide(n)}>{n}</button>
      {/each}
    </div>
    <label class="toggle">
      <input type="checkbox" checked={showReference} onchange={(e) => onshowreference(e.currentTarget.checked)} />
      {t('bible.showReference')}
    </label>
  </div>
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

  .tools {
    display: flex;
    align-items: center;
    gap: var(--space-6);
    flex-wrap: wrap;
  }

  .group {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }

  .tool-label {
    margin-right: var(--space-2);
    color: var(--text-muted);
    font-size: var(--text-secondary);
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

  [aria-pressed='true'] {
    border-color: var(--accent);
    color: var(--accent);
  }

  .toggle {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    color: var(--text-muted);
    font-size: var(--text-secondary);
    cursor: pointer;
  }

  .toggle input {
    accent-color: var(--accent);
  }

  .chapters {
    display: flex;
    gap: var(--space-3);
  }

  .chapters .next {
    margin-left: auto;
  }
</style>
