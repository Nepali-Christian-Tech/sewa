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

  const black = $derived(state === null || state.hide === 'black');
  const showText = $derived(state !== null && state.hide === 'none' && state.slide.lines.length > 0);
  const image = $derived(!black && state?.background.type === 'image' ? state.background.value : null);
  const color = $derived(black || !state || state.background.type === 'image' ? '#000000' : state.background.value);
  // A message stays up through Clear text, but Black means a black screen.
  const message = $derived(!black && state?.message ? state.message : null);
</script>

<div class="slide" style:background-color={color}>
  {#if image}
    <!-- Dark overlay over images so white text stays readable (docs/DESIGN.md section 1). -->
    <div class="image" style:background-image={`url("${image}")`}></div>
    <div class="overlay"></div>
  {/if}
  {#if showText && state}
    <!-- With a message up, the text refits above it instead of under it. -->
    <div class="safe" class:above-message={message !== null}>
      <FitText
        lines={state.slide.lines}
        roman={state.slide.roman}
        scale={state.textScale}
        reference={state.slide.reference}
      />
    </div>
  {/if}
  {#if message}
    <div class="message" role="status">{message}</div>
  {/if}
</div>

<style>
  .slide {
    position: absolute;
    inset: 0;
    overflow: hidden;
    /* Lets the message size itself by the slide's height (cqh units). */
    container-type: size;
    color: #fff;
    transition: background-color 200ms ease;
  }

  .image,
  .overlay {
    position: absolute;
    inset: 0;
  }

  .image {
    background-size: cover;
    background-position: center;
  }

  .overlay {
    background: rgb(0 0 0 / 0.45);
  }

  /* A notice along the bottom, over the slide. Sized to the slide, not the
     window, so the preview shows it the same way the projector does. */
  .message {
    position: absolute;
    left: 4%;
    right: 4%;
    bottom: 4%;
    padding: 0.6em 1em;
    background: rgb(0 0 0 / 0.75);
    border-left: 0.3em solid var(--accent);
    border-radius: 0.3em;
    font-size: clamp(10px, 3.2cqh, 48px);
    font-weight: 600;
    line-height: 1.3;
    text-align: center;
  }

  /* About 6% safe margin on each side (docs/DESIGN.md section 3). */
  .safe {
    position: absolute;
    inset: 6% 6%;
    text-shadow: 0 2px 6px rgb(0 0 0 / 0.55);
  }

  .safe.above-message {
    bottom: 20%;
  }
</style>
