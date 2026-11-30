<script lang="ts">
  // First-run tips (task 1a-13): the four things a new operator needs to
  // present a song. Shown until "Got it"; Help has the longer version.
  import { t } from '../lib/i18n/i18n.svelte';

  interface Props {
    ondismiss: () => void;
  }

  let { ondismiss }: Props = $props();
</script>

<section class="tips" aria-labelledby="tips-title">
  <h2 id="tips-title">{t('tips.title')}</h2>
  <ol>
    <li>{t('tips.present')}</li>
    <li>{t('tips.show')}</li>
    <li>{t('tips.search')}</li>
    <li>{t('tips.hide')}</li>
  </ol>
  <div class="actions">
    <a href="info.html#help" target="_blank" rel="noopener">{t('tips.help')}</a>
    <button type="button" onclick={ondismiss}>{t('tips.dismiss')}</button>
  </div>
</section>

<style>
  .tips {
    padding: var(--space-6) var(--space-7);
    background: var(--panel);
    border: 1px solid var(--line);
    border-left: 4px solid var(--accent);
    border-radius: var(--radius-lg);
  }

  h2 {
    margin: 0 0 var(--space-3);
    font-size: var(--text-body);
  }

  ol {
    margin: 0;
    padding-left: 1.4em;
    display: grid;
    gap: var(--space-2);
    font-size: var(--text-secondary);
  }

  .actions {
    display: flex;
    align-items: center;
    justify-content: flex-end;
    gap: var(--space-6);
    margin-top: var(--space-4);
  }

  a {
    color: var(--accent);
  }

  button {
    height: var(--control-sm);
    padding: 0 var(--space-6);
    background: var(--accent);
    color: var(--on-accent);
    border: 0;
    border-radius: var(--radius-sm);
    font-weight: 700;
    cursor: pointer;
  }
</style>
