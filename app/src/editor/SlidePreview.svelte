<script lang="ts">
  // Live slide preview: the slides exactly as the operator screen will
  // build them (same Rust slide builder), updated while typing. Laid out
  // as in the design canvas ("Song editor" board, task 1d-05): slide-shaped
  // boxes in two columns, each with its number and section under it, and
  // a note when a line is too long to show at a good size.
  import { localDigits, t } from '../lib/i18n/i18n.svelte';
  import type { Slide } from '../lib/lyrics';
  import { sectionTitle } from '../operator/sectionTitle';
  import { LONG_LINE, visibleLength } from './warnings';

  interface Props {
    slides: Slide[];
    linesPerSlide: number;
  }

  let { slides, linesPerSlide = $bindable() }: Props = $props();

  /** A line too long for one row: the projector shows the slide's text small. */
  function small(slide: Slide): boolean {
    return slide.lines.some((line) => visibleLength(line.trim()) > LONG_LINE);
  }

  /** A sketch, not the fitted slide: fewer lines get larger text. */
  function size(slide: Slide): string {
    if (small(slide)) return '8px';
    const n = slide.lines.length;
    return n <= 2 ? '13px' : n <= 4 ? '10.5px' : '8.5px';
  }
</script>

<section class="preview">
  <div class="head">
    <h2>
      {slides.length === 0
        ? t('songEditor.onScreen')
        : `${t('songEditor.onScreen')} · ${
            slides.length === 1 ? t('songEditor.slideOne') : t('songEditor.preview', { n: localDigits(slides.length) })
          }`}
    </h2>
    <div class="lps" role="group" aria-labelledby="lps-label">
      <span id="lps-label">{t('display.linesPerSlide')}</span>
      <div class="segments">
        {#each [2, 4, 6] as n (n)}
          <button type="button" aria-pressed={linesPerSlide === n} onclick={() => (linesPerSlide = n)}>{localDigits(n)}</button>
        {/each}
      </div>
    </div>
  </div>
  {#if slides.length === 0}
    <div class="slides">
      <div class="empty">{t('songEditor.previewEmpty')}</div>
    </div>
  {:else}
    <ol class="slides">
      {#each slides as slide, i (i)}
        {@const isSmall = small(slide)}
        <li>
          <figure>
            <div class="slide" class:small={isSmall} style:font-size={size(slide)}>
              {#each slide.lines as line, j (j)}<div>{line}</div>{/each}
            </div>
            <figcaption>
              <span>{localDigits(i + 1)} · {sectionTitle(slide.sectionName, slide.sectionLabel)}</span>
              {#if isSmall}<span class="warn">{t('songEditor.textSmall')}</span>{/if}
            </figcaption>
          </figure>
        </li>
      {/each}
    </ol>
  {/if}
</section>

<style>
  .preview {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  .head {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-3);
  }

  h2 {
    margin: 0;
    font-size: var(--text-label);
    font-weight: 600;
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
    color: var(--text-muted);
  }

  .lps {
    margin-left: auto;
    display: flex;
    align-items: center;
    gap: var(--space-3);
    color: var(--text-muted);
    font-size: var(--text-small);
  }

  /* One joined control: the chosen number is filled amber. */
  .segments {
    display: flex;
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    overflow: hidden;
  }

  .segments button {
    width: 34px;
    height: 28px;
    background: var(--raised);
    color: var(--text);
    border: 0;
    font: inherit;
    font-size: var(--text-secondary);
    cursor: pointer;
  }

  .segments button + button {
    border-left: 1px solid var(--line-strong);
  }

  .segments [aria-pressed='true'] {
    background: var(--accent);
    color: var(--on-accent);
    font-weight: 700;
  }

  .slides {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(2, minmax(0, 1fr));
    gap: var(--space-4);
  }

  figure {
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-1);
  }

  .slide {
    aspect-ratio: 16 / 9;
    padding: 6%;
    display: flex;
    flex-direction: column;
    justify-content: center;
    overflow: hidden;
    background: var(--slide);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    color: #fff;
    text-align: center;
    font-weight: 600;
    line-height: 1.5;
    text-wrap: balance;
  }

  .slide.small {
    border-color: var(--accent);
  }

  figcaption {
    display: flex;
    justify-content: space-between;
    gap: var(--space-3);
    color: var(--text-muted);
    font-size: var(--text-small);
  }

  .warn {
    color: var(--accent);
  }

  .empty {
    aspect-ratio: 16 / 9;
    padding: 8%;
    display: flex;
    align-items: center;
    justify-content: center;
    border: 1px dashed var(--line-strong);
    border-radius: var(--radius-sm);
    color: var(--text-muted);
    text-align: center;
    font-size: var(--text-small);
  }
</style>
