# Sewa App: Project Plan

A web-based church presentation app for song lyrics and Bible verses. It is built first for Nepali churches and is free for anyone to use. This file is the source of truth for scope and decisions. Update it whenever a decision changes.

Related files:

- `CLAUDE.md`: standing instructions for coding sessions
- `docs/DATA_SHAPES.md`: JSON shapes, messages, database tables, API
- `docs/DESIGN.md`: visual style, screens, behaviors, shortcuts
- `docs/TASKS.md`: build steps for each release

## 1. Goals

- A volunteer can open the site and present lyrics or a Bible passage within a minute, with no account.
- It works with no internet after the first visit.
- It runs well on an old laptop (1366×768) and a low-spec server.
- Nepali text is first-class: Unicode Devanagari, romanized search, Preeti conversion.
- Churches are never locked in: everything can be imported and exported.

## 2. Principles

1. **Offline first.** Presenting never depends on the network.
2. **The browser does the work.** The server only handles login, song edits, shared lists, reports, and the relay.
3. **No login to present.** Only editors have accounts.
4. **Operator safety.** One click shows a slide. The live state is always visible. Destructive actions can be undone.
5. **Plain text lyrics.** Editors type text. The app makes the slides.
6. **Light and fast.** Small bundles, static files, aggressive caching.

## 3. Users and roles

| Role | Login | Can do |
|---|---|---|
| Anyone | No | Search, build service lists, present, change background, share a list, use the remote and extra displays, import songs into their device-only library, export, report a mistake |
| Editor | Yes, by invitation | Everything above, plus add and edit songs in the public library, bulk import into the public library |
| Admin | Yes | Invite and remove editors, approve a new editor's first changes, handle takedowns and reports |

There is no public sign-up.

## 4. Libraries

- **Public library:** songs that are public domain or published with permission, plus licensed Bible translations. Served as static JSON. Edited only by editors.
- **Device-only library:** songs a church imports or types for itself. Stored in the browser (IndexedDB). Never uploaded. Included in backups. This is where churches keep songs they are licensed to project but that cannot be published.

## 5. Architecture

### Frontend

- Svelte 5 with Vite (plain Vite, not SvelteKit), built to static files, installable as a PWA. One HTML entry per window (operator, output). The service worker is written by hand.
- Service worker caches the app shell, the song library, and the Bible. It stores every file of the build at install (`app/sw/sw.js`, file list written by `app/build/offline.ts`), so after one visit the whole app works offline. The song and Bible manifests are asked of the network first when online. A new version waits until the operator presses Update now, and that prompt is hidden while the output window is open.
- IndexedDB holds service lists, the device-only library, settings, and cached data.
- The operator window and the local output window sync through `BroadcastChannel`. No server is involved.

### Backend (starts in release 1b)

- Rust: Axum, SQLite through rusqlite, tower-http for static files. Configuration from `WEBPRESENT_*` environment variables; listens on `127.0.0.1:8787` behind Caddy.
- Sessions: cookie sessions stored in SQLite, argon2 password hashing.
- One binary, run under systemd, with Caddy in front for HTTPS. Also published as a Docker image (`ghcr.io/nepali-christian-tech/sewa`, built by GitHub Actions on every push to `main`; added 2026-12-02) for hosts that prefer containers.
- Cloudflare free tier in front for caching static files.
- Nightly copy of the SQLite file as backup.

### Data

- JSON for everything the browser downloads, precompressed with Brotli.
- Bible: one file per book per translation.
- Songs: a search index plus the full library, with a manifest for update checks.
- The song model follows OpenLyrics concepts (named verses, verse order, authors, songbook and entry number, copyright, transliteration).

### Shared Rust code

Parsers (plain text, OpenLyrics, FreeShow), the lyrics-to-sections parser, the slide builder, and the Preeti-to-Unicode converter are written in Rust and compiled to WebAssembly for the browser. The same crates are used by the command-line tools.

### Live connections (release 1c)

1. **Local:** `BroadcastChannel` between windows on the operator's laptop.
2. **Relay:** WebSocket rooms on the Rust server, held in memory, nothing stored. Works over any network.
3. **P2P:** WebRTC data channel, signaled through the relay, with automatic fallback to the relay. Keeps working on the same Wi-Fi if the internet drops.
4. **Fully offline remote (later):** QR handshake, or a Tauri desktop build that runs a local server.

All connections carry the same messages (see `docs/DATA_SHAPES.md`). The slide content travels in the message, so displays need no library loaded.

## 6. Releases

### Release 1a: Present (static site, no server)

- Search songs by Devanagari, romanized text, or number. Bible lookup by reference.
- Recent and favorite songs under the search box.
- Quick search dropdown with "Add to list" and "Show now".
- Service list: add, reorder, remove with undo. Saved in the browser. Copy a previous service.
- Operator screen (Control Room v2 design).
- Present button opens the output window. Double-tap or double-click toggles fullscreen.
- One click on a slide tile shows it. Next and Back. Jump keys.
- Clear text and Black, with an unmistakable on-screen status.
- Auto-fit text with balanced line breaks. Lines per slide 2, 4, or 6. Text size nudge.
- Romanized line toggle.
- Backgrounds: built-in colors and images, with a readability overlay.
- Bible: verses per slide, reference on slide.
- Up next strip. Go to next item.
- Message to screen (short notice over the slide).
- Clock. Light theme. Focus mode. Nepali and English interface.
- Settings menu and Display popover.
- Pre-service check.
- Crash recovery: restore the service list and the live slide on reload.
- Offline PWA with install prompt and a quiet update flow that never reloads during a service.
- First-run guidance with a sample service list. Help page for projector setup.
- Problem states: offline, output closed, storage full, unsupported browser, no results, empty list.
- Starter content: the Nepali Christian Bhajan collection (752 bhajans, 329 choruses, 70 children's choruses) and the Biblica Open Nepali Contemporary Version (CC BY-SA 4.0). (Changed 2026-12-02 by the owner's decision: see section 10.)

### Release 1b: Contribute (adds the Rust server)

- Editor login by invitation. Admin screen to invite and remove editors.
- Song editor: plain text with live slide preview, section labels, song order chips, title, romanized title (auto, editable), number, author, copyright, language tag.
- Smart paste: cleanup, Preeti conversion, repeated-block chorus detection.
- Roman typing (type `prabhu`, get `प्रभु`).
- Warnings: line too long for a slide, likely duplicate song.
- Save draft versus Publish, clearly different. Version history with undo.
- Approval for a new editor's first changes.
- Device-only library for everyone.
- Bulk import with preview table: plain text, OpenLyrics, full backup. Runs in the browser.
- Export: one song, a selection, or everything, as plain text, OpenLyrics, or full backup.
- Backup reminder for the device-only library.
- Report a mistake. Missing-song log (searches with no result).
- Song library update check and background download.

### Release 1c: Connect

- Share a service list by link. Share to WhatsApp.
- Phone remote: next, back, clear, black, section jumps, current and next slide. Pair by QR or short code.
- Extra displays: any device opens a view-only display link. Wake lock. Double-tap fullscreen with a fading hint.
- Separate display (view-only) and remote (control) codes.
- Relay first, then WebRTC P2P with fallback.
- Limits: devices per session, sessions per address, list size, list expiry.

### Release 1d: Polish

Added 2026-12-01. Screen work only, from the design mockups; tasks are in `docs/TASKS.md`.

- Operator screen: readable Nepali labels, two-part live status, clear disabled state, numbered slide tiles, shortcut strip.
- Icons, and a grouped Settings menu.
- Small windows: icon-only top bar and a live panel that collapses to a rail.
- Song editor and device song list redesign.
- Bulk actions: on lyric lines, on device songs, and bulk publish.

### Phase 2

Started 2026-12-01 by the owner's decision, before the church field test (see decisions). Built in five releases, in this order; tasks are in `docs/TASKS.md`.

#### Release 2a: Bible and FreeShow

- Nepali and English Bible side by side. Bible keyword search.
- FreeShow import and export.

#### Release 2b: Organise and print

- Collections and tags (Christmas, communion, children). Church favorites.
- Tune reference link per song.
- Printable lyric sheets (PDF, through the browser's print).
- Bikram Sambat dates beside English dates.
- Offline library transfer by USB (uses the full backup). The device opens the app once with internet; after that the file brings the library, the Bible, and the church's data with none (decided 2026-12-02, `docs/TASKS.md` 2b-05).

#### Release 2c: Musicians and stage

- Chords and key with transposition, shown on a stage screen only. ChordPro import and export.
- Stage display. Service timer.

#### Release 2d: Screens and congregation

- Video backgrounds.
- Custom image backgrounds on remote displays.
- QR follow-along for the congregation, with server limits.

#### Release 2f: Services, streaming, and planning (added 2026-12-02; built before 2e)

- Announcement and text slides, image and poster items, a church logo between items.
- Font and text position per service. A livestream overlay (transparent lower third for OBS).
- Song history ("last sung") and suggestions from a theme.
- The whole song on follow-along phones. A phone operator layout. A rehearsal run.

#### Release 2e: Church accounts

- Private church libraries and accounts for non-editors. Built last, and only once a church asks for it; until then it stays planned.

### Later

- Simple custom slides (text or image) and a slide editor. Countdown timers. Announcement loops.
- PowerPoint, Word, PDF, and OpenLP service file import.
- Song usage history and license reporting.
- Livestream lower-thirds.
- Real-time collaboration on a service.
- Tauri desktop build (fully offline remote, NDI).
- Other language packs and libraries.

## 7. Public launch requirements

### Content and copyright

- Public library holds only public-domain songs and songs with permission. Every song has author, copyright, and license fields.
- Each Bible translation needs a license that allows redistribution. Verify before publishing.
- A visible contact and a fast takedown process.
- A terms page saying churches are responsible for licensing what they import and project.
- Have the terms and licensing reviewed by a lawyer before launch.

### Abuse protection

- Shared lists: size limit, rate limit, expiry after a period unused, no public listing.
- Relay: caps on devices per session and sessions per address.
- Reports and missing-song logs: rate-limited, no personal data.
- Editors: invite-only, version history, approval for first changes.

### Privacy

- Most users have no account. Service lists and the device-only library stay in the browser.
- A short privacy page says what is and is not stored.
- Usage counts are anonymous tallies only.

### Reliability

- Static files cached by Cloudflare.
- Monitor relay connections and set a ceiling.
- Nightly database backup. Uptime alert.

## 8. Quality checks before each release

- A real service test in one or two churches for a few weeks.
- Old hardware: a slow laptop at 1366×768 and a cheap Android phone.
- Devanagari line breaking and font rendering on Windows.
- A whole service run with the keyboard only.
- A whole service run with the network disconnected.

## 9. Decisions made

- Plain Svelte + Vite frontend (no SvelteKit) (2026-11-30), Rust (Axum + SQLite) backend, JSON data, Caddy, Cloudflare.
- No login for presenting, service lists, sharing, remote, or displays.
- Chords (2026-12-02, task 2c-01): written inline in the lyrics text in ChordPro style, `[G]Amazing [D/F#]grace`, so lyrics stay plain text (hard rule 3). A bracket is a chord only when it holds a chord name; any other bracket stays text. The parser takes chords out of each line: slides keep the chord-free text, so the projector and remote screens never show a chord, and carry the chords beside it for the stage screen. A line with only chords is left out of the slides. A song has an optional `key`; a service list item has a `transpose` in semitones, applied on the operator screen before chords go to the stage screen or a printed sheet.
- One click on a slide shows it immediately.
- Double-tap or double-click toggles fullscreen on the output.
- Lyrics are stored as plain text. Slides are generated at show time.
- Control Room v2 is the operator design. Dark theme by default, amber accent.
- The song model follows OpenLyrics concepts.
- Remote displays use built-in backgrounds only at first. **Changed (2026-12-02, task 2d-02, owner):** a church's own image can be a background on every screen. It is made smaller in the browser (at most 1920×1080 and 300 KB, JPEG), kept on the operator's laptop, and sent in pieces over the relay (or a direct link) to each screen that asks for it, once per screen load. It is never uploaded, shared with a list, or backed up.
- Video backgrounds (2026-12-02, task 2d-01) are files chosen on the operator's laptop and kept in its IndexedDB. Only the output window on that laptop plays them; screens on other devices show black, and videos are never shared, backed up, or uploaded.
- Sharing a list never uploads device-only song text. The receiver sees "not in your library" for those items.
- The lyrics parser and slide builder exist once, in Rust (`crates/lyrics`), compiled to WASM for the app and used directly by the tools. There is no TypeScript copy. (2026-11-30)
- Slide building merges whole stanzas within a section up to lines per slide, never across sections. A stanza longer than the limit is split evenly. (2026-11-30)
- Editors join by invitation only. The server sends no email: an admin creates an invite and passes on its one-time token (valid 7 days) by WhatsApp or email, and the editor chooses a password when accepting it. The first admin is made on the server with `server create-admin <email>`. Removing an editor disables the account (their past edits keep a name) and ends their sessions. (2026-11-30)
- The song model and its rules live once, in the Rust `songs` crate, used by both the server and `tools/song-import`. Every save is kept as a version; publishing marks one version live and rebuilds the static library files, so presenting keeps reading plain files and never needs the server. (2026-11-30)
- Shared lists (1c-01) need no login. A list nobody opens for 90 days is deleted; the server setting `WEBPRESENT_LIST_EXPIRY_DAYS` changes it, so the open decision can be settled without new code. A shared link makes a copy on the receiving device; there is no live editing of one list from two devices. (2026-12-01)
- The relay (1c-02) holds rooms in memory only. Each room has a secret operator token and two short codes, one for screens (view only) and one for a phone remote (control); the code decides the role. A room waits 10 minutes for an operator who drops out (a reload), and lasts at most 24 hours. (2026-12-01)
- Follow-along (2026-12-02, task 2d-03): each room also has a follow code for the congregation's phones. Phones only receive the words on screen, through the relay (never a direct link), and send nothing; the relay keeps the last words for each phone that joins. They have their own caps (250 per room, 5000 on the server by default), so they never take the screens' places.
- Direct links (1c-05) use no STUN or TURN server, so they form on the same local network only and no device address goes to a third party; elsewhere the relay carries everything. Commands over a direct link are accepted only from a device the relay identified as a remote. (2026-12-01)
- Relay ceiling (1c-06): at most 300 live rooms at once by default (`WEBPRESENT_MAX_ROOMS`), from a load check where 6,300 idle connections used 77 MB and a third of one core. To be checked again on the real server. (2026-12-01)
- Phase 2 starts now, before releases 1a to 1c have been used in a church (2026-12-01, owner). The earlier rule was to wait for that feedback. The field test still happens (`docs/TASKS.md` 1a-14), and its feedback can reorder or change the Phase 2 releases. Bible side by side and FreeShow come first.
- The server uses rusqlite (SQLite compiled into the binary), not sqlx: no compile-time query macros, simpler code while the owner learns Rust. Queries run on Tokio's blocking pool. Migrations are numbered SQL files in `server/migrations/`, built into the binary and tracked with SQLite's `user_version`. (2026-11-30)

## 10. Open decisions

- Domain.
- Which Nepali Bible translation can be distributed.
- Open source or free to use only. If open, which license.
- Server specification and host.
- Whether shared lists should ever require login.
- Expiry period for shared lists (90 days unused for now; see decisions).
- Nepali Bible: decided 2026-12-02, the Biblica® Open Nepali Contemporary Version, CC BY-SA 4.0 (credit and list of changes on the Help page and in `data/bible/npioncb/README.md`; the Bible text keeps CC BY-SA, the app code GPL). The Nepal Bible Society's NNRV is not used without their permission.
- Sources and permissions for the starter songs. Decided 2026-12-02 by the owner: the 1,151 songs of the Nepali Christian Bhajan collection (OpenLyrics files from the owner's VideoPsalm/OpenLP set, `data/songs/nepali-christian-bhajan/`) ship as the default library, marked public domain with the copyright line "Nepali Christian Bhajan". The printed hymnbook (ख्रीष्टीय भजन) is sold by Bardan Publication and Nepal Christian Publication, and a reprint says "All Rights Reserved"; the owner chose to include the songs anyway. If a rights holder asks, the songs are unpublished on the server and removed from this folder (they stay in the git history).
