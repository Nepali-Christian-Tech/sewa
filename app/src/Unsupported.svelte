<script lang="ts">
  // Shown instead of the app when the browser lacks something it needs.
  import { t, type MessageKey } from './lib/i18n/i18n.svelte';
  import type { Feature } from './lib/support';

  interface Props {
    missing: Feature[];
  }

  let { missing }: Props = $props();

  const NAMES: Record<Feature, MessageKey> = {
    broadcastChannel: 'unsupported.broadcastChannel',
    indexedDb: 'unsupported.indexedDb',
    webAssembly: 'unsupported.webAssembly',
    containerQueries: 'unsupported.containerQueries',
  };
</script>

<main class="unsupported">
  <h1>{t('unsupported.title')}</h1>
  <p>{t('unsupported.body')}</p>
  <ul>
    {#each missing as feature (feature)}
      <li>{t(NAMES[feature])}</li>
    {/each}
  </ul>
</main>

<style>
  .unsupported {
    max-width: 560px;
    margin: 10vh auto;
    padding: 0 var(--space-6);
  }

  h1 {
    font-size: var(--text-title);
  }

  li {
    color: var(--text-muted);
  }
</style>
