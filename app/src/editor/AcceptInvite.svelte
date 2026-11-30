<script lang="ts">
  // An invited person chooses a password; the account is made and they
  // are logged in. The token comes from the link's #invite=... part.
  import { localDigits, t } from '../lib/i18n/i18n.svelte';
  import { MIN_PASSWORD_CHARS, passwordLongEnough, type ApiClient, type Editor } from '../lib/api/client';
  import { errorText } from './errors';

  interface Props {
    api: ApiClient;
    token: string;
    onaccepted: (editor: Editor) => void;
  }

  let { api, token, onaccepted }: Props = $props();

  let password = $state('');
  let again = $state('');
  let busy = $state(false);
  let problem = $state<string | null>(null);

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    problem = null;
    // Checked here first, so the message is in the operator's language.
    if (!passwordLongEnough(password)) {
      problem = t('invite.tooShort', { n: localDigits(MIN_PASSWORD_CHARS) });
      return;
    }
    if (password !== again) {
      problem = t('invite.mismatch');
      return;
    }
    busy = true;
    const result = await api.acceptInvite(token, password);
    busy = false;
    if (result.ok) onaccepted(result.data);
    else problem = errorText(result);
  }
</script>

<section class="card" aria-labelledby="invite-title">
  <h1 id="invite-title">{t('invite.title')}</h1>
  <p class="note">{t('invite.intro', { n: localDigits(MIN_PASSWORD_CHARS) })}</p>
  <form onsubmit={submit}>
    <label for="invite-password">{t('invite.password')}</label>
    <input
      id="invite-password"
      type="password"
      autocomplete="new-password"
      required
      minlength={MIN_PASSWORD_CHARS}
      bind:value={password}
    />
    <label for="invite-again">{t('invite.again')}</label>
    <input id="invite-again" type="password" autocomplete="new-password" required bind:value={again} />
    {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
    <button type="submit" disabled={busy}>{t('invite.submit')}</button>
  </form>
</section>
