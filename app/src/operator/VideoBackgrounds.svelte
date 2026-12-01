<script lang="ts">
  // Video backgrounds in the live panel (task 2d-01): the videos stored on
  // this laptop as swatches, Add video, and remove (with a confirmation,
  // hard rule 6). Only the output window on this laptop plays them; other
  // screens show black.
  import { onMount } from 'svelte';
  import Icon from '../lib/icons/Icon.svelte';
  import { t, type MessageKey } from '../lib/i18n/i18n.svelte';
  import type { Background } from '../lib/live/messages';
  import { addVideo, listVideos, removeVideo, type AddVideoError, type VideoInfo } from '../lib/media/videos';
  import { BACKGROUNDS } from '../lib/slide/backgrounds';

  interface Props {
    background: Background;
    onbackground: (background: Background) => void;
  }

  let { background, onbackground }: Props = $props();

  let videos = $state<VideoInfo[]>([]);
  let adding = $state(false);
  let problem = $state<MessageKey | null>(null);
  let input: HTMLInputElement;

  const PROBLEMS: Record<AddVideoError, MessageKey> = {
    notVideo: 'video.notVideo',
    tooBig: 'video.tooBig',
    tooMany: 'video.tooMany',
    full: 'video.full',
  };

  onMount(() => {
    void refresh();
  });

  async function refresh() {
    videos = await listVideos();
  }

  async function chosen(event: Event) {
    const file = (event.currentTarget as HTMLInputElement).files?.[0];
    input.value = ''; // the same file can be chosen again
    if (!file) return;
    adding = true;
    problem = null;
    const result = await addVideo(file);
    adding = false;
    if ('error' in result) {
      problem = PROBLEMS[result.error];
      return;
    }
    await refresh();
    onbackground({ type: 'video', value: result.id });
  }

  async function remove(video: VideoInfo) {
    if (!window.confirm(t('video.removeConfirm', { name: video.name }))) return;
    // The screen never goes to a missing video: back to the first colour first.
    if (background.type === 'video' && background.value === video.id) onbackground(BACKGROUNDS[0]!.background);
    await removeVideo(video.id);
    await refresh();
  }
</script>

<div class="videos">
  {#each videos as video (video.id)}
    {@const isChosen = background.type === 'video' && background.value === video.id}
    <span class="item">
      <button
        type="button"
        class="swatch"
        class:chosen={isChosen}
        aria-pressed={isChosen}
        aria-label={t('video.use', { name: video.name })}
        title={video.name}
        onclick={() => onbackground({ type: 'video', value: video.id })}><Icon name="video" /></button
      >
      <button
        type="button"
        class="remove"
        aria-label={t('video.remove', { name: video.name })}
        title={t('video.remove', { name: video.name })}
        onclick={() => void remove(video)}><Icon name="close" size={12} /></button
      >
    </span>
  {/each}
  <button type="button" class="add" disabled={adding} onclick={() => input.click()}>
    <Icon name="plus" size={16} />
    {adding ? t('video.adding') : t('video.add')}
  </button>
  <input bind:this={input} type="file" accept="video/*" hidden onchange={chosen} />
</div>
{#if problem}<p class="problem" role="alert">{t(problem)}</p>{/if}

<style>
  .videos {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: var(--space-3);
    margin-top: var(--space-3);
  }

  .item {
    position: relative;
  }

  .swatch {
    display: grid;
    place-items: center;
    width: 100%;
    aspect-ratio: 16 / 9;
    background: #1d2229;
    color: #c8cdd3;
    border: 2px solid var(--line-strong);
    border-radius: var(--radius-sm);
    cursor: pointer;
  }

  .swatch.chosen {
    border-color: var(--accent);
    outline: 2px solid var(--accent);
    outline-offset: 1px;
  }

  .remove {
    position: absolute;
    top: -6px;
    right: -6px;
    display: grid;
    place-items: center;
    width: 20px;
    height: 20px;
    padding: 0;
    background: var(--raised);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: 50%;
    cursor: pointer;
  }

  .add {
    grid-column: span 2;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    gap: var(--space-2);
    min-height: var(--control-sm);
    background: var(--raised);
    border: 1px dashed var(--line-strong);
    border-radius: var(--radius-sm);
    font-size: var(--text-secondary);
    cursor: pointer;
  }

  .problem {
    margin: var(--space-2) 0 0;
    color: var(--danger);
    font-size: var(--text-secondary);
  }
</style>
