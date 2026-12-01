<script lang="ts">
  // The editor page (editor.html): login, accepting an invite, and for
  // admins, managing editors. Song editing joins it in task 1b-04.
  // Separate from the operator screen, which never talks to the server.
  //
  // Which screen shows depends on the address:
  //   #invite=<token>  accept an invite
  //   #admin           manage editors (admins)
  //   #device, #device/new, #device/<id>
  //                    songs on this device (task 1b-06): no account, no server
  //   #import          import song files (task 1b-07): to this device, or
  //                    for editors also to the shared library as drafts
  //   #export          export songs, full backup, restore (task 1b-08); no account
  //   anything else    login, or the editor's home
  import { onMount } from 'svelte';
  import { t } from '../lib/i18n/i18n.svelte';
  import { ApiClient, tokenFromHash, type Editor } from '../lib/api/client';
  import LookControls from '../lib/settings/LookControls.svelte';
  import { errorText } from './errors';
  import Login from './Login.svelte';
  import AcceptInvite from './AcceptInvite.svelte';
  import Admin from './Admin.svelte';
  import SongEditor from './SongEditor.svelte';
  import SongList from './SongList.svelte';
  import DeviceSongs from './DeviceSongs.svelte';
  import AdminReports from './AdminReports.svelte';
  import AdminPending from './AdminPending.svelte';
  import AdminMissing from './AdminMissing.svelte';
  import Import from './Import.svelte';
  import Export from './Export.svelte';

  const api = new ApiClient(import.meta.env.BASE_URL);

  let me = $state.raw<Editor | null>(null);
  let checking = $state(true);
  /** Set when the server cannot be used at all (offline, or a static-only site). */
  let unavailable = $state<string | null>(null);
  let hash = $state(location.hash);

  const inviteToken = $derived(tokenFromHash(hash));
  /**
   * `#song/new`, `#song/new?title=...` (from the missing-song log), or
   * `#song/<id>`: which song the editor shows (id null for new).
   */
  const songRoute = $derived.by(() => {
    const match = /^#song\/(new|s_[a-z0-9-]+)(?:\?title=(.*))?$/.exec(hash);
    if (!match) return null;
    let title = '';
    try {
      title = decodeURIComponent(match[2] ?? '');
    } catch {
      title = '';
    }
    return { id: match[1] === 'new' ? null : (match[1] ?? null), title };
  });
  /** `#admin`, `#admin/reports`, `#admin/missing`. */
  const ADMIN_TABS: Record<string, 'editors' | 'pending' | 'reports' | 'missing'> = {
    '#admin': 'editors',
    '#admin/pending': 'pending',
    '#admin/reports': 'reports',
    '#admin/missing': 'missing',
  };
  const adminTab = $derived(ADMIN_TABS[hash] ?? null);
  /** `#device` (the list) or `#device/new` / `#device/d_...` (one song). */
  const deviceRoute = $derived.by(() => {
    if (hash === '#device') return { list: true, id: null };
    const match = /^#device\/(new|d_[a-z0-9-]+)$/.exec(hash);
    if (!match) return null;
    return { list: false, id: match[1] === 'new' ? null : (match[1] ?? null) };
  });
  /** Shown once on the device list, e.g. after a delete. */
  let deviceNotice = $state<string | null>(null);
  /** The song editor has unsaved changes. */
  let editorDirty = $state(false);

  /** Back to the list from the editor: ask first if there are unsaved changes. */
  function leaveEditor(event: MouseEvent) {
    event.preventDefault();
    if (editorDirty && !window.confirm(t('songEditor.leaveConfirm'))) return;
    editorDirty = false;
    deviceNotice = null;
    goTo(deviceRoute ? '#device' : '');
  }

  onMount(() => {
    const onHash = () => (hash = location.hash);
    window.addEventListener('hashchange', onHash);
    void checkLogin();
    return () => window.removeEventListener('hashchange', onHash);
  });

  async function checkLogin() {
    checking = true;
    const result = await api.me();
    checking = false;
    if (result.ok) {
      me = result.data;
      unavailable = null;
    } else if (result.error === 'not_logged_in') {
      me = null;
      unavailable = null;
    } else {
      unavailable = errorText(result);
    }
  }

  function goTo(target: string) {
    // Replacing (not pushing) keeps the invite token out of the back history.
    history.replaceState(null, '', `${location.pathname}${target}`);
    hash = target;
  }

  function accepted(editor: Editor) {
    me = editor;
    goTo('');
  }

  /** Which top-bar page is open, for aria-current (task 1d-07). */
  const section = $derived.by(() => {
    if (hash === '#import') return 'import';
    if (hash === '#export') return 'export';
    if (deviceRoute) return 'device';
    if (adminTab) return 'admin';
    if (me && !inviteToken) return 'songs';
    return null;
  });

  function toSongs(event: MouseEvent) {
    event.preventDefault();
    goTo('');
  }

  async function logout() {
    await api.logout();
    me = null;
    goTo('');
  }
</script>

{#if deviceRoute && !deviceRoute.list}
  <!-- The song editor is the whole page, with its own top bar (task 1d-05 design). -->
  <SongEditor
    api={null}
    me={null}
    device
    songId={deviceRoute.id}
    backLabel={t('device.title')}
    onback={leaveEditor}
    bind:dirty={editorDirty}
    oncreated={(id) => goTo(`#device/${id}`)}
    ondeleted={() => {
      deviceNotice = t('device.deleted');
      goTo('#device');
    }}
  />
{:else if songRoute && me && !(adminTab && me.role === 'admin')}
  <SongEditor
    {api}
    {me}
    songId={songRoute.id}
    initialTitle={songRoute.title}
    backLabel={t('songs.title')}
    onback={leaveEditor}
    bind:dirty={editorDirty}
    oncreated={(id) => goTo(`#song/${id}`)}
  />
{:else}
<header class="bar">
  <a class="back" href="./">
    <svg aria-hidden="true" width="16" height="16" viewBox="0 0 16 16"><path d="M10 3 5 8l5 5" /></svg>
    {t('editor.backToApp')}
  </a>
  <!-- The editor's pages (task 1d-07). Songs and Admin need an account;
       this device, Import, and Export work without one. -->
  <nav class="pages" aria-label={t('editorNav.label')}>
    {#if me}
      <a href="editor.html" aria-current={section === 'songs' ? 'page' : undefined} onclick={toSongs}
        >{t('editorNav.songs')}</a
      >
    {/if}
    <a href="#device" aria-current={section === 'device' ? 'page' : undefined}>{t('editorNav.device')}</a>
    <a href="#import" aria-current={section === 'import' ? 'page' : undefined}>{t('editorNav.import')}</a>
    <a href="#export" aria-current={section === 'export' ? 'page' : undefined}>{t('editorNav.export')}</a>
    {#if me?.role === 'admin'}
      <a href="#admin" aria-current={section === 'admin' ? 'page' : undefined}>{t('editorNav.admin')}</a>
    {/if}
  </nav>
  <span class="spacer"></span>
  <LookControls />
  {#if me}
    <span class="who">{t('editor.loggedInAs', { email: me.email })}</span>
    <button type="button" class="secondary" onclick={logout}>{t('editor.logout')}</button>
  {/if}
</header>
<div class="page" class:wide={hash === '#import' || section === 'songs'} class:full={deviceRoute?.list === true}>
  <main>
    {#if hash === '#import' && !checking}
      <Import {api} {me} />
    {:else if hash === '#export'}
      <Export />
    {:else if deviceRoute?.list}
      <DeviceSongs notice={deviceNotice} />
    {:else if inviteToken && !me}
      <AcceptInvite {api} token={inviteToken} onaccepted={accepted} />
    {:else if checking}
      <p class="note" role="status">{t('editor.checking')}</p>
    {:else if unavailable && !me}
      <section class="card">
        <h1>{t('editor.title')}</h1>
        <p class="problem" role="alert">{unavailable}</p>
        <button type="button" onclick={checkLogin}>{t('editor.tryAgain')}</button>
      </section>
      <a class="device-link" href="#device">{t('device.openFromHome')}</a>
    {:else if !me}
      <Login {api} onloggedin={(editor) => (me = editor)} />
      <a class="device-link" href="#device">{t('device.openFromHome')}</a>
      <a class="device-link" href="#export">{t('export.link')}</a>
    {:else if adminTab && me.role === 'admin'}
      <nav class="crumbs">
        <a
          href="editor.html"
          onclick={(e) => {
            e.preventDefault();
            goTo('');
          }}>{t('editor.title')}</a
        >
      </nav>
      <nav class="tabs" aria-label={t('admin.title')}>
        <a href="#admin" aria-current={adminTab === 'editors' ? 'page' : undefined}>{t('admin.tabEditors')}</a>
        <a href="#admin/pending" aria-current={adminTab === 'pending' ? 'page' : undefined}>{t('admin.tabPending')}</a>
        <a href="#admin/reports" aria-current={adminTab === 'reports' ? 'page' : undefined}>{t('admin.tabReports')}</a>
        <a href="#admin/missing" aria-current={adminTab === 'missing' ? 'page' : undefined}>{t('admin.tabMissing')}</a>
      </nav>
      {#if adminTab === 'pending'}
        <AdminPending {api} />
      {:else if adminTab === 'reports'}
        <AdminReports {api} />
      {:else if adminTab === 'missing'}
        <AdminMissing {api} />
      {:else}
        <Admin {api} {me} />
      {/if}
    {:else}
      {#if !me.trusted}<p class="note">{t('editor.untrustedNote')}</p>{/if}
      <SongList {api} {me} />
    {/if}
  </main>
</div>
{/if}

<style>
  .page {
    max-width: 820px;
    margin: 0 auto;
    padding: 0 var(--space-6) var(--space-6);
  }

  /* Import and the song list need room for their tables. */
  .page.wide {
    max-width: 1320px;
  }

  /* Songs on this device: the whole width (task 1d-05 design). */
  .page.full {
    max-width: none;
    padding: 0 var(--space-7) var(--space-7);
  }

  /* The top bar of every editor page except the song editor, which has its own. */
  .bar {
    display: flex;
    align-items: center;
    gap: var(--space-4);
    flex-wrap: wrap;
    min-height: 52px;
    padding: var(--space-3) var(--space-7);
    background: var(--panel);
    border-bottom: 1px solid var(--line);
  }

  .bar .back {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
    font-size: var(--text-secondary);
    font-weight: 500;
    text-decoration: none;
  }

  .bar svg {
    fill: none;
    stroke: currentColor;
    stroke-width: 1.6;
    stroke-linecap: round;
    stroke-linejoin: round;
  }

  /* Page links in the top bar: the open page is underlined in amber. */
  .pages {
    display: flex;
    align-self: stretch;
    gap: var(--space-1);
    margin: calc(-1 * var(--space-3)) 0;
    flex-wrap: wrap;
  }

  .pages a {
    display: flex;
    align-items: center;
    padding: 0 var(--space-5);
    color: var(--text-muted);
    text-decoration: none;
    font-weight: 500;
    white-space: nowrap;
  }

  .pages a:hover {
    color: var(--text);
  }

  .pages a[aria-current='page'] {
    color: var(--text);
    font-weight: 600;
    box-shadow: inset 0 -2px 0 var(--accent);
  }

  .back,
  .crumbs a,
  .device-link {
    color: var(--accent);
    font-weight: 700;
  }

  .spacer {
    flex: 1;
  }

  .who {
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  main {
    display: flex;
    flex-direction: column;
    gap: var(--space-8);
    padding-top: var(--space-7);
  }

  .crumbs {
    margin-bottom: calc(-1 * var(--space-4));
  }

  .tabs {
    display: flex;
    gap: var(--space-2);
    flex-wrap: wrap;
    margin-bottom: calc(-1 * var(--space-4));
  }

  .tabs a {
    padding: var(--space-2) var(--space-4);
    border: 1px solid var(--line);
    border-radius: var(--radius-sm);
    color: var(--text);
    text-decoration: none;
    font-weight: 600;
  }

  .tabs a[aria-current='page'] {
    border-color: var(--accent);
    color: var(--accent);
  }


  /* Shared by the screens inside this page. */
  :global(.card) {
    padding: var(--space-8);
    background: var(--panel);
    border: 1px solid var(--line);
    border-radius: var(--radius-lg);
  }

  :global(.card h1) {
    margin: 0 0 var(--space-4);
    font-size: var(--text-title);
  }

  :global(.card form:not(.invite-form)) {
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    max-width: 420px;
  }

  :global(.card input),
  :global(.card select) {
    height: var(--control-md);
    padding: 0 var(--space-4);
    background: var(--bg);
    border: 1px solid var(--line-strong);
    border-radius: var(--radius-sm);
  }

  :global(.card button),
  :global(dialog button),
  .secondary {
    height: var(--control-md);
    padding: 0 var(--space-6);
    background: var(--accent);
    color: var(--on-accent);
    border: 0;
    border-radius: var(--radius-sm);
    font-weight: 700;
    cursor: pointer;
    align-self: flex-start;
  }

  .secondary {
    height: var(--control-md);
    padding: 0 var(--space-4);
    font-size: var(--text-secondary);
    background: var(--raised);
    color: var(--text);
    border: 1px solid var(--line);
    font-weight: 600;
  }

  :global(.card button:disabled) {
    opacity: 0.5;
    cursor: default;
  }

  :global(.note) {
    color: var(--text-muted);
    font-size: var(--text-secondary);
  }

  :global(.problem) {
    margin: 0;
    color: var(--danger);
    font-weight: 600;
  }
</style>
