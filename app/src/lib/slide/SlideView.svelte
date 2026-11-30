<script lang="ts">
  // Renders one live state: background, hide, and fitted text.
  // Used by the projector output and by the operator's live preview, so the
  // preview always shows exactly what the projector shows.
  import FitText from '../fit/FitText.svelte';
  import type { StateMessage } from '../live/messages';

  interface Props {
    state: StateMessage | null;
  }

  let { state }: Props = $props();

  const showText = $derived(state !== null && state.hide === 'none' && state.slide.lines.length > 0);
  const background = $derived(state === null || state.hide === 'black' ? '#000000' : state.background.value);
</script>

<div class="slide" style:background>
  {#if showText && state}
    <div class="safe">
      <FitText lines={state.slide.lines} scale={state.textScale} reference={state.slide.reference} />
    </div>
  {/if}
</div>

<style>
  .slide {
    position: absolute;
    inset: 0;
    overflow: hidden;
    color: #fff;
    transition: background-color 200ms ease;
  }

  /* About 6% safe margin on each side (docs/DESIGN.md section 3). */
  .safe {
    position: absolute;
    inset: 6% 6%;
    text-shadow: 0 2px 6px rgb(0 0 0 / 0.55);
  }
</style>
