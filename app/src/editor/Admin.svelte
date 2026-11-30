<script lang="ts">
  // Manage editors (admins only): invite by link, see everyone, remove
  // with a confirmation (CLAUDE.md hard rule 6).
  import { onMount, tick } from 'svelte';
  import { t } from '../lib/i18n/i18n.svelte';
  import { inviteLink, type ApiClient, type Editor } from '../lib/api/client';
  import { errorText, shortDate } from './errors';

  interface Props {
    api: ApiClient;
    me: Editor;
  }

  let { api, me }: Props = $props();

  let editors = $state.raw<Editor[] | null>(null);
  let listProblem = $state<string | null>(null);

  let email = $state('');
  let role = $state<Editor['role']>('editor');
  let busy = $state(false);
  let inviteProblem = $state<string | null>(null);
  let invite = $state<{ email: string; link: string; expires: string } | null>(null);
  let copied = $state(false);

  let toRemove = $state<Editor | null>(null);
  let dialog: HTMLDialogElement;
  let removeProblem = $state<string | null>(null);

  onMount(() => {
    void load();
    // Coming back to this tab (for example after sending an invite and
    // waiting for the person to join) shows the list as it is now.
    const onVisible = () => {
      if (document.visibilityState === 'visible') void load();
    };
    document.addEventListener('visibilitychange', onVisible);
    window.addEventListener('focus', onVisible);
    return () => {
      document.removeEventListener('visibilitychange', onVisible);
      window.removeEventListener('focus', onVisible);
    };
  });

  async function load() {
    const result = await api.listEditors();
    if (result.ok) {
      editors = result.data;
      listProblem = null;
    } else {
      listProblem = errorText(result);
    }
  }

  async function sendInvite(event: SubmitEvent) {
    event.preventDefault();
    busy = true;
    inviteProblem = null;
    invite = null;
    copied = false;
    const result = await api.invite(email, role);
    busy = false;
    if (!result.ok) {
      inviteProblem = errorText(result);
      return;
    }
    invite = {
      email: result.data.email,
      link: inviteLink(location.origin, import.meta.env.BASE_URL, result.data.token),
      expires: shortDate(result.data.expiresAt),
    };
    email = '';
  }

  async function copyLink() {
    if (!invite) return;
    try {
      await navigator.clipboard.writeText(invite.link);
      copied = true;
    } catch {
      // No clipboard permission: select the text so Ctrl+C works.
      document.querySelector<HTMLInputElement>('#invite-link')?.select();
    }
  }

  const whatsapp = $derived(
    invite ? `https://wa.me/?text=${encodeURIComponent(t('admin.whatsappText', { link: invite.link }))}` : '',
  );

  async function askRemove(editor: Editor) {
    toRemove = editor;
    removeProblem = null;
    // Wait for Svelte to draw the dialog's contents before opening it.
    await tick();
    dialog.showModal();
    // Cancel has focus, so Enter does not remove by accident.
    dialog.querySelector<HTMLButtonElement>('.cancel')?.focus();
  }

  async function confirmRemove() {
    if (!toRemove) return;
    const result = await api.removeEditor(toRemove.id);
    if (!result.ok) {
      removeProblem = errorText(result);
      return;
    }
    dialog.close();
    toRemove = null;
    await load();
  }

  /** Trusted editors publish directly; others submit for approval (task 1b-10). */
  async function toggleTrust(editor: Editor) {
    listProblem = null;
    const result = await api.setTrust(editor.id, !editor.trusted);
    if (!result.ok) {
      listProblem = errorText(result);
      return;
    }
    await load();
  }

  function status(editor: Editor): string {
    if (editor.disabledAt) return t('admin.removed', { date: shortDate(editor.disabledAt) });
    return editor.trusted ? t('admin.active') : t('admin.newEditor');
  }
</script>

<section class="card" aria-labelledby="invite-heading">
  <h1 id="invite-heading">{t('admin.inviteHeading')}</h1>
  <form class="invite-form" onsubmit={sendInvite}>
    <div class="field grow">
      <label for="invite-email">{t('admin.email')}</label>
      <input id="invite-email" type="email" required autocomplete="off" bind:value={email} />
    </div>
    <div class="field">
      <label for="invite-role">{t('admin.role')}</label>
      <select id="invite-role" bind:value={role}>
        <option value="editor">{t('editor.roleEditor')}</option>
        <option value="admin">{t('editor.roleAdmin')}</option>
      </select>
    </div>
    <button type="submit" disabled={busy}>{t('admin.createInvite')}</button>
  </form>
  {#if inviteProblem}<p class="problem" role="alert">{inviteProblem}</p>{/if}

  {#if invite}
    <div class="invite-ready" role="status">
      <p>{t('admin.linkReady', { email: invite.email, date: invite.expires })}</p>
      <label class="visually-hidden" for="invite-link">{t('admin.linkLabel')}</label>
      <input id="invite-link" class="link" readonly value={invite.link} onfocus={(e) => e.currentTarget.select()} />
      <div class="actions">
        <button type="button" onclick={copyLink}>{copied ? t('admin.copied') : t('admin.copy')}</button>
        <a class="button-link" href={whatsapp} target="_blank" rel="noopener">{t('admin.whatsapp')}</a>
      </div>
      <p class="note">{t('admin.linkNote')}</p>
    </div>
  {/if}
</section>

<section class="card" aria-labelledby="list-heading">
  <h1 id="list-heading">{t('admin.listHeading')}</h1>
  {#if listProblem}
    <p class="problem" role="alert">{listProblem}</p>
  {:else if editors === null}
    <p class="note">{t('editor.checking')}</p>
  {:else}
    <table>
      <thead>
        <tr>
          <th scope="col">{t('admin.email')}</th>
          <th scope="col">{t('admin.role')}</th>
          <th scope="col">{t('admin.status')}</th>
          <th scope="col">{t('admin.since')}</th>
          <th scope="col"><span class="visually-hidden">{t('admin.actions')}</span></th>
        </tr>
      </thead>
      <tbody>
        {#each editors as editor (editor.id)}
          <tr class:removed={editor.disabledAt !== null}>
            <td>{editor.email}{#if editor.id === me.id} <span class="you">{t('admin.you')}</span>{/if}</td>
            <td>{editor.role === 'admin' ? t('editor.roleAdmin') : t('editor.roleEditor')}</td>
            <td>{status(editor)}</td>
            <td>{shortDate(editor.createdAt)}</td>
            <td class="row-actions">
              {#if editor.role === 'editor' && editor.disabledAt === null}
                <button type="button" class="link" title={t('admin.trustHint')} onclick={() => toggleTrust(editor)}>
                  {editor.trusted ? t('admin.untrust') : t('admin.trust')}<span class="visually-hidden"> {editor.email}</span>
                </button>
              {/if}
              {#if editor.id !== me.id && editor.disabledAt === null}
                <button type="button" class="danger-link" onclick={() => askRemove(editor)}>
                  {t('admin.remove')}<span class="visually-hidden"> {editor.email}</span>
                </button>
              {/if}
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}
</section>

<dialog bind:this={dialog} aria-labelledby="remove-title" onclose={() => (toRemove = null)}>
  {#if toRemove}
    <h2 id="remove-title">{t('admin.removeTitle', { email: toRemove.email })}</h2>
    <p>{t('admin.removeBody')}</p>
    {#if removeProblem}<p class="problem" role="alert">{removeProblem}</p>{/if}
    <div class="actions">
      <button type="button" class="cancel" onclick={() => dialog.close()}>{t('common.cancel')}</button>
      <button type="button" class="danger" onclick={confirmRemove}>{t('admin.removeConfirm')}</button>
    </div>
  {/if}
</dialog>

<style>
  .invite-form {
    display: flex;
    align-items: flex-end;
    gap: var(--space-4);
    flex-wrap: wrap;
  }

  .field {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }

  .grow {
    flex: 1;
    min-width: 220px;
  }

  .invite-ready {
    margin-top: var(--space-6);
    padding: var(--space-6);
    background: var(--raised);
    border-left: 4px solid var(--accent);
    border-radius: var(--radius-md);
  }

  .invite-ready p {
    margin-top: 0;
  }

  .link {
    width: 100%;
    font-family: ui-monospace, monospace;
    font-size: var(--text-small);
  }

  .actions {
    display: flex;
    gap: var(--space-4);
    margin-top: var(--space-4);
    flex-wrap: wrap;
  }

  .button-link {
    display: inline-flex;
    align-items: center;
    height: var(--control-md);
    padding: 0 var(--space-6);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
    color: var(--text);
    text-decoration: none;
    font-weight: 600;
  }

  table {
    width: 100%;
    border-collapse: collapse;
  }

  th,
  td {
    padding: var(--space-3) var(--space-2);
    border-bottom: 1px solid var(--line);
    text-align: left;
    vertical-align: middle;
  }

  th {
    color: var(--text-muted);
    font-size: var(--text-label);
    letter-spacing: var(--label-tracking);
    text-transform: uppercase;
  }

  tr.removed td {
    color: var(--text-dim);
  }

  .you {
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  .row-actions {
    display: flex;
    gap: var(--space-4);
    flex-wrap: wrap;
  }

  .link {
    background: none;
    border: 0;
    padding: 0;
    height: auto;
    color: var(--accent);
    font-weight: 600;
    cursor: pointer;
    text-decoration: underline;
  }

  .danger-link {
    background: none;
    border: 0;
    padding: 0;
    height: auto;
    color: var(--danger);
    font-weight: 600;
    cursor: pointer;
    text-decoration: underline;
  }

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

  dialog h2 {
    margin-top: 0;
    font-size: var(--text-title);
  }

  .cancel {
    background: var(--raised);
    color: var(--text);
    border: 1px solid var(--line-strong);
  }

  .danger {
    background: var(--danger-strong);
    color: #fff;
  }
</style>
