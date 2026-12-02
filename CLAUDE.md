# Project instructions

This repository is a web-based church presentation app (song lyrics and Bible), built first for Nepali churches and free for anyone. Read `PLAN.md` for scope, `docs/TASKS.md` for the build order, `docs/DATA_SHAPES.md` for data formats, and `docs/DESIGN.md` for the interface.

## How to work in this repo

- Build one task from `docs/TASKS.md` at a time. Do not start the next task unasked.
- Before coding, say which task you are doing and list the files you expect to touch.
- When a task is done, list how to run it and how to check each acceptance point.
- If a task conflicts with `PLAN.md`, stop and ask. If a decision changes, update `PLAN.md` in the same change.
- Do not add features that are not in the current release. Put ideas in a "Backlog" note at the end of `docs/TASKS.md`.
- Do not add a dependency without saying why and how much it adds to the bundle.

## The owner is learning Rust

- Explain non-obvious Rust (ownership, lifetimes, traits, async, error handling) in short comments or in your summary.
- Prefer clear code over clever code. Avoid macros and advanced generics unless they remove real repetition.
- When asked to review the owner's Rust, point out problems and explain them. Do not silently rewrite it.

## Repository layout

```
app/        Svelte + Vite frontend (static build, PWA)
server/     Rust Axum server (starts in release 1b)
crates/     Shared Rust crates: lyrics parser, songs (model and rules), formats, preeti (also built to WASM)
tools/      Rust command-line tools (Bible importer, song importer, relay load check)
data/       Source content: songs and Bible JSON, built into app/static
docs/       DATA_SHAPES.md, DESIGN.md, TASKS.md
design/     Exported design images
```

## Stack

- Frontend: Svelte, Vite, TypeScript. No UI framework. Plain CSS with custom properties from `docs/DESIGN.md`.
- Storage in the browser: IndexedDB through one small wrapper module. `localStorage` only for tiny settings.
- Backend: Rust, Axum, SQLite, tower-http, argon2. One binary.
- Data: JSON. Brotli precompression at build time.

## Hard rules

1. **Presenting never needs the network.** No fetch or server call may sit on the path between a click and a slide appearing. The operator and local output windows talk through `BroadcastChannel` only.
2. **Unicode Devanagari only.** Never store legacy font text (Preeti and similar). Convert on import. Normalize text to NFC.
3. **Lyrics are plain text.** The stored song holds the lyrics text and the section order. Slides are derived at show time from lines-per-slide. Do not store per-slide formatting.
4. **Device-only songs never leave the device** except in a file the user exports.
5. **Never reload or update the app during a service.** The service worker update waits for the user.
6. **Every destructive action has an undo** or a confirmation.
7. **The live state is always visible** on the operator screen: text showing, text cleared, black, or output not open.
8. **Target hardware:** 1366×768 laptops, old CPUs, cheap Android phones. Keep the initial JavaScript small and avoid heavy libraries.
9. **Interface text is translatable.** No hard-coded English or Nepali strings in components. Use the translation files.
10. **No real copyrighted lyrics or Bible text in tests or fixtures.** Use invented sample lines.
11. **No secrets in the repository.** Configuration comes from environment variables.

## Conventions

- TypeScript: strict mode. Small pure functions for search and reference parsing, with unit tests. Lyrics parsing and slide building live in the Rust `lyrics` crate (WASM).
- Rust: `cargo fmt` and `cargo clippy` clean. Errors with `thiserror` in libraries and `anyhow` in binaries.
- Tests: unit tests for the lyrics parser, slide builder, search, reference parser, format converters, and Preeti conversion. These are the parts that must not regress.
- Commits: one task or one fix per commit, with a plain description.
- Accessibility: real `button`, `a`, `input`, and `label` elements. Visible focus. Text contrast at least 4.5:1. Every action reachable by keyboard.

## Commands

Fill these in as the project is set up.

```
# frontend (Node 22; TypeScript stays on 6.x until svelte-check supports 7)
cd app && npm install
npm run dev        # http://localhost:5173 (editor.html needs the Rust server: /api is proxied to 127.0.0.1:8787)
npm run build
npm run check      # svelte-check, type errors in .svelte and .ts
npm test           # vitest (builds the WASM first)
npm run wasm       # rebuild the lyrics and import WASM into app/src/lib/{lyrics,formats}/pkg (dev, build, and test run it first)

# rust (MSVC toolchain; VS C++ Build Tools are installed in F:\softInstall\BuildTools)
cargo test --workspace
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo run -p bible-import -- <input> <output>      # e.g. data/bible/npioncb app/public/bible/npioncb (the shipped Nepali Bible; data/bible/sample* are dev only)
cargo run -p song-import -- <input> <output>       # e.g. data/songs/nepali-christian-bhajan app/public/songs (the default library)
cargo run -p server                                # http://127.0.0.1:8787, serves app/dist (npm run build first)
cargo run -p server -- create-admin <email>        # first admin; reads the password from stdin
cargo run -p server -- import-library app/dist/songs/all.json   # once, before the first publish
cargo run -p server -- backup                       # one database backup now (daily ones run inside the server)
cargo run --release -p relay-load -- --rooms 300 --devices 20 --seconds 40   # relay load check; server started with WEBPRESENT_ROOMS_PER_ADDRESS=100000
cargo run --release -p relay-load -- --rooms 20 --devices 5 --followers 200 --seconds 30   # with follow-along phones (2d-03)
# docker: .github/workflows/docker.yml builds the Dockerfile on every push to main -> ghcr.io/nepali-christian-tech/sewa:latest (volumes /data and /srv/webpresent/songs)
# server settings: WEBPRESENT_ADDR, WEBPRESENT_DB, WEBPRESENT_STATIC, WEBPRESENT_LIBRARY, WEBPRESENT_SECURE_COOKIES, WEBPRESENT_BACKUP_DIR, WEBPRESENT_BACKUP_KEEP, WEBPRESENT_LIST_EXPIRY_DAYS, WEBPRESENT_MAX_ROOMS, WEBPRESENT_ROOMS_PER_ADDRESS, WEBPRESENT_MAX_FOLLOWERS, WEBPRESENT_TRUST_PRIVATE_PROXY, RUST_LOG (see server/src/config.rs)
```
