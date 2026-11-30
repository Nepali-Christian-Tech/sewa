<script lang="ts">
  // The phone remote (task 1c-04): remote.html#code=<remote code>, or #join
  // to type it. It joins the relay as a remote, shows what is on screen and
  // what comes next, and sends commands; the operator's page does them, as
  // if its own keys were pressed. Lock stops stray taps (a phone in a
  // pocket); it is kept on this phone only.
  //
  // A direct link to the operator (WebRTC, task 1c-05) is set up through
  // the relay when it can be. Each command goes over exactly one path,
  // direct if open, else the relay, so a tap never happens twice.
  import { onMount } from 'svelte';
  import { current, localDigits, setLocale, t, type MessageKey } from '../lib/i18n/i18n.svelte';
  import { newId } from '../lib/live/id';
  import { shouldApply, type CmdMessage, type Hide, type LiveMessage, type StateMessage } from '../lib/live/messages';
  import { RelayClient, relayUrl, type RelayStatus } from '../lib/live/relay';
  import { DeviceLink } from '../lib/live/p2p';
  import { codeFromHash, isCode, normalizeCode } from '../lib/live/codes';
  import { keepScreenOn } from '../lib/live/wakeLock';
  import { ApiClient } from '../lib/api/client';
  import { loadPrefs, savePrefs } from '../lib/settings/prefs';
  import { sectionTitle } from '../operator/sectionTitle';

  const HEARTBEAT_MS = 2000;
  const LOCK_KEY = 'webpresent.remoteLocked';

  const api = new ApiClient(import.meta.env.BASE_URL);
  const id = newId();

  let live = $state.raw<StateMessage | null>(null);
  let mode = $state<'join' | 'remote'>('remote');
  let status = $state<RelayStatus>('connecting');
  let locked = $state(readLock());
  let codeInput = $state('');
  let joinProblem = $state<string | null>(null);
  let checking = $state(false);
  let relay: RelayClient | null = null;
  let link: DeviceLink | null = null;
  /** A direct link to the operator is open. */
  let direct = $state(false);
  let everOpen = false;

  const HIDE_KEYS: Record<Hide, MessageKey> = {
    none: 'remote.showing',
    clear: 'remote.cleared',
    black: 'remote.black',
  };

  function readLock(): boolean {
    try {
      return localStorage.getItem(LOCK_KEY) === '1';
    } catch {
      return false;
    }
  }

  function toggleLock() {
    locked = !locked;
    try {
      localStorage.setItem(LOCK_KEY, locked ? '1' : '0');
    } catch {
      // Not remembered after a reload; it still works now.
    }
  }

  function onLive(message: LiveMessage) {
    if (message.type === 'state' && shouldApply(live, message)) live = message;
    if (message.type === 'ping') beat();
    if (message.type === 'rtc-answer' || message.type === 'rtc-ice') void link?.onSignal(message);
  }

  const beat = () => {
    relay?.send({ type: 'heartbeat', role: 'remote', id });
    link?.send({ type: 'heartbeat', role: 'remote', id });
  };

  function start(code: string) {
    mode = 'remote';
    status = 'connecting';
    everOpen = false;
    relay = new RelayClient(relayUrl(location.href, code), onLive, (next) => {
      status = next;
      if (next === 'open') {
        everOpen = true;
        relay?.send({ type: 'hello', role: 'remote', id });
        relay?.send({ type: 'request-state' });
        void link?.start();
      }
      if (next === 'reconnecting' && !everOpen) void checkCode(code);
      if (next === 'ended') link?.close();
    });
    link = new DeviceLink(
      id,
      (signal) => {
        if (!relay?.isOpen) return false;
        relay.send(signal);
        return true;
      },
      onLive,
      (open) => {
        direct = open;
        if (open) {
          link?.send({ type: 'hello', role: 'remote', id });
          link?.send({ type: 'request-state' });
        }
      },
    );
  }

  async function checkCode(code: string) {
    const result = await api.roomExists(code);
    if (!result.ok && result.error === 'not_found') {
      relay?.close();
      relay = null;
      link?.close();
      link = null;
      mode = 'join';
      codeInput = code;
      joinProblem = t('display.wrongCode');
    }
  }

  async function join(event: SubmitEvent) {
    event.preventDefault();
    const code = normalizeCode(codeInput);
    if (!isCode(code)) {
      joinProblem = t('display.badCode');
      return;
    }
    checking = true;
    const result = await api.roomExists(code);
    checking = false;
    if (result.ok) {
      joinProblem = null;
      history.replaceState(null, '', `#code=${code}`);
      start(code);
    } else {
      joinProblem = result.error === 'not_found' ? t('display.wrongCode') : t('display.offline');
    }
  }

  function send(command: CmdMessage) {
    if (!canSend) return;
    // Exactly one path, so the operator never gets the same tap twice.
    if (!link?.send(command)) relay?.send(command);
    // A short buzz says the tap was sent, where phones allow it.
    navigator.vibrate?.(15);
  }

  function toggleHide(value: 'clear' | 'black') {
    send({ type: 'cmd', action: 'hide', value: live?.hide === value ? 'none' : value });
  }

  function toggleLocale() {
    const locale = current.locale === 'ne' ? 'en' : 'ne';
    setLocale(locale);
    savePrefs({ ...loadPrefs(), locale });
  }

  onMount(() => {
    document.title = t('remote.title');
    const stopWake = keepScreenOn();
    const wanted = codeFromHash(location.hash);
    if (wanted && wanted !== 'join') start(wanted);
    else mode = 'join';
    const heartbeat = setInterval(beat, HEARTBEAT_MS);
    const sayBye = () => relay?.send({ type: 'bye', id });
    window.addEventListener('pagehide', sayBye);
    document.addEventListener('visibilitychange', beat);
    return () => {
      sayBye();
      stopWake();
      clearInterval(heartbeat);
      window.removeEventListener('pagehide', sayBye);
      document.removeEventListener('visibilitychange', beat);
      relay?.close();
      link?.close();
    };
  });

  const reachable = $derived(status === 'open' || direct);
  const canSend = $derived(reachable && !locked && live !== null);
  const position = $derived(live?.position ?? null);
  const currentSection = $derived.by(() => {
    if (!live?.sections || !position) return null;
    let name: string | null = null;
    for (const section of live.sections) if (section.start <= position.index) name = section.name;
    return name;
  });
</script>

<div class="page">
  <header>
    <span class="status" class:status-open={reachable} role="status">
      {status === 'open'
        ? t('remote.connected')
        : direct
          ? t('remote.connectedLocal')
          : status === 'ended'
          ? t('display.ended')
          : status === 'replaced'
            ? t('devices.statusReplaced')
            : t('display.reconnecting')}
    </span>
    <span class="spacer"></span>
    <button type="button" class="small" onclick={toggleLocale}>{t('settings.switchLanguage')}</button>
    {#if mode === 'remote'}
      <button type="button" class="small lock" aria-pressed={locked} onclick={toggleLock}>
        {locked ? t('remote.unlock') : t('remote.lock')}
      </button>
    {/if}
  </header>

  {#if mode === 'join'}
    <form class="join" onsubmit={join}>
      <h1>{t('remote.joinTitle')}</h1>
      <label for="remote-code">{t('remote.codeLabel')}</label>
      <!-- svelte-ignore a11y_autofocus: the only thing to do on this screen -->
      <input
        id="remote-code"
        bind:value={codeInput}
        autocomplete="off"
        autocapitalize="characters"
        spellcheck="false"
        maxlength="12"
        autofocus
      />
      {#if joinProblem}<p class="problem" role="alert">{joinProblem}</p>{/if}
      <button type="submit" class="primary" disabled={checking}>{t('remote.join')}</button>
    </form>
  {:else}
    <main class:locked>
      {#if locked}<p class="locked-note" role="status">{t('remote.lockedNote')}</p>{/if}

      <section class="now" aria-label={t('remote.now')}>
        <p class="meta">
          <span class="title">{live?.title ?? t('remote.waiting')}</span>
          {#if position}<span>{localDigits(position.index + 1)} / {localDigits(position.count)}</span>{/if}
        </p>
        <p class="hide hide-{live?.hide ?? 'none'}">{t(HIDE_KEYS[live?.hide ?? 'none'])}</p>
        <div class="lines">
          {#each live?.slide.lines ?? [] as line, i (i)}<p>{line}</p>{/each}
        </div>
      </section>

      <section class="next" aria-label={t('remote.next')}>
        <p class="meta">{t('remote.next')}</p>
        <div class="lines">
          {#if live?.next}
            {#each live.next.lines as line, i (i)}<p>{line}</p>{/each}
          {:else}
            <p class="muted">{t('remote.nothingNext')}</p>
          {/if}
        </div>
      </section>

      {#if live?.sections && live.sections.length > 1}
        <div class="chips" role="group" aria-label={t('remote.jump')}>
          {#each live.sections as section (section.name)}
            <button
              type="button"
              class="chip"
              aria-current={section.name === currentSection ? 'true' : undefined}
              disabled={!canSend}
              onclick={() => send({ type: 'cmd', action: 'jump', section: section.name })}
              >{sectionTitle(section.name, section.label)}</button
            >
          {/each}
        </div>
      {/if}

      <div class="toggles">
        <button type="button" aria-pressed={live?.hide === 'clear'} disabled={!canSend} onclick={() => toggleHide('clear')}
          >{t('remote.clear')}</button
        >
        <button type="button" aria-pressed={live?.hide === 'black'} disabled={!canSend} onclick={() => toggleHide('black')}
          >{t('remote.blackButton')}</button
        >
      </div>

      <div class="move">
        <button type="button" class="back" disabled={!canSend} onclick={() => send({ type: 'cmd', action: 'back' })}
          >{t('remote.back')}</button
        >
        <button
          type="button"
          class="forward primary"
          disabled={!canSend}
          onclick={() => send({ type: 'cmd', action: 'next' })}>{t('remote.nextButton')}</button
        >
      </div>
    </main>
  {/if}
</div>

<style>
  :global(body) {
    background: var(--bg);
    color: var(--text);
  }

  .page {
    display: flex;
    flex-direction: column;
    min-height: 100dvh;
    max-width: 560px;
    margin: 0 auto;
    padding: var(--space-3) var(--space-4) var(--space-4);
    gap: var(--space-3);
  }

  header {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }

  .spacer {
    flex: 1;
  }

  .status {
    font-size: var(--text-secondary);
    font-weight: 600;
    color: var(--danger);
  }

  .status-open {
    color: var(--text-muted);
  }

  main {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    flex: 1;
  }

  section {
    padding: var(--space-3) var(--space-4);
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius-md);
  }

  .now {
    border-color: var(--accent);
  }

  .meta {
    display: flex;
    justify-content: space-between;
    gap: var(--space-3);
    margin: 0 0 var(--space-2);
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  .title {
    color: var(--text);
    font-weight: 700;
  }

  .hide {
    margin: 0 0 var(--space-2);
    font-size: var(--text-small);
    font-weight: 700;
    color: var(--text-muted);
  }

  .hide-clear,
  .hide-black {
    color: var(--danger);
  }

  .lines p {
    margin: 0;
    line-height: 1.5;
  }

  .now .lines {
    font-size: 18px;
    min-height: 3em;
  }

  .next .lines {
    color: var(--text-muted);
    font-size: 15px;
  }

  .muted {
    color: var(--text-dim);
  }

  .chips {
    display: flex;
    gap: var(--space-2);
    overflow-x: auto;
    padding-bottom: var(--space-1);
  }

  button {
    min-height: 48px;
    padding: 0 var(--space-4);
    background: var(--raised);
    color: var(--text);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-md);
    font: inherit;
    font-weight: 700;
    cursor: pointer;
    touch-action: manipulation;
  }

  button:disabled {
    opacity: 0.4;
  }

  button.small {
    min-height: 36px;
    font-size: var(--text-secondary);
  }

  .lock[aria-pressed='true'] {
    border-color: var(--accent);
    color: var(--accent);
  }

  .chip {
    flex: none;
  }

  .chip[aria-current='true'] {
    border-color: var(--accent);
    color: var(--accent);
  }

  .toggles,
  .move {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: var(--space-3);
  }

  .toggles button[aria-pressed='true'] {
    background: var(--danger-strong);
    color: #fff;
    border-color: var(--danger-strong);
  }

  .move {
    grid-template-columns: 1fr 2fr;
    margin-top: auto;
  }

  .move button {
    min-height: 96px;
    font-size: 22px;
  }

  .primary {
    background: var(--accent);
    color: var(--on-accent);
    border-color: var(--accent);
  }

  .locked-note {
    margin: 0;
    padding: var(--space-2) var(--space-3);
    border: 1px solid var(--accent);
    border-radius: var(--radius-sm);
    color: var(--accent);
    font-weight: 600;
  }

  .join {
    display: flex;
    flex-direction: column;
    align-items: stretch;
    gap: var(--space-3);
    margin-top: 15vh;
  }

  .join h1 {
    margin: 0;
    font-size: 24px;
  }

  .join input {
    height: 64px;
    padding: 0 var(--space-4);
    background: var(--panel);
    color: var(--text);
    border: 2px solid var(--line-strong);
    border-radius: var(--radius-md);
    font: inherit;
    font-size: 30px;
    letter-spacing: 0.15em;
    text-align: center;
    text-transform: uppercase;
  }

  .problem {
    margin: 0;
    color: var(--danger);
    font-weight: 600;
  }
</style>
