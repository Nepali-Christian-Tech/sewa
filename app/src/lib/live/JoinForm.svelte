<script lang="ts">
  // The code form a screen shows at `#join` or after a wrong code
  // (task 1c-03). Shared by the output window, the stage screen (2c-02),
  // and the follow-along page (2d-03).
  import { t } from '../i18n/i18n.svelte';

  interface Props {
    /** The heading: which kind of screen is joining. */
    title: string;
    /** The code typed so far ($bindable: the page reads what is typed). */
    code: string;
    problem: string | null;
    checking: boolean;
    onjoin: () => void;
  }

  let { title, code = $bindable(), problem, checking, onjoin }: Props = $props();

  function onsubmit(event: SubmitEvent) {
    event.preventDefault();
    onjoin();
  }
</script>

<form class="join" {onsubmit}>
  <h1>{title}</h1>
  <label for="join-code">{t('display.codeLabel')}</label>
  <!-- svelte-ignore a11y_autofocus: the only thing to do on this screen -->
  <input
    id="join-code"
    bind:value={code}
    autocomplete="off"
    autocapitalize="characters"
    spellcheck="false"
    maxlength="12"
    autofocus
  />
  {#if problem}<p class="problem" role="alert">{problem}</p>{/if}
  <button type="submit" disabled={checking}>{t('display.show')}</button>
</form>

<style>
  .join {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: var(--space-4);
    padding: var(--space-6);
    color: #fff;
    user-select: text;
    -webkit-user-select: text;
  }

  h1 {
    margin: 0;
    font-size: 26px;
    text-align: center;
  }

  label {
    font-size: 16px;
  }

  input {
    width: min(320px, 100%);
    height: 64px;
    padding: 0 var(--space-4);
    background: #111;
    color: #fff;
    border: 2px solid #5b6675;
    border-radius: var(--radius-md);
    font: inherit;
    font-size: 32px;
    letter-spacing: 0.15em;
    text-align: center;
    text-transform: uppercase;
  }

  input:focus-visible {
    outline: 3px solid #f5a524;
    outline-offset: 2px;
  }

  button {
    height: 56px;
    padding: 0 var(--space-8);
    background: #f5a524;
    color: #1a1203;
    border: 0;
    border-radius: var(--radius-md);
    font-size: 20px;
    font-weight: 700;
    cursor: pointer;
  }

  button:disabled {
    opacity: 0.5;
  }

  .problem {
    margin: 0;
    color: #ff8a80;
    font-weight: 600;
    text-align: center;
  }
</style>
