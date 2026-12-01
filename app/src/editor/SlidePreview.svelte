<script lang="ts">
  // Live slide preview: the slides exactly as the operator screen will
  // build them (same Rust slide builder), updated while typing.
  import { localDigits, t } from '../lib/i18n/i18n.svelte';
  import type { Slide } from '../lib/lyrics';
  import { sectionTitle } from '../operator/sectionTitle';

  interface Props {
    slides: Slide[];
    linesPerSlide: number;
  }

  let { slides, linesPerSlide = $bindable() }: Props = $props();
</script>

<div class="preview">
  <div class="head">
    <span class="label">{t('songEditor.preview', { n: localDigits(slides.length) })}</span>
    <div class="lps" role="group" aria-label={t('display.linesPerSlide')}>
      {#each [2, 4, 6] as n (n)}
        <button type="button" aria-pressed={linesPerSlide === n} onclick={() => (linesPerSlide = n)}>{localDigits(n)}</button>
      {/each}
    </div>
  </div>
  {#if slides.length === 0}
    <p class="note">{t('songEditor.previewEmpty')}</p>
  {:else}
    <!-- Slide-shaped (16:9) boxes, so an editor sees how full each slide is.
         The projector fits the text itself; this is a sketch, not a fit. -->
    <ol class="slides">
      {#each slides as slide, i (i)}
        <li class="slide">
          <span class="section">{localDigits(i + 1)} · {sectionTitle(slide.sectionName, slide.sectionLabel)}</span>
          <span class="text">
            {#each slide.lines as line, j (j)}<span class="line">{line}</span>{/each}
          </span>
        </li>
      {/each}
    </ol>
  {/if}
</div>

<style>
  .preview {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    min-height: 0;
  }

  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .label {
    font-size: var(--text-label);
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
    color: var(--text-muted);
  }

  .lps {
    display: flex;
    gap: var(--space-1);
  }

  .lps button {
    width: var(--control-sm);
    height: 26px;
    background: var(--raised);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    cursor: pointer;
  }

  .lps [aria-pressed='true'] {
    border-color: var(--accent);
    color: var(--accent);
  }

  .slides {
    list-style: none;
    margin: 0;
    padding: 0;
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(190px, 1fr));
    gap: var(--space-3);
  }

  .slide {
    position: relative;
    aspect-ratio: 16 / 9;
    display: flex;
    flex-direction: column;
    padding: var(--space-2) var(--space-3);
    overflow: hidden;
    background: var(--slide);
    color: #fff;
    border-radius: var(--radius-md);
    font-size: 11px;
    line-height: 1.45;
  }

  .text {
    flex: 1;
    display: flex;
    flex-direction: column;
    justify-content: center;
    align-items: center;
    min-height: 0;
    text-align: center;
    font-weight: 600;
  }

  .section {
    color: rgb(255 255 255 / 0.7);
    font-size: 10.5px;
  }

  .note {
    margin: 0;
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }
</style>
