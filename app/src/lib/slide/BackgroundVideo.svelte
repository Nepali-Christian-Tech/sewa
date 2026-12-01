<script lang="ts">
  // A video background (task 2d-01): a file stored on this laptop, played
  // muted and looping behind the slide. `still` shows one paused frame
  // instead (the operator's preview), so an old CPU decodes one video only.
  //
  // The element stays the same while slides change, so Next never restarts
  // or reloads the video; only a different video id swaps it.
  import { videoUrl } from '../media/videos';

  interface Props {
    id: string;
    still?: boolean;
  }

  let { id, still = false }: Props = $props();

  let src = $state<string | null>(null);

  $effect(() => {
    let current = true;
    src = null;
    void videoUrl(id).then((url) => {
      if (current) src = url;
    });
    return () => {
      current = false;
    };
  });
</script>

{#if src}
  {#if still}
    <!-- #t=0.5: the frame half a second in, rather than a possibly black first one. -->
    <video class="video" src={`${src}#t=0.5`} muted playsinline preload="metadata" aria-hidden="true"></video>
  {:else}
    <video class="video" {src} muted loop autoplay playsinline aria-hidden="true"></video>
  {/if}
{/if}

<style>
  .video {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    object-fit: cover;
  }
</style>
