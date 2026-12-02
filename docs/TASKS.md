# Tasks

Work top to bottom, one task at a time. Tick a task only when every check passes. Feature lists per release are in `PLAN.md` section 6.

## Before any code (owner, in parallel)

- [x] Choose an app name: **Sewa App** (सेवा एप in the Nepali interface). Decided 2026-12-01.
- [ ] Choose a domain.
- [x] Starter songs: the Nepali Christian Bhajan collection, 1,151 songs, in `data/songs/nepali-christian-bhajan/` (owner's decision 2026-12-02, `PLAN.md` section 10). Converted from OpenLyrics with the app's own reader; titles are the first lyric line, the hymnbook's "कोः" and verse numbers removed from the lyrics, 14 song orders that skipped a written section dropped. About 19 lines where the source merged a numbered verse into another section are left for an editor.
- [x] Nepali Bible: the Biblica® Open Nepali Contemporary Version (CC BY-SA 4.0), USFM from ebible.org, in `data/bible/npioncb/` (2026-12-02). Shipped as the default translation (`npioncb`); the invented sample translations are no longer shipped. The credit and the changes (footnotes and headings left out) are on the Help page (Sources and licenses) and in `data/bible/npioncb/README.md`. The Nepali New Revised Version (© Nepal Bible Society) was considered and not used: no permission.
- [ ] Decide: open source or free to use only.
- [ ] Find one or two churches willing to test.

## Release 1a: Present (static site, no server)

### 1a-01 Repository setup
- [x] Folders as in `CLAUDE.md`. Svelte + Vite + TypeScript app in `app/`. Cargo workspace for `crates/` and `tools/`.
- [x] Design tokens from `docs/DESIGN.md` as CSS custom properties. Fonts bundled locally.
- [x] Translation files for English and Nepali, with a tiny `t()` helper.
- [x] Check: `npm run dev` shows a page using the tokens and both fonts. `cargo test --workspace` runs.

### 1a-02 Output window proof
- [x] A hardcoded slide and a Present button that opens `/output` in a new window.
- [x] State sync over `BroadcastChannel` using the `state` message in `docs/DATA_SHAPES.md`. The output requests state on load.
- [x] Auto-fit text with balanced lines. Double-click and `F` toggle fullscreen. Fading hint. Hidden cursor.
- Check: changing the slide in one window updates the other instantly with the network disconnected. Reloading the output window restores the slide.

### 1a-03 Lyrics parser and slide builder (Rust, first Rust task)
- [x] `crates/lyrics`, built to WASM for the app. A thin TypeScript wrapper loads it.
- [x] Parse lyrics text into sections and stanzas by the rules in `docs/DATA_SHAPES.md`.
- [x] Build slides from parsed song, order, and lines per slide.
- [x] Unit tests: labels in English and Nepali, no labels, blank lines, long stanzas, order with repeats.
- [x] Check: tests pass. Changing lines per slide from 2 to 4 changes the slide count as expected.

### 1a-04 Slide tiles and live control
- [x] Middle panel with text-first tiles. One click shows a slide.
- [x] Next, Back, jump chips, and their shortcuts.
- [x] Clear text and Black as toggles, with the status label and live preview.
- [x] Check: a whole song can be run with the keyboard only. The status label always matches the output.

### 1a-05 Song library and search
- [x] Load `songs/index.json` and `songs/all.json` into IndexedDB with the manifest version.
- [x] Search by Devanagari, loose romanized text, and number.
- [x] Quick search dropdown with Add to list and Show now. Recent and favorites when empty.
- [x] Unit tests for romanized matching.
- Note: "Add to list" fills a minimal in-memory list until 1a-06. The library in `app/public/songs` is invented sample data until `tools/song-import` (1a-13).
- [x] Check: typing `prabhu`, `प्रभु`, or a number finds the right songs in under 50 ms on a slow laptop.

### 1a-06 Service list
- [x] Add, reorder (drag and menu), remove with undo. Saved to IndexedDB on every change.
- [x] Item icons, current item, finished items dimmed.
- [x] Multiple lists: new, rename, copy a previous service, delete with confirmation.
- [x] Up next strip and Go to next item. Next on the last slide moves to the next item.
- [x] Check: closing and reopening the browser keeps the lists.

### 1a-07 Bible importer (Rust)
- [x] `tools/bible-import`: reads the translation's source files and writes `manifest.json` and one JSON file per book.
- [x] Clear errors for malformed input. Unit tests on a tiny invented sample.
- Check: output matches the shapes in `docs/DATA_SHAPES.md`. Chapter and verse counts match the source for three spot-checked books.

### 1a-08 Bible in the app
- [x] Reference parser for Nepali and English names, aliases, and both digit sets. Unit tests.
- [x] Book files loaded on demand and cached.
- [x] Bible panel: verses per slide, reference on slide, previous and next chapter.
- Check: `यूहन्ना ३:१६`, `yuhanna 3:16`, and `John 3:16-18` all resolve.

### 1a-09 Display options and backgrounds
- [x] Display popover: lines per slide, text size nudge, Romanized toggle.
- [x] Automatic romanization of Devanagari for songs without `lyricsRoman`.
- [x] Background swatches and bundled images with overlay. Applies to the whole service.
- [x] Message to screen.
- Check: every option updates the preview and the output at once.

### 1a-10 Shell, settings, and states
- [x] Top bar with clock and Settings menu: light theme, Focus mode, language switch, shortcut help.
- [x] Collapsible right panel. Layout verified at 1366×768 and at phone width.
- [x] "Not presenting" state with the Present button. Warning when the output closes mid-service.
- [x] Empty list, no results, storage full, unsupported browser.
- Check: every interface string switches between Nepali and English.

### 1a-11 Recovery and pre-service check
- [x] Save operator state on every change and restore it on reload.
- [x] Pre-service check screen.
- Check: killing the browser mid-song and reopening returns to the same slide.

### 1a-12 Offline and install
- [x] Service worker caching the app shell, fonts, songs, and Bible. Brotli precompressed files.
- [x] Install prompt. Update prompt that waits for the user and never appears while presenting.
- [x] Background check of `songs/manifest.json` when online.
- Check: after one visit, the whole app works in airplane mode, including search, Bible, and presenting.

### 1a-13 First run, help, and starter content
- [x] Sample service list and tips on first run.
- [x] Help page: projector setup, extend display, fullscreen, install.
- [x] `tools/song-import`: turns the starter songs (plain text) into the library files.
- [ ] Terms, privacy, and copyright contact pages (text supplied by the owner). The pages exist in `info.html` with placeholders; waiting for the owner's text.
- Check: a new user can present a song within one minute without instructions.

### 1a-14 Deploy and field test
- [ ] Static deploy (Cloudflare Pages, or Caddy on the server).
- [ ] Anonymous count of services presented.
- [ ] Run the quality checks in `PLAN.md` section 8.
  - 2026-11-30, automated in headless Edge on Windows: a whole service run keyboard-only with the server stopped (production build, after one visit) passed: 6 items, 24 slides, Clear, Black, Next keeping Clear, no errors. Devanagari renders correctly in Edge on Windows.
  - Fixed: with the CPU slowed 6x (a stand-in for an old laptop), each Next took about 0.6 s, with spikes near 4 s. A trace showed the cause: text fitting searched font sizes by bisection, about 34 forced layouts per Next across the preview and the projector. `fitText` (app/src/lib/fit/fit.ts) now calculates the size from one measurement and checks it, and finished fits are cached. After: 12 layouts per Next, 63 ms typical and 272 ms worst at 6x, 19 ms of CPU per Next at normal speed (was 93 ms). Sizes are 98.7 to 100% of the exact search on real slides, same wrap decisions, no overflow.
  - Still to do by hand: a real slow laptop and a cheap Android phone, and the real service test.
- Check: two real services run without a blocking problem. Feedback is written into the backlog below.

## Release 1b: Contribute (adds the Rust server)

- [x] **1b-01 Server skeleton:** Axum, SQLite with migrations, static file serving, config from environment, health check, systemd unit, Caddy config. (`server/`, deploy files in `server/deploy/`.)
- [x] **1b-02 Editors and sessions:** tables, argon2, login and logout, session cookie, auth extractor, rate-limited login, admin invite and remove. Screens in `editor.html` (separate from the operator screen): login, accept an invite (link with the token after `#`), and Manage editors (invite link with Copy and WhatsApp, list, remove with confirmation).
- [x] **1b-03 Song API:** create, update with version check, drafts, publish, version history, restore. Publishing rebuilds the library files and manifest. Publishing is for trusted editors until 1b-10 adds approval; there is no way yet for an admin to mark an editor trusted (add with 1b-10).
- [x] **1b-04 Song editor screen:** fields, lyrics text area with highlighted labels, live preview, order chips, Save draft and Publish, version history.
- [x] **1b-05 Editor tools:** smart paste, Preeti conversion (Rust crate built to WASM, with tests), Roman typing, long-line and duplicate warnings.
- [x] **1b-06 Device-only library:** create and edit songs stored in IndexedDB, shown in search with a marker, backup reminder. In `editor.html#device` with no account (also offline or without a server), using the song editor without Publish or history; delete asks first. Settings → My songs on this device opens it in a new tab; the operator's search updates at once over `BroadcastChannel`. The reminder offers a backup file with the device songs; 1b-08 adds lists and settings to it and backup import.
- [x] **1b-07 Import:** plain text and OpenLyrics parsers (Rust to WASM, with tests), zip support, preview table, destination choice, bulk import endpoint for editors. In `editor.html#import`: to this device without an account, or for editors to the shared library as drafts (sent 50 per request). The readers are `crates/formats` with `quick-xml`; the WASM (259 KB, 125 KB compressed) loads only on the import screen and is not part of the offline download.
- [x] **1b-08 Export:** plain text, OpenLyrics, and full backup. Full backup import. In `editor.html#export` (no account; also from Settings → Export and backup): export this device's songs or the public library, download the full backup, and restore one after a summary and a confirmation. The writers are in `crates/formats`; a small store-only zip writer is in `app/src/lib/formats/zipWrite.ts`.
- [x] **1b-09 Reports and missing songs:** report a mistake, missing-song log, admin views. Operator: "Report a mistake" next to an open public song's title (a dialog with a note), and "Report missing song" under a search with no results. Admin: tabs Editors, Reports (open first, link to the song, Mark resolved), Missing songs (most asked first, Add this song opens a new song with the search as its title, Dismiss).
- [x] **1b-10 Approval:** pending changes for untrusted editors, admin approve and reject. New editors see "Submit version N for approval" instead of Publish, and the request's state on the song (waiting, or sent back with the admin's note); the song list marks waiting songs. Admin: a "Waiting for approval" tab (Approve and publish, or Send back with a note) and a trust toggle in the editors list ("Let publish" / "Needs approval").
- [x] **1b-11 Operations:** nightly SQLite backup, uptime alert, request size limits. The server writes a `VACUUM INTO` copy when the newest backup is about a day old (checked hourly; `WEBPRESENT_BACKUP_DIR`, default `backups/` next to the database; the newest 14 kept), and `server backup` makes one at once. `/api/health` reports `backup` (ok, stale after two days, or off). `server/deploy/uptime-check.sh` with a systemd timer pings an outside heartbeat URL every 5 minutes only while the health check and backups are fine. Bodies: 16 KB on every route except song saves and imports (1 MB). Still to do on the real server: install the timer and set up the heartbeat check, and copy backups off the machine.

## Release 1c: Connect

- [x] **1c-01 Shared lists:** create and open by link, size and rate limits, expiry job, "not in your library" items, share to WhatsApp. List menu → Share list… makes a link (Copy, WhatsApp, and the phone's share sheet where there is one). Opening a `#list=` link shows what it holds and adds a copy on "Add to my lists".
- [x] **1c-02 Relay:** WebSocket rooms in memory, display and remote roles, short codes, limits, cleanup when the operator leaves. Operator: Settings → Other screens and phones (Start, the two codes, devices connected, Stop with confirmation) and a top-bar chip with the device count, or a warning while the connection is lost. Live states go over the relay as well as `BroadcastChannel`; the relay is never needed for the projector on the same laptop.
- [x] **1c-03 Extra displays:** display link and QR, wake lock, reconnect keeping the last slide, fullscreen hint. The devices panel shows the screens link with Copy and a QR code (drawn from `qrcode-generator`, MIT, about 7 KB compressed, loaded only when the panel opens). Screens open `output.html#code=…` or type the code at `output.html#join`. A server restart is survived: the operator page restores its room with the same keys, and screens reconnect by themselves.
- [x] **1c-04 Phone remote:** remote page with Next, Back, Clear, Black, jumps, current and next slide, lock toggle. `remote.html` (about 3 KB of script compressed); the devices panel shows its link and QR code.
- [x] **1c-05 P2P:** WebRTC data channel signaled through the relay, automatic fallback, test on the same Wi-Fi with the internet unplugged after connecting. Checked in headless Edge on one machine: with the server stopped after the links formed, the operator's Next, and the phone's Next and Black, still reached the screen. Still to do by hand: real devices on a church Wi-Fi with the internet unplugged.
- [x] **1c-06 Load check:** many idle relay connections on the real server, with a ceiling set from the result. `tools/relay-load` opens rooms of an operator and 20 screens that behave like real ones (ping every 2 s, a slide every 5 s, heartbeats back) and reports failures, drops, and slide delay. Run here (release build, Windows laptop, the tool on the same machine), after cutting the WebSocket buffers from the library's 128 KB to 4 KB (they had cost about 130 KB per idle connection):

  | Rooms × screens | Connections | Failed / dropped | Slide delay p50 / p99 / max | Server memory | CPU |
  |---|---|---|---|---|---|
  | 50 × 20 | 1,050 | 0 / 0 | 0.4 / 0.7 / 1.4 ms | 20 MB | 5% of a core |
  | 150 × 20 | 3,150 | 0 / 0 | 0.3 / 0.6 / 0.9 ms | 43 MB | 13% |
  | 300 × 20 | 6,300 | 0 / 0 | 0.4 / 1.0 / 5.9 ms | 77 MB | 34% |

  Ceiling: `WEBPRESENT_MAX_ROOMS` defaults to 300 (what was measured comfortable). Still to do: run it on the real server once it is chosen (`WEBPRESENT_ROOMS_PER_ADDRESS=100000` for the test only) and set the ceiling there.

## Release 1d: Polish (operator and editor screens)

Added 2026-12-01 by the owner, from the design mockups (canvas "Song editor redesign"). Screens only: no change to stored data or to the server unless a task says so. Every new string goes in the translation files; the owner checks the Nepali.

### 1d-01 Operator polish
- [x] Small section labels in the Nepali interface: 13px, no letter spacing (Devanagari reads badly small and tracked). English keeps 11px uppercase. Done with two tokens under `:root:lang(ne)` in `tokens.css`, so it applies to every screen.
- [x] Live status in two parts: the state in bold, the detail under it in smaller text. The text is split at its " · " (`statusParts` in `operator/status.ts`); the top bar's small status keeps one line.
- [x] Next and Back look disabled (neutral grey) when they can do nothing, with a one-line hint to pick a slide while nothing has been shown.
- [x] Slide tiles show their number beside the section name (Devanagari digits in Nepali).
- [x] The two output-window buttons become icon buttons with a tooltip and an accessible name, so the row fits in Nepali.
- Check: at 1366×768 in Nepali and English, nothing in the right panel wraps badly or clips; the live state is still always visible (hard rule 7); contrast at least 4.5:1.

### 1d-02 Shortcut strip
- [x] First find out what the empty band at the bottom of the operator screen is for. It is the footer, which `docs/DESIGN.md` gives to status (update ready, save problem, offline) and the undo toast. Decision: the strip shows only while the footer has none of those, and steps aside for any of them.
- [x] Show the main keys there: Space, arrows, T, B, / and ? (a button that opens the shortcuts dialog). Hidden in focus mode and below 900px wide. `operator/ShortcutStrip.svelte`.
- Check: the keys shown match the real shortcuts; the strip never covers a control.

### 1d-03 Icons and grouped Settings menu
- [x] A small inline SVG icon set (stroke icons, no dependency, no icon font): `app/src/lib/icons/`. Added to `docs/DESIGN.md` section 1.
- [x] Settings menu: the same items in four groups (Appearance, This service, Songs, Help) with icons; the on/off items drawn as switches. The live panel's output buttons use the same set. Main script grew 1.6 KB compressed for 1d-02 and 1d-03 together.
- Check: every item is still reachable by keyboard with the same roles; no item was lost; the bundle grows by under 2 KB compressed.

### 1d-04 Small-screen operator
- [x] Top bar: from 701 to 1100px wide the Settings button shows only its icon, with a tooltip and an accessible name. (The clock and the devices chip keep their text; they are short.)
- [x] The live panel collapses to a narrow rail (`operator/LiveRail.svelte`): expand, live status, a sketch of the screen (colour and first line, not a fitted slide, to keep Next fast), Present, Next, Back, Clear, Black, Background, Message. The choice is remembered. It replaces the old collapsed mode with the status in the top bar. From 701 to 1100px the rail is used by default; at 700px and under the panels still stack.
- [x] Update the layout section of `docs/DESIGN.md`.
- Checked in headless Chrome: at 1024×768 and 900×700 the tiles, the live state, and Next are on screen with no page scroll. Also: the empty phone footer no longer covers the page while scrolling.
- Check: at 1024×768 and at about 900px wide, the slide tiles, the live state, and Next are all on screen without scrolling.

### 1d-05 Song editor redesign
- [x] Editor: sticky top bar with Save and the unsaved state; title, romanized title, and language in one row; lyrics box fills the height, with line numbers and long lines marked on their own row ("!" and a red wash; the warning list stays for screen readers); 16:9 slide previews with lines per slide, numbered; order chips under the previews in a side panel that stays in view; Details folded under the lyrics with a one-line summary (license, songbook and number, authors). A refused save that points at a Details field opens it first.
- [x] New song: an empty state over the lyrics box that asks for the lyrics to be pasted (Paste and clean up), and says typing works too.
- [x] Songs on this device: full-width table (number, title with its romanized form, last changed) with search (loose Devanagari, roman, number) and a New song button; the backup reminder stays.
- Checked in headless Chrome in device mode (empty, filled, saved, list, search). Not checked: the logged-in editor with a server song (publish, approval, history), because the test profile has no account. Those parts moved on the screen but their code did not change.
- Check: everything the current editor can do is still there (smart paste, Preeti, Roman typing, warnings, history, publish and approval); usable at 1366×768.

### 1d-06 Bulk actions
- [x] Editor, lines selected: Make a section, Split long lines, Join lines, Convert Preeti, Duplicate, Move up and down, Delete lines. Find and replace (exact text, all at once). A bar above the lyrics box appears while lines are selected; every action goes through the existing Undo. Pure functions in `editor/lineOps.ts` with unit tests. A new section's label is the next verse number in the song's language (पद ४ or Verse 4), selected so typing replaces it.
- [x] Songs on this device, songs selected: Export (text or OpenLyrics), Add to service list, Set details, Delete. Checkboxes with "select all shown"; Delete asks first and offers Undo, and so does Set details. Add to service list asks an open operator tab over `BroadcastChannel` to add the songs itself (one undo step there), and writes the stored current list only when no operator answers (`lib/lists/addFromElsewhere.ts`). Export code moved to `lib/formats/exportSongs.ts`, shared with the Export screen.
  - **Not built: Send to shared library.** It conflicts with hard rule 4 (device songs leave the device only in a file the user exports). Within the rule: Export, then Import to the shared library. Owner to decide.
- [x] Shared library, songs selected: Publish, with a dialog that lists what will be published and what stays a draft and why (already published, no lyrics, copyright missing, license not known, already waiting for approval: the same checks as the server's publish rules in `crates/songs`). Untrusted editors send for approval instead. No new server endpoint: the dialog reads each chosen song (4 at a time) and then publishes or submits them one by one, so one refusal does not stop the rest. Planner in `editor/bulkPublish.ts` with unit tests. Also fixed: a song waiting for approval no longer breaks its row in the song list.
- [x] Every delete has an undo or a confirmation (hard rule 6). Device songs leave the device only in an exported file (hard rule 4).

### 1d-07 Shared song list redesign
- [x] Design on the canvas "Editor Song List" (laptop, songs selected, phone). Asked for by the owner on 2026-12-01.
- [x] Status tabs with counts, search (also by the romanized title, `/` to focus), sort by last changed, number, or title. Pure functions in `editor/songListView.ts` with unit tests.
- [x] Table: number, title with romanized title, status with icon and words, version, last changed and by whom. The server's song list now sends `titleRoman` and `updatedBy` (the editor's email). 200 rows drawn at a time with Show more, so a library of a thousand songs stays quick.
- [x] Selection bar in place of the column names: Publish (or Send for approval), Export (text or OpenLyrics, from the songs as saved), Clear. Phone: two-line rows, checkboxes after Select.
- [x] Editor top bar: page links (Songs, This device, Import, Export, Admin) replace the row of links under the welcome line. Language switch labels shortened to En | ने on every page.

### 1d-08 Bulk copyright and license
- [x] Asked for by the owner on 2026-12-01: most of the shared library (about 1,150 imported drafts) cannot be published until each song has a copyright line and a license of permission or public domain.
- [x] `POST /api/songs/details`: one change (copyright, license, authors, songbook) applied to up to 2000 songs in one transaction, each changed song saved as a new version. "Only songs with no copyright yet" leaves songs that have one alone. A dry run says what would change without saving. The rule is `songs::details` (shared crate, unit tested); the route has an end-to-end test.
- [x] Song list: a Missing copyright tab, and "Set copyright…" on the selection bar. The dialog checks first (the confirmation, hard rule 6), saves, then offers to publish the changed songs. Each change is also in every song's version history, where it can be restored.
- [ ] Not done: one Undo for the whole change (each song's history can restore it one song at a time). Listed in the Backlog.
- Checked in headless Chrome: line actions and Undo; device list details, add to list (with and without an operator tab), delete and Undo, including deleting every song. Bulk publish and send-for-approval against a throwaway server and database on port 8799 (admin and a new editor). Not checked: 50 songs at once.

## Phase 2

Started 2026-12-01 by the owner, before the church field test (`PLAN.md` section 9). Same rules as before: one task at a time, every string translatable, tests with invented lines only. A task marked **Owner** needs something from the owner before or during the build.

## Release 2a: Bible and FreeShow

### 2a-01 Bible side by side
- [x] A second sample translation in English (`data/bible/sample-en`, invented lines, same books and verse numbers as `sample`), built by `tools/bible-import`. The importer also writes `bible/index.json`, the list of translations, so the app knows what it can offer.
- [x] Choose a second translation in the Bible panel (or none). The choice is remembered (a device setting, also in the full backup).
- [x] Slides show each verse in both translations, the first above the second (second smaller), with both references. Verses per slide counts verse pairs. Remote screens and the phone remote get the same slide in the message, as today. The second translation travels in the slide's existing `roman` field, so screens still running an older copy of the app (hard rule 5) show it as well.
- [x] A verse missing in one translation shows the other alone, never a blank. Pure functions in `lib/bible/passage.ts` with unit tests.
- [x] Fixed on the way: text that does not fit on one row even at the smallest size now wraps instead of running off the screen (`lib/fit/fit.ts`, with a test). Two verses on a slide overflowed the small live preview before this task too.
- Done: on a 1536×730 window (close to 1366×768) a two-verse pair slide fits with room to spare at the default size; the choice survives a reload; the offline download includes `bible/index.json` and the English sample. Not done by hand yet: Next with the CPU slowed 6x (the fit still takes at most 8 layouts, checked by the tests), and a real offline visit.
- Check: at 1366×768 a two-verse pair slide fits without overflow at the default size; Next stays fast (CPU slowed 6x, as in 1a-14); works offline after one visit.
- **Owner:** the real English translation and its license (with the Nepali one, `PLAN.md` section 10).

### 2a-02 Bible keyword search
- [x] `tools/bible-import` writes a small word index per translation (`words.json`; Devanagari folded the same way as song search; English lowercased), loaded only when a keyword search runs. The importer stores words as written and the app folds them, so the folding rules stay in one place (`foldWord` is a fast one-pass version of `looseDevanagari`, checked equal to it by a test).
- [x] The search box finds verses by words when the text is not a reference: results show the reference and the verse with the words marked; Enter adds, Shift+Enter shows now, as for references. Each word matches words that start with it, so a postposition joined to a word (प्रेमको) does not hide it.
- [x] Unit tests for the index and the matching (invented lines): Rust (`words.rs`) and TypeScript (`words.test.ts`), with the same small Bible in both.
- Check, measured on a synthetic Bible-sized text (31,200 verses, 29,250 different words, Zipf-like word frequencies), since no licensed Bible is in the repository yet:
  - Index size: 2.8 MB, **0.90 MB with Brotli**: under 1 MB, with little room. If a real translation goes over, leave out the few words found in most verses (a search for them finds nothing useful).
  - Search time once the index is loaded: under 5 ms here, so about 30 ms with the CPU slowed 6x. **The first word search of a visit** also reads the index: 70 to 120 ms here (parse 25 to 50, fold and sort about 50), so roughly 0.4 to 0.7 s slowed 6x. To keep that out of the operator's way, the index starts loading when typing starts, before the 3-letter and 150 ms point where the search runs. Not yet measured on a real slow laptop.
  - Reference lookup is unchanged (`John 3:16` still gives only the passage row; checked in the browser).

### 2a-03 FreeShow import
- [x] A reader in `crates/formats` (`freeshow_read.rs`) for FreeShow `.show` files and `.project` files (several shows, in service order; media and other items skipped): title, lyrics from the slide text, sections from the slides, song order from the active layout, and author, copyright, CCLI, and number from the show's details. Text styles, media, chords, and notes are dropped, and the preview table says so.
  - **Changed from the plan:** "slides of the same group joined back into one section" would be wrong. In the owner's 3,551 FreeShow files almost every slide is its own group, named "Verse" (8,555 slides) or left blank (7,891), and FreeShow numbers them. So each parent slide (with its `children`) is one section, each slide one stanza (hard rule 3: plain text, re-split at show time), and a slide listed again in the layout is the section sung again. This is also FreeShow's own model (its source) and what 2a-04 writes.
  - The song number goes under a songbook named "FreeShow", since a number needs a songbook name (Set details can rename it for many songs). CCLI has no field of its own: it is kept on the copyright line.
  - Shows FreeShow made from a Bible passage are marked and start unticked.
- [x] Preeti text is converted (hard rule 2), before section labels are written so the labels are not converted too. Same preview table, duplicate check, and destinations as the other formats.
- [x] Unit tests from small invented `.show` and `.project` files, shaped like the owner's real ones (10 in Rust, plus the preview and the reader choice in TypeScript). 2a-04's check passes: an exported song reads back to the same song.
- Checked on the owner's 3,551 real `.show` files (counts only; none of them is in the repository): every file reads, all 3,551 songs can be imported, 15 are marked as Bible passages, 25 have a song order with repeats, 11 had media and 8 had chords left out; about 1 ms per file.
- Fixed on the way: a long title (a number, then the title in two languages) gave an id over the 80-letter limit and the song was refused, from any format. `songs::id_for` now shortens the id on a whole word (39 of the owner's songs).

### 2a-04 FreeShow export
- [x] A writer in `crates/formats` (`freeshow.rs`, with tests): one `.show` file per song (a zip for several), slides built with the operator's lines per slide (the current service list's on this device; 2 when there is none), each slide in its section's group, and a layout in the song order. The shape follows FreeShow's own source (`src/types/Show.ts` and its text converter), read on 2026-12-01: a section is one parent slide with its further slides as `children`; the layout lists parent slides, so a repeated chorus is the same slide listed again.
- [x] "FreeShow" on the Export screen and in the device songs' Export menu (also in the shared library's Export menu, task 1d-07).
- The import/export WASM grew by about 9 KB compressed (114 → 123 KB); it loads only on the import and export screens. No new dependency in the build (`serde_json` is for tests only; the browser writes the JSON).
- Check, still to do: an exported song opens in FreeShow with the right sections and order (**owner, by hand**: a sample file is ready, made from the invented sample song "प्रभु मेरो ज्योति"). Built before 2a-03, so "reads back through 2a-03 to the same song" is checked when 2a-03 is built. FreeShow's own saving code was not found in its source, so the outer `[id, show]` form is taken from its reader, which accepts it.

## Release 2b: Organise and print

### 2b-01 Collections and tags
- [x] Tags on songs (Christmas, communion, children, and the church's own). Public tags are set by editors and published with the song (a Tags field in the song editor's Details); the search index carries them (`g`). A church's own tags and its favourites stay on the device (hard rule 4) and go in the full backup; they are set with a Tags button beside an open song's title on the operator screen, with Undo after a removal. Pure functions in `lib/songs/tags.ts` with tests.
- [x] Filter search by a tag; a tag shows as a collection under the search box (chips with song counts; typing searches within the chosen one).
- Check: tags survive export and import: OpenLyrics themes and plain text (the existing round-trip tests), full backup (church tags, with a merge test). FreeShow has no place for tags. Checked in the browser: collections, searching in one, adding, removing, and undoing a church tag.
- Four invented sample songs got tags (Praise, Christmas, Thanksgiving, Children), so collections can be tried with the sample library.

### 2b-02 Tune reference link
- [x] An optional tune link per song (a web address, checked to be http or https), shown in the editor and beside the song's title for the operator. Never opened during presenting by itself.
  - Editor: a "Tune link" field in Details, with Open ↗ beside it once the address is valid. A bad link is caught before saving with a message that says what is wrong; device songs get the same check as the server (`prepareDeviceSong`).
  - Operator: "Tune ↗" before Report a mistake, only when the song has a valid link; it opens a new tab (`noopener noreferrer`) on a click, and nothing on the projector or other screens changes. The hover tip names the site.
  - Pure functions in `lib/songs/tune.ts` with tests. One invented sample song has an `example.org` tune link.

### 2b-03 Printable lyric sheets
- [x] Print a song, a selection, or the whole service list: the browser's print to paper or PDF, with a print stylesheet (no PDF library). Title, sections in order, number and copyright line.
  - A separate page, `print.html`, in a new tab, so printing never touches the operator screen. The page that prints keeps the sheets on this device (IndexedDB `meta`, `print.job`) and the tab reads them: nothing goes over the network. `print.html#job=last` shows the last sheets again.
  - From: the service list menu (Print lyric sheets: the whole list, songs in the service's order and Bible passages with their verses), each list item's menu (Print), and the selection bars of Songs on this device and the shared library (drafts too).
  - A sheet: number and title, the sections in order with their labels, authors and the copyright line. A section sung again shows just its label "(again)", or the words in full with "Write repeated sections out in full". A section is never split across pages and a song stays on one page where it fits; "Each song on a new page" forces it. A4, Noto Sans Devanagari (bundled), line height 1.8.
  - Pure functions in `lib/print/sheet.ts` with tests. The print page's script is 1.6 KB compressed (it does not load the lyrics engine).
- Check, still to do (**owner, by hand**): Devanagari prints correctly from Chrome and Edge on Windows, to paper and to PDF. Checked here: the sheets on screen in the browser.

### 2b-04 Bikram Sambat dates
- [x] Bikram Sambat dates beside English dates in the Nepali interface (service list names, last changed, version history), from a small table of month lengths with unit tests. Shown as "२०२४-०१-१५ (१ माघ २०८०)" wherever a date is shown in Nepali (`displayDate`, used by the editor's `shortDate` and the service list picker); the English interface is unchanged.
  - The table (`lib/dates/bikramSambat.ts`) covers BS 2075 to 2086 (about April 2018 to April 2030): only the years where two independent published tables agree exactly (sonill/nepali-dates, MIT; amitgaru/nepali-datetime, Apache-2.0) and every year has 365 or 366 days. They disagree on 2087, 2097 and 2100, and one gives 2087 367 days, so later years wait for an official table. Outside the table no BS date is shown, never a guessed one.
  - Anchored on 1 Baishakh 2080 = 14 April 2023. One source's own example (15 Magh 2080 = 27 January 2024) disagrees with that by two days; the anchor was kept because it agrees with 1 Magh 2080 = 15 January 2024 and 1 Baishakh 2081 = 13 April 2024 through the table.
- Check, still to do (**owner, by hand**): the dates in the tests match a printed Nepali calendar: 1 Baishakh 2080 = 14 April 2023, 1 Magh 2080 = 15 January 2024, 1 Baishakh 2081 = 13 April 2024, 1 Baishakh 2082 = 14 April 2025, and a few dates in 2083.

### 2b-05 Library transfer by USB
- [x] Save the public library and the Bible with the full backup into one file, and load it on a device that has opened the app once, so a church without internet can be set up from a USB stick.
  - **Changed from the plan (owner, 2026-12-02):** "a device that has never been online" and "opens the app from the file" cannot be done with a plain file: a browser does not run this app (its scripts, WASM, and offline cache) from a file on a USB stick. The device opens the app once with internet (at home, or on a phone hotspot); the offline cache then holds the app, and the file brings the library, the Bible, and the church's own data with no internet. A "portable app on the stick" (the app files with the Rust server as a local web server) was the other choice; it is in the Backlog.
  - Export screen: "Transfer to a church without internet", Save a transfer file: the full backup, the song library (version, search rows, every song), and every Bible translation (manifest, books, word index), as gzip JSON (`lib/backup/transfer.ts`). Restore accepts it as well as a backup: the usual summary plus the library and the translations, then the backup is merged, the library replaced only by a newer one, and the translations stored on the device.
  - The word index (2a-02) is now also read from the device first, so word search works for a translation that came by USB.
  - Tests play out a transfer: built on one device, gzipped, read back, and loaded on a second device with no network, where the library, a Bible book, and word search work; an older library never replaces a newer one.
- Check: a browser that has opened the app once, then offline, loads the file and presents a song and a passage. Checked here: the file is made from the Export screen (5.9 KB with the samples) and holds the library, both translations with their word indexes, and the backup; loading it is covered by the tests. Still to do by hand on a second device (**owner**).

## Release 2c: Musicians and stage

### 2c-01 Chords and key
- [x] Chords written inline in the lyrics in ChordPro style (`[G]`), never shown on the projector or remote screens; the song has a key. `PLAN.md` and `docs/DATA_SHAPES.md` updated first, since this changes the stored lyrics (hard rule 3).
  - A bracket is a chord only when it holds a chord name (`is_chord` in `crates/lyrics/src/chords.rs`); `[Chorus]` and `[x2]` stay text. The parser takes chords out of every line and keeps their places (`chords` on stanzas and slides: a letter position and the chord), so the projector, remote screens, search, long-line warnings and Preeti detection see only the words. A line of only chords is not a slide line.
  - Song editor: a Key field (with the common keys offered); a key that is not a key is a problem, like a bad tune link. OpenLyrics reads and writes `<chord>` and `<key>`; plain text has a `key:` header.
- [x] Transposition by semitone for the stage display and printed sheets.
  - The steps belong to the song in this service (`transpose` on the list item, -11 to 11), set in the Display popover's Chords row (−, the key as sung "G → A", +; the middle button goes back). Only shown for a song in the list that has chords. Sharps or flats follow the new key (F, Bb, Eb, Ab, Db and their minors use flats).
  - Printed sheets: chords above the letters they start on, in the service's key, with the key beside the title; "Chords" in the toolbar hides them. The stage display (2c-02) will use the same steps.
- [x] ChordPro import and export (`.cho`, `.chordpro`, `.chopro`, `.crd`, `.pro`; `crates/formats/src/chordpro.rs`): title, artist/composer/lyricist, copyright, key, `{start_of_verse}` / `{soc}` and the like (and `{comment}` labels) as sections, `{chorus}` as the chorus again, inline chords kept. Export from the editor's Export screen and the selection bars.
- Check: a song with `[G]` chords shows no chords on the projector or a remote screen; the Display popover moves them and the printed sheet shows them moved; a `.cho` file imports with its chords and key and exports back. Checked here: unit tests (Rust 201, app 307) and type checks. Still to do by hand (**owner**): import a ChordPro file from another app, and print a sheet with chords.

### 2c-02 Stage display
- [x] A stage screen (`stage.html`, by code like the other screens): current and next slide, chords when the song has them, the clock, a timer, and a message to the stage only. The timer comes with 2c-03.
  - Opens on this laptop with no network (Devices dialog: "Open a stage display on this laptop", over `BroadcastChannel`), or on another screen with the screen code (`stage.html#code=`, link in the Devices dialog; `#join` to type it). The connection code moved out of the output window into `lib/live/screen.svelte.ts` and `JoinForm.svelte`, shared by both.
  - Shows the clock, the title and position, what the projector shows (words, cleared, black), the stage message, the slide with its chords (moved by the service's transposition) and the next slide with its chords.
  - States carry `slide.chords`, `next.chords` and `stageMessage`; the projector and remotes ignore them. A stage screen says `role: "stage"`, so it never counts as the output being open (hard rule 7); the Devices dialog counts stage screens apart.
  - Live panel: a Stage message field, shown while a stage screen is open or a stage message is out (`MessageField.svelte`, shared with Message).
- Check: open a stage display from the Devices dialog; it follows Next and Back, shows chords moved by the Display popover's Chords row, shows Clear and Black, and shows the stage message, which never appears on the output window. With only the stage display open the live status still says not presenting. Checked here: unit tests (stage messages, chords, and counting), and in the browser the stage display on this laptop followed the operator (slide, next slide, clock, title, position, words on screen). Still to do by hand (**owner**): the stage message and chords in the browser, and a stage display on another device by code.

### 2c-03 Service timer
- [x] A countdown or count-up timer started from the operator screen, shown on the stage display and, by choice, on the main screen.
  - Live panel, Timer: minutes and Count down, or Count up; then the time with Pause/Resume and Stop timer, and "Show on the main screen too". A countdown past zero keeps going as time over ("−0:12", in red).
  - Every state carries the timer as it stands when sent (`timer: { mode, running, ms, onScreen }`); each screen counts on from when the state arrived, so device clocks never matter. Pure functions in `lib/live/timer.ts` with tests; `TimerText.svelte` draws it.
  - Stage display: beside the clock, in amber. Main screen: small in the top right corner when chosen (not on Black); the live preview shows it the same way.
- Check: start a 1-minute countdown; the stage display and, with the box ticked, the output window count down together and go red past zero; Pause holds the time everywhere. Checked here: unit tests, and in the browser a countdown on the operator panel, the stage display (in step), and the live preview's corner.

## Release 2d: Screens and congregation

### 2d-01 Video backgrounds
- [x] A local video file chosen on the operator's laptop as a background for the local output window (stored in IndexedDB, muted, looping). Not sent to remote screens.
  - Live panel, Background: "Add video…" stores the file in IndexedDB (`media` store, database version 5; video files only, up to 500 MB each and 12 videos) and uses it; each stored video is a swatch with a remove button (asks first). Removing the video in use moves the list to the first colour. `lib/media/videos.ts`, with tests.
  - The background is `{ type: "video", value: <video id> }` in the list settings. The output window on this laptop reads the file from IndexedDB itself and plays it muted and looping under the dark readability overlay; the element stays while slides change, so Next never restarts it. The operator's preview shows one still frame, so the laptop decodes one video only.
  - Screens on other devices (relay and direct links) get black instead; sharing a list sends the default background; backups do not include videos (a restored list that names a missing video shows black).
- Check: Next stays fast on the slowed CPU with a video playing. Checked here: unit tests (storing, limits, black for other devices, sharing), and the Add video button in the browser. Still to do by hand (**owner**): add a video, present it on the output window, and press Next with the CPU slowed (Chrome DevTools, Performance, CPU 4× slowdown); remove it.

### 2d-02 Custom image backgrounds on remote screens
- [x] A church's own image sent once to remote screens over the relay (size limit, resized in the browser first). Changes `PLAN.md` decision "remote displays use built-in backgrounds only" (changed there).
  - Live panel, Background: "Add image…" draws the picture at most 1920×1080 on a canvas and keeps it as JPEG of at most 300 KB (lower quality, then smaller, until it fits; no library), in the `media` store with the videos (up to 24 images). Swatches show the image; remove asks first. `lib/media/images.ts`.
  - The background is `{ type: "custom", value: <image id> }`. The output window on this laptop reads it from IndexedDB. A screen on another device that lacks it sends `request-image` (with the state, then with its heartbeat, at most every 6 seconds); the operator sends it as `image-part` messages of 40,000 base64 characters (at most 12, under the relay's 64 KB per message) over the relay and direct links, at most once per 5 seconds per image, and once when it is chosen. The screen joins the pieces (`lib/live/imageParts.ts`, tested) and keeps the image in memory; black until it arrives. The relay needed no change.
  - Like videos, own images are not shared with a list or put in backups.
- Check: add a photo, present it, and open a screen by code on another device: the photo appears there within a few seconds, and again after that screen reloads. Checked here: unit tests (pieces, limits, requests, sharing, resizing sizes), type checks. Still to do by hand (**owner**): add a photo and see it on a screen joined by code, then on a second screen.

### 2d-03 QR follow-along
- [x] A view-only follow-along page for the congregation's phones, by QR code, through the relay with its own limits (a separate cap per room).
  - Each room has a fourth key, a follow code. Phones that join with it are followers: they receive only the operator's `follow` messages (the words on screen, the reference, the title, and Clear or Black; no chords, stage message, timer, or background) and send nothing (the relay drops it). The room keeps the last `follow` message and gives it to each phone that joins, so phones never ask the operator. Caps: 250 phones per room, apart from the 20 screens and remotes, and 5000 on the server (`WEBPRESENT_MAX_FOLLOWERS`). The operator is told the count (`followers`). Keys saved by an older app get a follow code when the room is restored.
  - The operator sends a `follow` message through the relay only, and only when what a phone shows changed (a timer, background, or stage message change sends nothing).
  - `follow.html`: the words large and centred on a dark page, the item's title, A−/A+ text size (remembered on the phone), keeps the screen on; "The words will show here when they are on the screen" while nothing is showing. The code form (`#join`, or after a wrong code) is the screens' one, now `JoinForm` with props. One relay connection; no direct link, no heartbeats.
  - Devices dialog: the follow code, its QR code and link, "Phones following: n", and "Show the QR code on the screens", which puts the QR code and the code over the slide on every screen (and the preview), not on Black.
  - Found while checking: a database upgrade could wait for ever behind another window of the app, and a blocked open failed for good. Every window now closes its connection when a newer version asks (`onversionchange`), and a blocked open waits and warns instead of failing.
- Check: the relay load check (1c-06) run again with follow-along phones. Done (`relay-load --rooms 20 --devices 5 --followers 200 --seconds 30`, release build, this laptop): 4120 connections (4000 phones), none failed or dropped; every phone got every slide (24,000); phone delay p50 2.8 ms, p95 13 ms, p99 575 ms (the joining burst); screens p50 0.6 ms. The server used about 53 MB with all connected (about 12 KB a connection), so the server-wide default is 5000 phones. With 300 phones in one room, 250 joined and 50 were refused. Checked in the browser: the dialog shows the follow code and QR, the count went to 1 when the follow page joined, and the QR code showed on the preview. Still to do by hand (**owner**): a phone scanning the QR code from the projector and following a song through Clear and Black.

## Release 2f: Services, streaming, and planning

Added 2026-12-02 by the owner. Built before Release 2e, which stays last (`PLAN.md`).

### 2f-01 Announcement and text slides
- [ ] A Text item in the service list: a title and plain text (notices, prayer points, offering details, a welcome, a sermon title and outline), typed in the list. Slides are made from it like lyrics (a blank line starts a new slide; lines per slide apply), with the service's background and fitting. Stored in the list, shared and backed up with it, shown on remote screens, the stage display, and follow-along phones.
- Check: a notice with three paragraphs shows as three slides on the output and a remote screen; editing it changes the slides on screen at once; a shared list carries it.

### 2f-02 Image and poster items
- [ ] An Image item in the service list: one of the church's own images (task 2d-02) shown whole (fitted, not cropped) as its own slide, sent to remote screens the same way.
- Check: a poster shows whole on the output and on a screen joined by code; the next item follows with Next.

### 2f-03 Church logo between items
- [ ] A church name or logo (an own image) shown when no slide is chosen, before the service and between items, set once on the device. Never over a slide.
- Check: with nothing chosen the output shows the logo; choosing a slide replaces it; Black stays black.

### 2f-04 Font and text position per service
- [ ] Display popover: a choice of a few bundled Devanagari fonts (each one only downloaded when chosen, then kept offline) and text in the middle or at the bottom. Applies to the output, remote screens, and the preview.
- Check: the size of the first download is unchanged; a chosen font still works offline after a reload; bottom text stays inside the safe margin.

### 2f-05 Livestream overlay
- [ ] `stream.html`: the words as a lower third on a transparent background, for OBS or similar (as a browser source), joined on this laptop or by the screen code. Its own text size and position, no background.
- Check: in OBS the words sit over the camera picture with no box around the page; Clear and Black clear the words; it keeps up with Next.

### 2f-06 Song history
- [ ] "Last sung" on each song (from the service lists on this device), and a view of the songs sung most and those not sung for a long time. Nothing leaves the device.
- Check: a song in last week's list shows "last sung 1 week ago"; deleting that list updates it.

### 2f-07 Suggestions from a theme
- [ ] When adding songs to a list, suggest songs from the same collection or tag (task 2b-01) that have not been sung recently (2f-06).
- Check: adding a song tagged "Christmas" suggests other Christmas songs, the least recently sung first.

### 2f-08 Whole song on the phone
- [ ] Follow-along page: a choice between the slide on screen and the whole song with the part on screen marked, and a Romanized choice for readers of Roman letters.
- Check: the whole song scrolls to the part on screen as the operator moves; the phones' traffic stays small (the song goes once per item, not with every slide).

### 2f-09 Phone as the operator
- [ ] An operator layout for a phone screen: the service list, the open item's slides, Next/Back, Clear/Black, and the live state always visible (hard rule 7), for a church with only a phone and a TV.
- Check: a whole service can be run from a cheap Android phone joined to a TV by the screen code; Next stays fast.

### 2f-10 Rehearsal run
- [ ] A practice mode that steps through the whole service list on the operator screen only, never touching the screens or phones, clearly marked so it cannot be mistaken for the live state.
- Check: in practice mode Next moves through every item while the output and remote screens do not change; leaving it returns to the live state as it was.

## Release 2e: Church accounts

- [ ] Private church libraries and accounts for non-editors. Not started until a church asks for it (`PLAN.md`). Planned in detail then.

## Backlog

Ideas and feedback go here, with a date and a source. Nothing here is built until it is moved into a release above.

- 2026-12-02, from building 2c-02: the stage message is not put back after the operator window reloads (the screen message is).
- 2026-12-02, from building 2c-01: an intro line of only chords (`[G] [D] [Em]`) is dropped from slides and sheets; show it on the stage display and sheets as a chord line.
- 2026-12-02, from building 2c-01: OpenLyrics 0.9 `<chord>` elements that wrap text (`structure`) are read for the chord only; the words inside are kept.
- 2026-12-02, owner, from 2b-05: a portable app on a USB stick for a device that has never been online: the built app with the Rust server as a local web server and a launcher (Windows first), so the browser can open and cache it with no internet ever.
- 2026-12-01, from building 1d-08: undo a whole bulk details change in one step (for example by marking the versions it made). Today each song's version history can restore it one song at a time.
