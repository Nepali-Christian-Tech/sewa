<script lang="ts">
  // Renders one live state: background, hide, and fitted text.
  // Used by the projector output and by the operator's live preview, so the
  // preview always shows exactly what the projector shows.
  import FitText from '../fit/FitText.svelte';
  import type { StateMessage } from '../live/messages';
  import TimerText from '../live/TimerText.svelte';
  import BackgroundVideo from './BackgroundVideo.svelte';
  import { backgroundImageUrl } from '../media/backgroundImages.svelte';
  import QrCode from '../qr/QrCode.svelte';
  import { t } from '../i18n/i18n.svelte';

  interface Props {
    state: StateMessage | null;
    /** The operator's preview: a video background shows one still frame (task 2d-01). */
    still?: boolean;
  }

  let { state, still = false }: Props = $props();

  const black = $derived(state === null || state.hide === 'black');
  const showText = $derived(state !== null && state.hide === 'none' && state.slide.lines.length > 0);
  // A built-in image by its path, or the church's own image (task 2d-02) once it is here.
  const image = $derived(
    black || !state
      ? null
      : state.background.type === 'image'
        ? state.background.value
        : state.background.type === 'custom'
          ? backgroundImageUrl(state.background.value)
          : null,
  );
  // A video background (task 2d-01) plays on this laptop only; other devices never receive one.
  const video = $derived(!black && state?.background.type === 'video' ? state.background.value : null);
  const color = $derived(black || !state || state.background.type !== 'color' ? '#000000' : state.background.value);
  // A message stays up through Clear text, but Black means a black screen.
  const message = $derived(!black && state?.message ? state.message : null);
  // The service timer (task 2c-03), when the operator chose to show it here; not on Black.
  // The follow-along QR code (task 2d-03), while the operator shows it; not on Black.
  const followQr = $derived(!black && state?.followQr ? state.followQr : null);
  const timer = $derived(!black && state?.timer?.onScreen ? state.timer : null);
</script>

<div class="slide" style:background-color={color}>
  {#if image}
    <!-- Dark overlay over images so white text stays readable (docs/DESIGN.md section 1). -->
    <div class="image" style:background-image={`url("${image}")`}></div>
    <div class="overlay"></div>
  {:else if video}
    <BackgroundVideo id={video} {still} />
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
  {#if timer}
    <div class="timer"><TimerText {timer} /></div>
  {/if}
  {#if followQr}
    <!-- Sized by the slide (cqh), so the preview shows it as the projector does. -->
    <div class="follow-qr">
      <div class="qr-box"><QrCode text={followQr.link} label={t('follow.scan')} size={400} /></div>
      <p>{t('follow.scan')}</p>
      <p class="follow-code">{followQr.code}</p>
    </div>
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

  /* The follow-along QR code (task 2d-03): on the right, over the slide. */
  .follow-qr {
    position: absolute;
    top: 50%;
    right: 4%;
    transform: translateY(-50%);
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 1.5cqh;
    padding: 2.5cqh;
    background: rgb(0 0 0 / 0.75);
    border-radius: 1.5cqh;
    font-size: clamp(8px, 3.4cqh, 44px);
    font-weight: 700;
    text-align: center;
  }

  .follow-qr p {
    margin: 0;
  }

  .qr-box {
    width: 42cqh;
    height: 42cqh;
  }

  .qr-box :global(svg) {
    width: 100%;
    height: 100%;
  }

  .follow-code {
    letter-spacing: 0.12em;
  }

  /* The timer, small in the top right corner, inside the safe margin. */
  .timer {
    position: absolute;
    top: 3%;
    right: 3%;
    padding: 0.15em 0.5em;
    background: rgb(0 0 0 / 0.6);
    border-radius: 0.3em;
    font-size: clamp(10px, 4cqh, 56px);
    font-weight: 700;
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
