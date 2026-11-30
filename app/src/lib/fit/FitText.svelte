<script module lang="ts">
  import { FitCache } from './fit';

  // One cache for every FitText in this window (live preview, projector),
  // so stepping Back or a repeated chorus needs no measuring at all.
  const cache = new FitCache();
</script>

<script lang="ts">
  // Fits slide lines into the available box at the largest font size.
  // Each authored line stays on one row, unless letting long lines wrap
  // (balanced) makes the text much larger. The search is in fit.ts
  // (fitText); it needs only a few layouts per slide, which matters on
  // old laptops (CLAUDE.md hard rule 8).
  import { fitText, type Box } from './fit';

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

  /**
   * One layout: the space the text takes at `size`. Kept on one row, the
   * text is measured at its natural width (`max-content`): at full width
   * the browser would report the box's width while the text is narrower,
   * and the size could not be calculated from it.
   */
  function measure(size: number, wrap: boolean): Box {
    text.style.whiteSpace = wrap ? 'normal' : 'nowrap';
    text.style.width = wrap ? '100%' : 'max-content';
    text.style.fontSize = `${size}px`;
    return { width: text.scrollWidth, height: text.scrollHeight };
  }

  function refit() {
    if (!area || !text) return;
    const box: Box = { width: area.clientWidth, height: area.clientHeight };
    // A larger text size raises the cap but never passes what fits, so
    // text is never pushed off the screen. A smaller one scales down.
    const maxSize = Math.max(MIN_SIZE, Math.floor((box.height / 1.5) * Math.max(1, scale)));

    const key = JSON.stringify([lines, roman, reference, box.width, box.height, maxSize]);
    let fit = cache.get(key);
    if (!fit) {
      fit = fitText(box, MIN_SIZE, maxSize, measure);
      cache.set(key, fit);
    }

    text.style.whiteSpace = fit.wrap ? 'normal' : 'nowrap';
    text.style.width = '100%';
    text.style.fontSize = `${Math.max(MIN_SIZE, Math.floor(fit.size * Math.min(1, scale)))}px`;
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
    document.fonts.ready.then(() => {
      // Sizes measured with a fallback font are wrong once the real one is in.
      cache.clear();
      refit();
    });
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
