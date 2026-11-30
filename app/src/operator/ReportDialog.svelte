<script lang="ts">
  // "Report a mistake" in a public song (task 1b-09). Sending goes to the
  // server, but it is never on the path between a click and a slide (hard
  // rule 1): the output keeps working whatever happens here.
  import { tick } from 'svelte';
  import { t } from '../lib/i18n/i18n.svelte';

  interface Props {
    /** Sends the note; resolves to 'sent', 'tooMany', or 'failed'. */
    onsend: (note: string) => Promise<'sent' | 'tooMany' | 'failed'>;
  }

  let { onsend }: Props = $props();

  let dialog: HTMLDialogElement;
  let title = $state('');
  let note = $state('');
  let phase = $state<'idle' | 'sending' | 'sent' | 'tooMany' | 'failed'>('idle');

  export async function open(songTitle: string) {
    title = songTitle;
    note = '';
    phase = 'idle';
    dialog.showModal();
    await tick();
    dialog.querySelector('textarea')?.focus();
  }

  async function send(event: SubmitEvent) {
    event.preventDefault();
    if (note.trim() === '' || phase === 'sending') return;
    phase = 'sending';
    phase = await onsend(note);
  }
</script>

<dialog bind:this={dialog} aria-labelledby="report-title">
  <form onsubmit={send}>
    <h2 id="report-title">{t('report.title', { title })}</h2>
    {#if phase === 'sent'}
      <p role="status">{t('report.sent')}</p>
      <div class="actions">
        <button type="button" class="primary" onclick={() => dialog.close()}>{t('common.close')}</button>
      </div>
    {:else}
      <p class="note">{t('report.intro')}</p>
      <label for="report-note">{t('report.note')}</label>
      <textarea id="report-note" bind:value={note} maxlength="1000" required></textarea>
      {#if phase === 'failed'}<p class="problem" role="alert">{t('report.failed')}</p>{/if}
      {#if phase === 'tooMany'}<p class="problem" role="alert">{t('report.tooMany')}</p>{/if}
      <div class="actions">
        <button type="button" onclick={() => dialog.close()}>{t('common.cancel')}</button>
        <button type="submit" class="primary" disabled={note.trim() === '' || phase === 'sending'}>
          {phase === 'sending' ? t('report.sending') : t('report.send')}
        </button>
      </div>
    {/if}
  </form>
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

  label {
    display: block;
    margin-bottom: var(--space-2);
    font-weight: 600;
  }

  textarea {
    width: 100%;
    height: 120px;
    padding: var(--space-3);
    background: var(--bg);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    font: inherit;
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

  button:disabled {
    opacity: 0.45;
  }
</style>
