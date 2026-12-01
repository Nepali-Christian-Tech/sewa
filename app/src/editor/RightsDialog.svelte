<script lang="ts">
  // "Set copyright…" on chosen shared-library songs (task 1d-08). Three
  // steps: the form; a check that asks the server what would change (a dry
  // run, nothing saved), which is the confirmation; then the save, all
  // songs in one go. Songs that already have a copyright line are left
  // alone unless "all chosen songs" is picked.
  import { localDigits, t } from '../lib/i18n/i18n.svelte';
  import type { ApiClient, DetailsResult } from '../lib/api/client';
  import { emptyDetailsChange, isEmptyChange, toServerChange, type DetailsChange } from './bulkDetails';
  import { errorText } from './errors';

  interface Props {
    api: ApiClient;
    /** The chosen songs. */
    ids: string[];
    /** Trusted editors publish; others send for approval. */
    trusted: boolean;
    /** After a save, so the list can reload. */
    onsaved: (result: DetailsResult) => void;
    /** "Publish them now…": the changed songs. */
    onpublish: (ids: string[]) => void;
  }

  let { api, ids, trusted, onsaved, onpublish }: Props = $props();

  let dialog = $state<HTMLDialogElement>();
  let change = $state<DetailsChange>(emptyDetailsChange());
  let onlyMissing = $state(true);
  type Step = 'form' | 'checking' | 'preview' | 'saving' | 'done';
  let step = $state<Step>('form');
  let preview = $state.raw<DetailsResult | null>(null);
  let saved = $state.raw<DetailsResult | null>(null);
  let problem = $state<string | null>(null);

  /** Opens the dialog with an empty form. */
  export function open() {
    change = emptyDetailsChange();
    onlyMissing = true;
    step = 'form';
    preview = null;
    saved = null;
    problem = null;
    dialog?.showModal();
  }

  async function send(dryRun: boolean) {
    problem = null;
    return api.setDetails({ ids, change: toServerChange(change), onlyMissing, dryRun });
  }

  async function check(event: SubmitEvent) {
    event.preventDefault();
    step = 'checking';
    const result = await send(true);
    if (result.ok) {
      preview = result.data;
      step = 'preview';
    } else {
      problem = errorText(result);
      step = 'form';
    }
  }

  async function save() {
    step = 'saving';
    const result = await send(false);
    if (result.ok) {
      saved = result.data;
      step = 'done';
      onsaved(result.data);
    } else {
      // Nothing was saved: the server saves all songs or none.
      problem = errorText(result);
      step = 'preview';
    }
  }

  function publishNow() {
    const changed = (saved?.changed ?? []).map((s) => s.id);
    dialog?.close();
    onpublish(changed);
  }
</script>

<dialog bind:this={dialog} aria-labelledby="rights-title" class="rights-dialog">
  <h2 id="rights-title">{t('rights.title', { n: localDigits(ids.length) })}</h2>
  {#if problem}<p class="problem" role="alert">{problem}</p>{/if}

  {#if step === 'form' || step === 'checking'}
    <form onsubmit={check}>
      <p class="note">{t('bulk.detailsNote')}</p>
      <label>
        {t('songEditor.copyright')}
        <input bind:value={change.copyright} autocomplete="off" />
      </label>
      <label>
        {t('songEditor.license')}
        <select bind:value={change.license}>
          <option value="keep">{t('bulk.keepLicense')}</option>
          <option value="permission">{t('songEditor.licensePermission')}</option>
          <option value="public-domain">{t('songEditor.licensePublicDomain')}</option>
          <option value="unknown">{t('songEditor.licenseUnknown')}</option>
        </select>
      </label>
      <label>
        {t('songEditor.authors')}
        <input bind:value={change.authors} autocomplete="off" />
      </label>
      <label>
        {t('songEditor.songbook')}
        <input bind:value={change.songbook} autocomplete="off" />
      </label>
      <fieldset>
        <legend>{t('rights.which')}</legend>
        <label class="choice"
          ><input type="radio" name="rights-which" value={true} bind:group={onlyMissing} />{t('rights.onlyMissing')}</label
        >
        <label class="choice"
          ><input type="radio" name="rights-which" value={false} bind:group={onlyMissing} />{t('rights.replace')}</label
        >
      </fieldset>
      <div class="dialog-buttons">
        <button type="button" class="plain-btn" onclick={() => dialog?.close()}>{t('common.cancel')}</button>
        <button type="submit" disabled={step === 'checking' || isEmptyChange(change)}>
          {step === 'checking' ? t('rights.checking') : t('rights.check')}
        </button>
      </div>
    </form>
  {:else if preview && (step === 'preview' || step === 'saving')}
    <!-- What will happen, before anything is saved (hard rule 6). -->
    <ul class="summary" role="status">
      <li class="strong">{t('rights.willChange', { n: localDigits(preview.changed.length) })}</li>
      {#if preview.kept.length > 0}<li>{t('rights.kept', { n: localDigits(preview.kept.length) })}</li>{/if}
      {#if preview.same.length > 0}<li>{t('rights.same', { n: localDigits(preview.same.length) })}</li>{/if}
      {#if preview.notFound.length > 0}<li>{t('rights.notFound', { n: localDigits(preview.notFound.length) })}</li>{/if}
    </ul>
    {#if preview.changed.length > 0}
      <p class="note">{t('rights.versionNote')}</p>
    {/if}
    <div class="dialog-buttons">
      <button type="button" class="plain-btn" disabled={step === 'saving'} onclick={() => (step = 'form')}
        >{t('rights.back')}</button
      >
      {#if preview.changed.length > 0}
        <button type="button" disabled={step === 'saving'} onclick={save}>
          {step === 'saving' ? t('rights.saving') : t('rights.save', { n: localDigits(preview.changed.length) })}
        </button>
      {/if}
    </div>
  {:else if step === 'done' && saved}
    <p role="status">
      {saved.changed.length > 0 ? t('rights.done', { n: localDigits(saved.changed.length) }) : t('rights.nothing')}
    </p>
    <div class="dialog-buttons">
      <button type="button" class="plain-btn" onclick={() => dialog?.close()}>{t('common.close')}</button>
      {#if saved.changed.length > 0}
        <button type="button" onclick={publishNow}>{trusted ? t('bulk.publish') : t('bulk.submit')}</button>
      {/if}
    </div>
  {/if}
</dialog>

<style>
  .rights-dialog {
    width: min(520px, calc(100vw - 32px));
    max-height: calc(100vh - 48px);
    padding: var(--space-8);
    background: var(--panel);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-lg);
  }

  .rights-dialog::backdrop {
    background: rgb(0 0 0 / 0.6);
  }

  h2 {
    margin: 0 0 var(--space-4);
    font-size: var(--text-title);
  }

  form {
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }

  .note {
    margin: 0;
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  label {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    font-weight: 600;
    font-size: var(--text-secondary);
  }

  input:not([type='radio']),
  select {
    height: var(--control-md);
    padding: 0 var(--space-4);
    background: var(--bg);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    font: inherit;
    font-weight: 400;
  }

  fieldset {
    margin: 0;
    padding: 0;
    border: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  legend {
    margin-bottom: var(--space-2);
    font-weight: 600;
    font-size: var(--text-secondary);
  }

  .choice {
    flex-direction: row;
    align-items: center;
    gap: var(--space-3);
    font-weight: 400;
    font-size: var(--text-body);
    cursor: pointer;
  }

  .choice input {
    width: 18px;
    height: 18px;
    margin: 0;
    accent-color: var(--accent);
  }

  .summary {
    list-style: none;
    margin: 0 0 var(--space-4);
    padding: 0;
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    color: var(--text-muted);
  }

  .summary .strong {
    color: var(--text);
    font-weight: 700;
  }

  .problem {
    color: var(--danger);
  }

  .dialog-buttons {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-3);
    margin-top: var(--space-6);
  }

  .plain-btn {
    background: var(--raised);
    color: var(--text);
    border: 1px solid var(--line-strong);
  }
</style>
