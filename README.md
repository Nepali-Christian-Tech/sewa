# Sewa App (सेवा एप)

A free, web-based presentation app for churches: song lyrics and Bible verses on the projector, built first for Nepali churches and free for anyone to use.

Open it in a browser, build a service list, and present. No account is needed, and after the first visit it works with no internet at all.

> **Status:** in active development, before the first church field test. Not yet deployed to a public address.

![The operator screen at 1366×768: the service list on the left, the open song's slides in the middle with the live slide marked, and the live preview with Next, Back, Clear text, Black, and backgrounds on the right](docs/screenshots/operator.png)

<table>
  <tr>
    <td width="50%"><img src="docs/screenshots/projector.png" alt="The projector window showing two lines of Devanagari lyrics over a mountain background"></td>
    <td width="50%"><img src="docs/screenshots/operator-ne.png" alt="The same operator screen with the interface in Nepali"></td>
  </tr>
  <tr>
    <td align="center">The projector window</td>
    <td align="center">The interface in Nepali</td>
  </tr>
</table>

<sub>Screenshots use the invented sample songs in this repository.</sub>

## Features

**Presenting**
- One click shows a slide on the projector. Next, Back, Clear text, and Black, all from the keyboard.
- The live state (text showing, cleared, black, or output not open) is always visible to the operator.
- Service lists with drag to reorder, undo, and copies of past services. Saved on the device as you go.
- Backgrounds (colours, images, video), text size, lines per slide, a message to the screen, a stage display, and a service timer.
- Recovers after a reload or a crash, and never updates itself during a service.

**Nepali first**
- Unicode Devanagari throughout. Legacy Preeti text is converted on import.
- Search by Devanagari, by loose romanized spelling (`prabhu` finds प्रभु), or by song number.
- Automatic romanized lines for readers of Roman letters.
- The interface is in Nepali and English.

**Bible**
- Type a reference in Nepali or English (either digit set), or search by words.
- Two translations side by side.

**Other screens and phones**
- Extra screens and TVs join by a short code or QR code, over the internet or peer to peer on the church Wi-Fi.
- A phone remote (Next, Back, Clear, Black).
- Follow-along: the congregation scans a QR code and reads the words on their own phones.

**Songs**
- A shared public library of songs that are public domain or published with permission, edited by invited editors, with approval and version history.
- A device-only library for songs a church is licensed to project but that cannot be published. These songs never leave the device except in a file you export.
- Import from plain text, OpenLyrics, and FreeShow. Export to the same formats, plus a full backup of the device.

## Built for modest hardware

- Runs well on a 1366×768 laptop with an old CPU, and on cheap Android phones.
- Installable as an app (PWA). The whole app, the songs, and the Bible are stored for offline use.
- The server is one small Rust binary with SQLite, fine on a low-spec machine.

## How it is built

| Part | Technology |
|---|---|
| `app/` | Svelte 5, Vite, TypeScript. Static build, PWA, IndexedDB. No UI framework. |
| `crates/` | Rust: lyrics parser and slide builder, song rules, import and export formats, Preeti conversion. Compiled to WebAssembly for the browser. |
| `server/` | Rust: Axum, SQLite, argon2. Editor accounts, the shared library, shared lists, and the live relay. |
| `tools/` | Rust command-line tools: Bible importer, song importer, relay load check. |
| `data/` | Source content (invented samples in this repository). |
| `docs/` | Data shapes, design, and the task list. |

The operator and the projector window talk through `BroadcastChannel`, so presenting on one laptop never needs a network or a server.

## Getting started

You need Node 22, Rust (stable), and [wasm-pack](https://rustwasm.github.io/wasm-pack/).

```sh
# frontend
cd app
npm install
npm run dev        # http://localhost:5173
npm test
npm run build

# Rust
cargo test --workspace
cargo run -p server                       # http://127.0.0.1:8787, serves app/dist (run npm run build first)
cargo run -p server -- create-admin <email>   # first admin; reads the password from stdin
```

The server reads its settings from `WEBPRESENT_*` environment variables; see `server/src/config.rs`. Deployment files (systemd and Caddy) are in `server/deploy/`.

### Docker

Every push to `main` builds an image with the server and the web app:

```sh
docker run -d --name sewa -p 8787:8787 \
  -v sewa-data:/data -v sewa-songs:/srv/webpresent/songs \
  ghcr.io/nepali-christian-tech/sewa:latest

docker exec -it sewa webpresent create-admin <email>
docker exec sewa webpresent import-library /srv/webpresent/songs/all.json
```

`/data` holds the database and its daily backups; `/srv/webpresent/songs` holds the published song library. Put HTTPS in front of it (session cookies are secure-only); for a plain-http test, add `-e WEBPRESENT_SECURE_COOKIES=false`. Behind a reverse proxy on the same Docker network (Traefik, Caddy), set `WEBPRESENT_TRUST_PRIVATE_PROXY=true` and do not publish the port, so rate limits see each visitor's own address.

## Documentation

- [`PLAN.md`](PLAN.md): goals, scope, architecture, and releases
- [`docs/TASKS.md`](docs/TASKS.md): build steps and their state
- [`docs/DATA_SHAPES.md`](docs/DATA_SHAPES.md): data formats, messages, and the API
- [`docs/DESIGN.md`](docs/DESIGN.md): interface, behaviour, and shortcuts

## Songs and copyright

The default library is the Nepali Christian Bhajan collection: 752 bhajans, 329 choruses, and 70 children's choruses (`data/songs/nepali-christian-bhajan/`), published as public domain. If you hold the rights to any of these songs and want one removed or credited differently, please open an issue and it will be handled promptly.

## Bible

The Nepali Bible is the Biblica® Open Nepali Contemporary Version™, copyright © 1998, 2006, 2021, 2024 by Biblica, Inc., licensed under [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0). The original Work by its copyright holders is available for free at [www.biblica.com](https://www.biblica.com) and [open.bible](https://open.bible). The app shows the verse text only (footnotes and headings are left out); see [`data/bible/npioncb/README.md`](data/bible/npioncb/README.md). Tests use invented lines only.

## License

[GNU General Public License v3.0](LICENSE). The Bible text in `data/bible/npioncb/` and `app/public/bible/npioncb/` is under CC BY-SA 4.0 (see above).
