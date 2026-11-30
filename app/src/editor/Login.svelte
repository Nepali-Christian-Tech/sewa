<script lang="ts">
  // Editor login: email and password only (docs/DESIGN.md section 4).
  import { t } from '../lib/i18n/i18n.svelte';
  import type { ApiClient, Editor } from '../lib/api/client';
  import { errorText } from './errors';

  interface Props {
    api: ApiClient;
    onloggedin: (editor: Editor) => void;
  }

  let { api, onloggedin }: Props = $props();

  let email = $state('');
  let password = $state('');
  let busy = $state(false);
  let problem = $state<string | null>(null);

  async function submit(event: SubmitEvent) {
    event.preventDefault();
    busy = true;
    problem = null;
    const result = await api.login(email, password);
    busy = false;
    if (result.ok) {
      password = '';
      onloggedin(result.data);
    } else {
      problem = errorText(result);
    }
  }
</script>

<section class="card" aria-labelledby="login-title">
  <h1 id="login-title">{t('login.title')}</h1>
  <p class="note">{t('login.note')}</p>
  <form onsubmit={submit}>
    <label for="login-email">{t('login.email')}</label>
    <input id="login-email" type="email" autocomplete="username" required bind:value={email} />
    <label for="login-password">{t('login.password')}</label>
    <input id="login-password" type="password" autocomplete="current-password" required bind:value={password} />
    {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
    <button type="submit" disabled={busy}>{t('login.submit')}</button>
  </form>
</section>
