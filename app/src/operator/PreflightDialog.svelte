<script lang="ts">
  // Pre-service check: run it before the service starts. Each line says
  // what is ready and, when something is not, what to do about it.
  import { localDigits, t, type MessageKey } from '../lib/i18n/i18n.svelte';
  import { preflight, type CheckId, type CheckResult, type PreflightFacts } from '../lib/session/preflight';

  interface Props {
    /** Gathers the facts that need the page's state (output, library, list items). */
    gather: () => Promise<Omit<PreflightFacts, 'fontsLoaded' | 'storage'>>;
  }

  let { gather }: Props = $props();

  let dialog: HTMLDialogElement;
  let results = $state.raw<CheckResult[] | null>(null);

  const OK: Record<CheckId, MessageKey> = {
    output: 'preflight.outputOk',
    library: 'preflight.libraryOk',
    items: 'preflight.itemsOk',
    fonts: 'preflight.fontsOk',
    storage: 'preflight.storageOk',
  };
  const FAIL: Record<CheckId, MessageKey> = {
    output: 'preflight.outputFail',
    library: 'preflight.libraryFail',
    items: 'preflight.itemsFail',
    fonts: 'preflight.fontsFail',
    storage: 'preflight.storageFail',
  };

  const problems = $derived(results?.filter((r) => !r.ok).length ?? 0);

  export function open() {
    if (!dialog.open) dialog.showModal();
    void run();
  }

  async function fontsLoaded(): Promise<boolean> {
    try {
      // Ask for one character of each so the browser loads them if it has not yet.
      await Promise.all([
        document.fonts.load('16px "Noto Sans Devanagari Variable"', 'क'),
        document.fonts.load('16px "Inter Variable"', 'A'),
      ]);
      return (
        document.fonts.check('16px "Noto Sans Devanagari Variable"', 'क') && document.fonts.check('16px "Inter Variable"', 'A')
      );
    } catch {
      return false;
    }
  }

  async function storageEstimate(): Promise<PreflightFacts['storage']> {
    try {
      const estimate = await navigator.storage?.estimate?.();
      return estimate && estimate.quota ? { usage: estimate.usage ?? 0, quota: estimate.quota } : null;
    } catch {
      return null;
    }
  }

  async function run() {
    results = null;
    const [facts, fonts, storage] = await Promise.all([gather(), fontsLoaded(), storageEstimate()]);
    results = preflight({ ...facts, fontsLoaded: fonts, storage });
  }

  function message(result: CheckResult): string {
    const params = {
      n: localDigits(result.count ?? 0),
      percent: localDigits(result.percentUsed ?? 0),
    };
    if (result.id === 'storage' && result.ok && result.percentUsed === undefined) return t('preflight.storageOkUnknown');
    return t(result.ok ? OK[result.id] : FAIL[result.id], params);
  }
</script>

<dialog bind:this={dialog} aria-labelledby="preflight-title">
  <h2 id="preflight-title">{t('preflight.title')}</h2>

  {#if results === null}
    <p class="checking" role="status">{t('preflight.checking')}</p>
  {:else}
    <p class="summary" class:bad={problems > 0} role="status">
      {problems === 0 ? t('preflight.allGood') : t('preflight.problems', { n: localDigits(problems) })}
    </p>
    <ul>
      {#each results as result (result.id)}
        <li class:fail={!result.ok}>
          <span class="mark" aria-hidden="true">{result.ok ? '✓' : '✗'}</span>
          <span class="visually-hidden">{result.ok ? t('preflight.passed') : t('preflight.failed')}</span>
          <span>
            {message(result)}
            {#if result.missing && result.missing.length > 0}
              <span class="missing">{result.missing.join(' · ')}</span>
            {/if}
          </span>
        </li>
      {/each}
    </ul>
  {/if}

  <div class="actions">
    <button type="button" class="secondary" onclick={() => void run()} disabled={results === null}>
      {t('preflight.again')}
    </button>
    <form method="dialog">
      <button type="submit">{t('common.close')}</button>
    </form>
  </div>
</dialog>

<style>
  dialog {
    width: min(560px, calc(100vw - 32px));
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
    margin: 0 0 var(--space-4);
    font-size: var(--text-title);
  }

  .summary {
    margin: 0 0 var(--space-4);
    padding: var(--space-3) var(--space-4);
    border-radius: var(--radius-md);
    background: var(--raised);
    border-left: 4px solid var(--accent);
    font-weight: 700;
  }

  .summary.bad {
    border-left-color: var(--danger);
  }

  .checking {
    color: var(--text-muted);
  }

  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }

  li {
    display: flex;
    gap: var(--space-4);
    padding: var(--space-3) 0;
    border-bottom: 1px solid var(--line);
  }

  .mark {
    flex: none;
    width: 1.2em;
    font-weight: 700;
    color: var(--accent);
  }

  li.fail .mark {
    color: var(--danger);
  }

  .missing {
    display: block;
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  .actions {
    display: flex;
    justify-content: flex-end;
    gap: var(--space-3);
    margin-top: var(--space-6);
  }

  button {
    height: var(--control-md);
    padding: 0 var(--space-6);
    background: var(--accent);
    color: var(--on-accent);
    border: 0;
    border-radius: var(--radius-sm);
    font-weight: 700;
    cursor: pointer;
  }

  button.secondary {
    background: var(--raised);
    color: var(--text);
    border: 1px solid var(--line-strong);
    font-weight: 600;
  }

  button:disabled {
    opacity: 0.5;
    cursor: default;
  }
</style>
