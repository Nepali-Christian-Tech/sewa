<script lang="ts">
  // Opening a shared list's link (#list=<id>, task 1c-01): what it holds,
  // how many songs this device lacks, and "Add to my lists". Nothing is
  // added without the press.
  import { tick } from 'svelte';
  import { localDigits, t } from '../lib/i18n/i18n.svelte';
  import type { SharedList } from '../lib/lists/share';

  interface Props {
    /** Is this song in the library or on this device? */
    hasSong: (songId: string) => boolean;
    onadd: (list: SharedList) => void;
  }

  let { hasSong, onadd }: Props = $props();

  let dialog: HTMLDialogElement;
  let phase = $state<'loading' | 'ready' | 'notFound' | 'failed'>('loading');
  let shared = $state.raw<SharedList | null>(null);

  const missing = $derived(shared?.items.filter((i) => i.type === 'song' && !hasSong(i.songId)).length ?? 0);

  export function loading() {
    phase = 'loading';
    shared = null;
    if (!dialog.open) dialog.showModal();
  }

  export async function show(list: SharedList) {
    shared = list;
    phase = 'ready';
    if (!dialog.open) dialog.showModal();
    await tick();
    dialog.querySelector<HTMLButtonElement>('.primary')?.focus();
  }

  export function fail(notFound: boolean) {
    phase = notFound ? 'notFound' : 'failed';
    if (!dialog.open) dialog.showModal();
  }

  function add() {
    if (shared) onadd(shared);
    dialog.close();
  }
</script>

<dialog bind:this={dialog} aria-labelledby="received-title">
  <h2 id="received-title">{t('received.title')}</h2>
  {#if phase === 'loading'}
    <p role="status">{t('received.loading')}</p>
  {:else if phase === 'notFound'}
    <p class="problem" role="alert">{t('received.notFound')}</p>
  {:else if phase === 'failed'}
    <p class="problem" role="alert">{t('received.failed')}</p>
  {:else if shared}
    <p>
      {t('received.summary', {
        title: shared.title,
        date: localDigits(shared.date),
        n: localDigits(shared.items.length),
      })}
    </p>
    {#if missing > 0}<p class="note">{t('received.missing', { n: localDigits(missing) })}</p>{/if}
  {/if}
  <div class="actions">
    <button type="button" onclick={() => dialog.close()}>
      {phase === 'ready' ? t('common.cancel') : t('common.close')}
    </button>
    {#if phase === 'ready'}
      <button type="button" class="primary" onclick={add}>{t('received.add')}</button>
    {/if}
  </div>
</dialog>

<style>
  dialog {
    width: min(480px, calc(100vw - 32px));
    padding: var(--space-8);
    background: var(--panel);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-lg);
  }

  dialog::backdrop {
    background: rgb(0 0 0 / 0.6);
  }

  h2 {
    margin: 0 0 var(--space-3);
    font-size: var(--text-title);
  }

  .note {
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  .problem {
    color: var(--danger);
    font-weight: 600;
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-3);
    margin-top: var(--space-4);
  }

  button {
    height: var(--control-md);
    padding: 0 var(--space-6);
    background: var(--raised);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    font-weight: 700;
    cursor: pointer;
  }

  .primary {
    background: var(--accent);
    color: var(--on-accent);
    border-color: var(--accent);
  }
</style>
