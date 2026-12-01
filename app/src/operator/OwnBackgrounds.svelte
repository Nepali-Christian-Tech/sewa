<script lang="ts">
  // The church's own backgrounds in the live panel: images (task 2d-02),
  // shown on every screen, and videos (task 2d-01), played only by the
  // output window on this laptop. Swatches for those stored here, Add image,
  // Add video, and remove (with a confirmation, hard rule 6).
  import { onMount } from 'svelte';
  import Icon from '../lib/icons/Icon.svelte';
  import { t, type MessageKey } from '../lib/i18n/i18n.svelte';
  import type { Background } from '../lib/live/messages';
  import { addImage, listImages, removeImage, storedImageUrl, type AddImageError } from '../lib/media/images';
  import { addVideo, listVideos, removeVideo, type AddVideoError } from '../lib/media/videos';
  import { BACKGROUNDS } from '../lib/slide/backgrounds';

  interface Props {
    background: Background;
    onbackground: (background: Background) => void;
  }

  let { background, onbackground }: Props = $props();

  interface Own {
    kind: 'custom' | 'video';
    id: string;
    name: string;
    /** A thumbnail, for images. */
    thumb: string | null;
  }

  let owned = $state<Own[]>([]);
  let adding = $state<'custom' | 'video' | null>(null);
  let problem = $state<MessageKey | null>(null);
  let imageInput: HTMLInputElement;
  let videoInput: HTMLInputElement;

  const PROBLEMS: Record<AddVideoError | AddImageError, MessageKey> = {
    notVideo: 'video.notVideo',
    tooBig: 'video.tooBig',
    tooMany: 'video.tooMany',
    full: 'video.full',
    notImage: 'ownImage.notImage',
    unreadable: 'ownImage.unreadable',
  };

  onMount(() => {
    void refresh();
  });

  async function refresh() {
    const [images, videos] = await Promise.all([listImages(), listVideos()]);
    const thumbs = await Promise.all(images.map((i) => storedImageUrl(i.id)));
    owned = [
      ...images.map((i, n) => ({ kind: 'custom' as const, id: i.id, name: i.name, thumb: thumbs[n] ?? null })),
      ...videos.map((v) => ({ kind: 'video' as const, id: v.id, name: v.name, thumb: null })),
    ];
  }

  async function chosen(kind: 'custom' | 'video', event: Event) {
    const target = event.currentTarget as HTMLInputElement;
    const file = target.files?.[0];
    target.value = ''; // the same file can be chosen again
    if (!file) return;
    adding = kind;
    problem = null;
    const result = kind === 'custom' ? await addImage(file) : await addVideo(file);
    adding = null;
    if ('error' in result) {
      problem = PROBLEMS[result.error];
      return;
    }
    await refresh();
    onbackground({ type: kind, value: result.id });
  }

  async function remove(item: Own) {
    const key = item.kind === 'custom' ? 'ownImage.removeConfirm' : 'video.removeConfirm';
    if (!window.confirm(t(key, { name: item.name }))) return;
    // The screen never goes to a missing background: back to the first colour first.
    if (background.type === item.kind && background.value === item.id) onbackground(BACKGROUNDS[0]!.background);
    if (item.kind === 'custom') await removeImage(item.id);
    else await removeVideo(item.id);
    await refresh();
  }
</script>

<div class="own">
  {#each owned as item (item.id)}
    {@const isChosen = background.type === item.kind && background.value === item.id}
    <span class="item">
      <button
        type="button"
        class="swatch"
        class:chosen={isChosen}
        aria-pressed={isChosen}
        aria-label={t(item.kind === 'custom' ? 'ownImage.use' : 'video.use', { name: item.name })}
        title={item.name}
        style:background-image={item.thumb ? `url("${item.thumb}")` : undefined}
        onclick={() => onbackground({ type: item.kind, value: item.id })}
        >{#if item.kind === 'video'}<Icon name="video" />{/if}</button
      >
      <button
        type="button"
        class="remove"
        aria-label={t(item.kind === 'custom' ? 'ownImage.remove' : 'video.remove', { name: item.name })}
        title={t(item.kind === 'custom' ? 'ownImage.remove' : 'video.remove', { name: item.name })}
        onclick={() => void remove(item)}><Icon name="close" size={12} /></button
      >
    </span>
  {/each}
</div>
<div class="adds">
  <button type="button" class="add" disabled={adding !== null} onclick={() => imageInput.click()}>
    <Icon name="image" size={16} />
    {adding === 'custom' ? t('video.adding') : t('ownImage.add')}
  </button>
  <button type="button" class="add" disabled={adding !== null} onclick={() => videoInput.click()}>
    <Icon name="video" size={16} />
    {adding === 'video' ? t('video.adding') : t('video.add')}
  </button>
  <input bind:this={imageInput} type="file" accept="image/*" hidden onchange={(e) => chosen('custom', e)} />
  <input bind:this={videoInput} type="file" accept="video/*" hidden onchange={(e) => chosen('video', e)} />
</div>
{#if problem}<p class="problem" role="alert">{t(problem)}</p>{/if}

<style>
  .own {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: var(--space-3);
  }

  .own:not(:empty) {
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
    background-color: #1d2229;
    background-size: cover;
    background-position: center;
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

  .adds {
    display: flex;
    gap: var(--space-3);
    margin-top: var(--space-3);
  }

  .add {
    flex: 1;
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
