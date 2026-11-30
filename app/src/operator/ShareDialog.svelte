<script lang="ts">
  // Share a service list by link (task 1c-01). The list is sent to the
  // server only when "Make a link" is pressed; songs only on this device
  // go as their title (lib/lists/share.ts). Never on the presenting path.
  import { tick } from 'svelte';
  import { localDigits, t } from '../lib/i18n/i18n.svelte';
  import type { ApiClient } from '../lib/api/client';
  import { shareLink, whatsappLink, type SharedList } from '../lib/lists/share';

  interface Props {
    api: ApiClient;
  }

  let { api }: Props = $props();

  let dialog: HTMLDialogElement;
  let shared = $state.raw<SharedList | null>(null);
  let phase = $state<'ready' | 'making' | 'made' | 'failed' | 'tooMany'>('ready');
  let link = $state('');
  let copied = $state(false);

  const deviceCount = $derived(
    shared?.items.filter((i) => i.type === 'song' && i.library === 'device').length ?? 0,
  );
  const message = $derived(
    shared ? t('share.message', { title: shared.title, date: localDigits(shared.date), link }) : '',
  );
  const canShare = typeof navigator !== 'undefined' && 'share' in navigator;

  export async function open(list: SharedList) {
    shared = list;
    phase = 'ready';
    link = '';
    copied = false;
    dialog.showModal();
    await tick();
    dialog.querySelector<HTMLButtonElement>('.primary')?.focus();
  }

  async function make() {
    if (!shared) return;
    phase = 'making';
    const result = await api.shareList(shared);
    if (!result.ok) {
      phase = result.error === 'too_many_attempts' ? 'tooMany' : 'failed';
      return;
    }
    link = shareLink(location.href, result.data.id);
    phase = 'made';
    await tick();
    dialog.querySelector<HTMLInputElement>('#share-link')?.select();
  }

  async function copy() {
    try {
      await navigator.clipboard.writeText(link);
    } catch {
      // Older browsers: select the text so Ctrl+C works.
      dialog.querySelector<HTMLInputElement>('#share-link')?.select();
    }
    copied = true;
  }

  async function shareSheet() {
    try {
      await navigator.share({ title: shared?.title, text: message });
    } catch {
      // Closed by the user: nothing to do.
    }
  }
</script>

<dialog bind:this={dialog} aria-labelledby="share-title">
  {#if shared}
    <h2 id="share-title">{t('share.title', { title: shared.title })}</h2>
    <p class="note">{t('share.intro')}</p>
    {#if deviceCount > 0}<p class="note">{t('share.deviceSongs', { n: localDigits(deviceCount) })}</p>{/if}

    {#if phase === 'made'}
      <label for="share-link">{t('share.link')}</label>
      <div class="row">
        <input id="share-link" readonly value={link} onfocus={(e) => e.currentTarget.select()} />
        <button type="button" onclick={copy}>{t('share.copy')}</button>
      </div>
      {#if copied}<p class="note" role="status">{t('share.copied')}</p>{/if}
      <div class="actions">
        <a class="button" href={whatsappLink(message)} target="_blank" rel="noopener">{t('share.whatsapp')}</a>
        {#if canShare}<button type="button" onclick={shareSheet}>{t('share.more')}</button>{/if}
        <button type="button" class="primary" onclick={() => dialog.close()}>{t('common.close')}</button>
      </div>
    {:else}
      {#if phase === 'failed'}<p class="problem" role="alert">{t('share.failed')}</p>{/if}
      {#if phase === 'tooMany'}<p class="problem" role="alert">{t('share.tooMany')}</p>{/if}
      <div class="actions">
        <button type="button" onclick={() => dialog.close()}>{t('common.cancel')}</button>
        <button type="button" class="primary" disabled={phase === 'making'} onclick={make}>
          {phase === 'making' ? t('share.making') : t('share.create')}
        </button>
      </div>
    {/if}
  {/if}
</dialog>

<style>
  dialog {
    width: min(520px, calc(100vw - 32px));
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

  label {
    display: block;
    margin: var(--space-3) 0 var(--space-2);
    font-weight: 600;
  }

  .row {
    display: flex;
    gap: var(--space-3);
  }

  input {
    flex: 1;
    min-width: 0;
    height: var(--control-md);
    padding: 0 var(--space-3);
    background: var(--bg);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    font: inherit;
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    flex-wrap: wrap;
    gap: var(--space-3);
    margin-top: var(--space-4);
  }

  button,
  .button {
    display: inline-flex;
    align-items: center;
    height: var(--control-md);
    padding: 0 var(--space-6);
    background: var(--raised);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    font-weight: 700;
    text-decoration: none;
    cursor: pointer;
  }

  .primary {
    background: var(--accent);
    color: var(--on-accent);
    border-color: var(--accent);
  }

  button:disabled {
    opacity: 0.45;
  }
</style>
