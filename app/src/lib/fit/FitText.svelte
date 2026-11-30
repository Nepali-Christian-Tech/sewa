<script lang="ts">
  // Fits slide lines into the available box at the largest font size.
  // Each authored line stays on one row, unless letting long lines wrap
  // (balanced) makes the text much larger. See shouldWrap in fit.ts.
  import { largestFitting, shouldWrap } from './fit';

  interface Props {
    lines: string[];
    /** Operator's text size nudge. 1 is the fitted size. */
    scale?: number;
    /** Bible reference under the text, at about 45% size (docs/DESIGN.md section 3). */
    reference?: string | null;
    /** One romanized line per line, shown under it at about 60% size, or null. */
    roman?: string[] | null;
  }

  let { lines, scale = 1, reference = null, roman = null }: Props = $props();

  // Sizing is done directly on the element, not through Svelte state:
  // measuring needs to set the size many times before the final one.
  let area: HTMLDivElement;
  let text: HTMLDivElement;

  const MIN_SIZE = 12;

  function measureFits(size: number): boolean {
    text.style.fontSize = `${size}px`;
    return text.scrollHeight <= area.clientHeight && text.scrollWidth <= area.clientWidth;
  }

  function refit() {
    if (!area || !text) return;
    // A larger text size raises the cap but never passes what fits, so
    // text is never pushed off the screen. A smaller one scales down.
    const maxSize = Math.max(MIN_SIZE, Math.floor((area.clientHeight / 1.5) * Math.max(1, scale)));

    text.style.whiteSpace = 'nowrap';
    const oneRowSize = largestFitting(MIN_SIZE, maxSize, measureFits);
    text.style.whiteSpace = 'normal';
    const wrappedSize = largestFitting(MIN_SIZE, maxSize, measureFits);

    const wrapped = shouldWrap(oneRowSize, wrappedSize);
    const size = wrapped ? wrappedSize : oneRowSize;

    text.style.whiteSpace = wrapped ? 'normal' : 'nowrap';
    text.style.fontSize = `${Math.max(MIN_SIZE, Math.floor(size * Math.min(1, scale)))}px`;
  }

  // Refit when the lines or scale change. Reading them inside the effect
  // is what makes Svelte re-run it.
  $effect(() => {
    void lines;
    void scale;
    void reference;
    void roman;
    refit();
  });

  // Refit when the window resizes (fullscreen, moving to the projector)
  // and once the bundled fonts finish loading, since they change widths.
  $effect(() => {
    const observer = new ResizeObserver(() => refit());
    observer.observe(area);
    document.fonts.ready.then(() => refit());
    return () => observer.disconnect();
  });
</script>

<div class="area" bind:this={area}>
  <div class="text" bind:this={text}>
    {#each lines as line, i (i)}
      <div class="line">{line}</div>
      {#if roman?.[i]}<div class="roman">{roman[i]}</div>{/if}
    {/each}
    {#if reference}
      <!-- Inside .text, so fitting measures it with the verse. -->
      <div class="reference">{reference}</div>
    {/if}
  </div>
</div>

<style>
  .area {
    width: 100%;
    height: 100%;
    display: grid;
    align-content: center;
    overflow: hidden;
  }

  .text {
    width: 100%;
    text-align: center;
    font-weight: var(--weight-slide);
    line-height: var(--leading-slide);
    text-wrap: balance;
  }

  .roman {
    margin-bottom: 0.25em;
    font-size: 0.6em;
    font-weight: 500;
    opacity: 0.85;
  }

  .reference {
    margin-top: 0.5em;
    font-size: 0.45em;
    font-weight: 500;
    opacity: 0.85;
  }
</style>
