# Data shapes

These are starting shapes. Change them when the code shows a better form, and update this file in the same change. All sample lyrics here are invented placeholders.

## 1. Song

The lyrics text is the source of truth. Sections and slides are derived from it.

```json
{
  "id": "s_tapaiko-prem-mahan-chha",
  "title": "तपाईंको प्रेम महान छ",
  "titleRoman": "Tapaiko prem mahan chha",
  "lang": "ne",
  "songbooks": [{ "name": "[SONGBOOK]", "entry": "[NO.]" }],
  "authors": ["[AUTHOR]"],
  "copyright": "[COPYRIGHT]",
  "license": "permission",
  "tags": [],
  "tuneUrl": null,
  "key": null,
  "lyrics": "Verse 1\nतपाईंको प्रेम महान छ\nतपाईंको अनुग्रह अपार छ\n\nहरेक बिहान नयाँ छ\nतपाईंको करुणा मेरो साथ छ\n\nChorus\nम गाउनेछु, म गाउनेछु\nसधैं तपाईंको महिमा",
  "lyricsRoman": null,
  "order": ["v1", "c1", "v1", "c1"],
  "version": 3,
  "updatedAt": "2026-11-30T10:00:00Z"
}
```

Notes:

- `license`: `public-domain`, `permission`, or `unknown`. Only the first two may be in the public library.
- `key`: optional key of the song as written (task 2c-01): a root `A` to `G`, an optional `#` or `b`, and `m` for minor (`G`, `Bb`, `F#m`). Chords in the lyrics are in this key; a service can transpose them.
- `tuneUrl`: optional web address where the tune can be heard (task 2b-02); must start with `http://` or `https://` (the same rule on the server and for device songs). Shown to the editor and as "Tune ↗" beside the title for the operator; only ever opened by a click, in a new tab, never on the projector or other screens.
- `lyricsRoman`: optional text with the same line structure as `lyrics`. Generated automatically, editable. With "Romanized lines" on, it is built into slides the same way as `lyrics`; if its slides or lines do not match one for one, or it is `null`, each line is romanized automatically instead.
- Automatic romanization (`lyrics::romanize`, Rust, also in WASM) writes Nepali the way people usually type it, without accents: long and short vowels the same (आ, अ → `a`), the inherent `a` dropped at the end of a word except in one-letter words and after a joined consonant (प्रेम → `prem`, छ → `chha`, सत्य → `satya`), anusvara → `m` before p, ph, b, bh, m and `n` elsewhere, chandrabindu → `n` inside a word and dropped at the end, ज्ञ → `gy`, Devanagari digits → Latin, । → `.`. Each line starts with a capital.
- `order`: section names in performance order. If empty, sections play as written.
- Device-only songs use the same shape, with ids `d_<slug of the romanized title>-<6 random letters or digits>`, so two devices never make the same id. They are stored in IndexedDB (`deviceSongs` store, key `id`, since database version 4) and never sent to the server. `version` counts saves on this device. The same rules as the server apply when saving (title and lyrics required, 200 and 20,000 letter limits, Unicode Nepali only, NFC). Search rows made from them carry `"device": true`, shown as a "This device" marker. The last backup time is in `meta` under `deviceSongs.lastBackupAt`; the reminder shows while any device song is newer than it.

### Lyrics text rules

- A line that is only a section label starts a section: `Verse 1`, `V1`, `Chorus`, `C`, `Bridge`, `B`, `Pre-chorus`, `Ending`, `Intro`, and the Nepali forms `पद १`, `कोरस`. Matching ignores case and trailing colons. The full word list is in `crates/lyrics/src/label.rs`.
- A label may end in a number in Latin or Devanagari digits, with or without a space: `Verse 2`, `V2`, `पद २`.
- Because `C` and `B` are labels, a lyric line that is exactly `C` or `B` starts a section. Real lyrics almost never have such a line.
- A blank line ends a stanza. A stanza is a preferred slide break. Several blank lines count as one. Spaces at the start and end of a line are removed.
- Text before any label belongs to an implied `v1` whose `label` is `null`. The app shows a translated label for it.
- Section names are normalized to `v1`, `v2`, `c1`, `p1`, `b1`, `e1`, `i1`, matching OpenLyrics.
- Names are unique within a song. An unnumbered label takes the lowest free number, so `Chorus` written twice gives `c1` and `c2`. A numbered label whose name is taken also takes the lowest free number, with a warning.
- Parsing never fails. Anything surprising is returned as a warning: a renumbered duplicate, a label with no lines after it (the empty section is kept), or an `order` entry the song does not have (skipped when building slides).
- Chords (task 2c-01) are written inline in ChordPro style, right before the syllable they fall on: `[G]तपाईंको [D]प्रेम महान [Em]छ`. A bracket counts as a chord only when it holds a chord name: a root `A` to `G`, an optional `#` or `b`, then only chord letters and digits (`m`, `maj`, `min`, `dim`, `aug`, `sus`, `add`, `M`, `+`, `-`, digits, parentheses), then an optional `/bass` (`[Bbmaj7]`, `[F#m7b5]`, `[C/E]`). Any other bracket (`[Chorus]`, `[x2]`) is text. The rule is `is_chord` in `crates/lyrics/src/chords.rs`.
- The parser takes the chords out of each line: a line's text is chord-free (what the projector, remote screens, search, and romanization see), and its chords are kept beside it as `{ "at": <letter position in the chord-free text>, "chord": "G" }`. A line with only chords (an instrumental intro) is left out of the slides. A stanza and a slide have `chords`: one list per line, or `null` when the song has no chords.
- The parser expects NFC text. The app's TypeScript wrapper normalizes before calling the WASM, which keeps Unicode tables out of the WASM file. The Rust tools normalize on import.

### Parsed form (derived, not stored)

```json
{
  "sections": [
    {
      "name": "v1",
      "label": "Verse 1",
      "stanzas": [
        { "lines": ["तपाईंको प्रेम महान छ", "तपाईंको अनुग्रह अपार छ"], "roman": null },
        { "lines": ["हरेक बिहान नयाँ छ", "तपाईंको करुणा मेरो साथ छ"], "roman": null }
      ]
    }
  ]
}
```

### Slide building

Input: parsed song, `order`, `linesPerSlide` (2, 4, or 6). Within each section, whole stanzas are packed into a slide while the total stays at or under `linesPerSlide`. Slides never cross a section boundary. A stanza longer than `linesPerSlide` gets its own slides, split as evenly as possible (5 lines at 4 per slide gives 3 + 2). An empty `order` plays the sections as written. Each slide carries `sectionName`, `sectionLabel` (`null` for the implied verse), `indexInSection` (restarts on each pass through a section), `orderIndex` (position in `order`, so two passes through the same chorus can be told apart), `lines`, and `roman`.

Warnings, from parsing or slide building:

```json
{ "kind": "duplicateSection", "label": "Verse 1", "renamedTo": "v2" }
{ "kind": "emptySection", "name": "c1" }
{ "kind": "unknownSectionInOrder", "name": "x9" }
```

### Song source files (`tools/song-import`)

`cargo run -p song-import -- data/songs/<folder> app/public/songs` reads every `.txt` file in the folder and writes the library files below. One song per file: a header, a line with `---`, then the lyrics exactly as stored.

```text
title: तपाईंको प्रेम महान छ
title-roman: Tapaiko prem mahan chha
songbook: [SONGBOOK]
number: 12
author: [AUTHOR]
copyright: [COPYRIGHT]
license: permission
order: v1 c1 v1 c1
---
Verse 1
तपाईंको प्रेम महान छ
...
```

- Required: `title`, `copyright`, `license` (`permission` or `public-domain`; the public library takes nothing else).
- Optional: `title-roman` (made with the romanizer when missing), `lang` (default `ne`), `songbook` and `number`, `author` (may repeat), `order`, `tags` (comma-separated), `tune` (URL), `id` (default `s_` + the romanized title as a slug).
- Text is NFC. A song marked `ne` with no Devanagari is refused: it is probably in a legacy font (Preeti) and must be converted first (hard rule 2). An `order` name that is not a section of the song is refused.
- Songs are sorted by number, then title. A song keeps its `version` and `updatedAt` while its content is unchanged; a changed one gets version + 1. The library `version` goes up only when something changed, so running the tool twice changes nothing and clients download nothing.
- In the search row, `fr` is the romanizer's output for the first line. It keeps a medial `a` that speakers often drop (दिनको → `dinako`), so a hand-written `title-roman` is preferred for titles.

The default library is built from `data/songs/nepali-christian-bhajan/` (`bhajan-NNN.txt`, `chorus-NNN.txt`, `bal-chorus-NNN.txt`; ids `s_bhajan-N` and so on). The invented development songs are in `data/songs/sample/`; they are no longer in the shipped library.

## 2. Song library files

```
songs/manifest.json   { "version": 42, "count": 1234, "updatedAt": "...", "files": ["index.json", "all.json"] }
songs/index.json      compact search rows
songs/all.json        { "songs": [ Song, ... ] }
```

Search row:

```json
{
  "id": "s_tapaiko-prem-mahan-chha",
  "t": "तपाईंको प्रेम महान छ",
  "tr": "tapaiko prem mahan chha",
  "f": "तपाईंको प्रेम महान छ",
  "fr": "tapaiko prem mahan chha",
  "n": ["[NO.]"],
  "l": "ne",
  "g": ["Christmas"]
}
```

`g` is the song's tags (task 2b-01), for collections; it is left out when the song has none, and older files without it still read.

The client checks `manifest.json` when online and downloads new files in the background. Split `all.json` into chunks if it grows past a few megabytes.

Search matches title, first line, and number (`app/src/lib/songs/search.ts`).

Collections (task 2b-01): every tag in use is a collection. A song's tags are its own (`Song.tags`, set by editors and published with it; `g` in the search row) plus the church's own, kept on this device in IndexedDB `meta` under `songs.churchTags` as `{ "<song id>": ["Youth"] }` and never sent to the server (hard rule 4). Tags compare loosely: case and extra spaces do not matter, and Devanagari folds as in search (`tagKey` in `app/src/lib/songs/tags.ts`). Up to 20 tags per song, 60 letters each. A church tag that the song later gets of its own is not shown twice. Choosing a collection in the search box lists its songs; typing then searches within it.

- A query of only digits (Latin or Devanagari) matches song numbers: exact matches first, then numbers that start with the digits typed.
- A query containing Devanagari matches the title and first line loosely: NFC; `ी`/`ि`, `ू`/`ु`, `ई`/`इ`, `ऊ`/`उ`, and `ँ`/`ं` count as equal; zero-width joiners and punctuation are ignored.
- Any other query matches the romanized title and first line loosely: lower case, accents and punctuation removed, `chh` = `ch`, `sh` = `s`, `w` = `v`, any doubled letter or `?h` pair counts once (`aa` = `a`, `ll` = `l`, `chch` = `ch`), and a final `h` after a vowel is dropped (`yah` = `ya`). English songs are also matched by their own title.
- Every word of the query must match. Title matches rank above first-line matches, and matches at the start of a word above matches inside one. At most 20 results.

The client keeps the library in IndexedDB (`meta`: `songs.version`, `songs.index`; `songs`: one Song per id). On start it uses the local copy at once, then fetches `manifest.json`; if the version differs it downloads `index.json` and `all.json` and replaces the local library in one transaction. Searching and showing a song never use the network.

## 3. Bible

```
bible/index.json
bible/<translation>/manifest.json
bible/<translation>/<BOOK>.json
bible/<translation>/words.json
```

Word index (`words.json`, task 2a-02), for finding verses by their words. A verse is a number counted through the translation from 0: book by book in manifest order, chapter by chapter, every verse slot counted (empty ones too). `verses` gives each chapter's verse count, so a number turns back into a reference. `words` maps each word, as written (NFC, lower case; one-letter words left out), to its verses: sorted, each verse once, delta-encoded (the first number, then the gaps) and written as one text, because a browser reads short texts much faster than a long run of numbers:

```json
{ "books": ["GEN", "JHN"], "verses": [[3], [1, 1]], "words": { "day": "0,2", "light": "0,4", "word": "3,1" } }
```

A word is a run of letters and digits in any script, Devanagari signs (not the dandas), and zero-width joiners (`is_word_char` in `tools/bible-import/src/words.rs`, the same rule in `app/src/lib/bible/words.ts`). The app folds the words when it loads the index (Devanagari as in song search, `looseDevanagari`; other scripts lower case), merging spellings that fold alike, and decodes a word's verses only when a search needs it. A search finds verses that have every word of the query (two letters or more), each matching words that start with it (`प्रेम` finds `प्रेमको`), in Bible order, at most 20 shown.

Index (task 2a-01), the translations there are, sorted by id. `tools/bible-import` rewrites it on every run from the `manifest.json` of each folder next to the one it writes:

```json
[{ "id": "sample", "name": "नमूना (बाइबल होइन)", "lang": "ne" }, { "id": "sample-en", "name": "Sample (not the Bible)", "lang": "en" }]
```

Manifest:

```json
{
  "id": "[TRANSLATION_ID]",
  "name": "[NEPALI TRANSLATION]",
  "lang": "ne",
  "license": "[LICENSE]",
  "books": [
    { "id": "PSA", "name": "भजनसंग्रह", "nameEn": "Psalms", "aliases": ["भजन", "psalm", "ps"], "chapters": 150 }
  ]
}
```

Book file (a chapter is an array of verse strings, index 0 is verse 1):

```json
{ "book": "PSA", "chapters": [["[verse 1 text]", "[verse 2 text]"], ["..."]] }
```

Book ids are the standard three-letter USFM codes.

### Importer input (`tools/bible-import`)

`cargo run -p bible-import -- <input folder> <output folder>` reads every `.usfm` or `.sfm` file in the input folder (UTF-8, one book per file) and a hand-written `translation.json`:

```json
{
  "id": "[TRANSLATION_ID]",
  "name": "[NEPALI TRANSLATION]",
  "lang": "ne",
  "license": "[LICENSE]",
  "books": {
    "JHN": { "name": "यूहन्ना", "aliases": ["yuhanna"] }
  }
}
```

`books` is optional. The book name comes from `\toc2`, then `\h`, then `\toc1`, unless `books` gives one. Aliases are `\toc3` plus the listed aliases, lowercased. `nameEn` comes from the importer's own book table.

Kept: verse text, with paragraphs and poetry lines joined by a space, NFC. Dropped: introductions, headings, Psalm titles (`\d`), footnotes, cross references, figures, and word attributes. Files that are not one of the 66 books (front matter, glossary, deuterocanon) are skipped with a warning.

Joined verses (`\v 5-6`) keep the text on the first verse and leave the others as empty strings, so the verse index still matches the verse number. Missing verse numbers are also left empty. Both print a warning.

### Reference

```json
{ "translation": "[TRANSLATION_ID]", "book": "PSA", "chapter": 23, "verseStart": 1, "verseEnd": 6 }
```

The reference parser accepts Nepali and English book names and aliases, and Devanagari or Latin digits: `यूहन्ना ३:१६`, `yuhanna 3:16`, `John 3:16-18`, `भजन 23`.

- Book names match loosely, like song search (long and short vowel signs, doubled letters, spaces): `युहन्ना`, `yuhana`, and `1john` all work. A start of a name is enough when it fits only one book (`gen`, but not `jo`).
- A chapter alone (`भजन 23`) is stored as the whole chapter: `verseStart` 1, `verseEnd` the last verse. An end past the last verse is cut to the last verse. A start past it is refused with a notice.
- Romanized Nepali names (`yuhanna`) come from the aliases in the translation's `translation.json`; the USFM files do not have them.

Bible slides are built at show time from the list's `versesPerSlide` and `showReference`. Each verse is one line. With more than one verse on a slide, each line starts with its verse number. The reference on the slide and the digits follow the translation's language (Devanagari digits for `ne`). Empty verses (joined in the source) are skipped.

Second translation (task 2a-01): the operator may choose one more translation in the Bible panel; the choice is a device setting (`secondTranslation` in the interface settings, `localStorage`, and in the full backup). Each verse's text in it goes in the slide's `roman` array, the smaller line under the verse, so screens running an older copy of the app show it too. Verse numbers are assumed to match between the two translations. `versesPerSlide` counts verse pairs. A verse missing in one translation shows the other alone: if the first has no such verse, the second takes the main line and its `roman` entry is empty. With the reference on, both are shown, joined by ` · ` (`यूहन्ना ३:१६ · John 3:16`). If the second translation lacks the book or chapter, or its book is not loaded yet, the passage shows alone (showing never waits for it).

Book files are fetched the first time they are needed and kept in IndexedDB (`bible` store, key `<translation>/<BOOK>`); `bible/index.json` is kept in `meta` under `bible.index`. The shipped translation is `app/public/bible/npioncb/` (Biblica Open Nepali Contemporary Version, CC BY-SA 4.0), built from `data/bible/npioncb/`. The development samples `data/bible/sample/` (Nepali) and `data/bible/sample-en/` (English) are invented placeholder text with the same books and verse numbers; build them into `app/public/bible/` with `tools/bible-import` to try two translations side by side, but do not commit them there.

Lyric sheets (task 2b-03): the page that prints stores `{ id, job: { title, sheets } }` in IndexedDB `meta` under `print.job` and opens `print.html#job=<id>`, which waits up to five seconds for that id (`#job=last` takes whatever is there). A sheet is `{ kind: "song", title, number, authors, copyright, blocks: [{ label, stanzas: [[line]], again }] }`, built from the parsed lyrics in the song order (or the service's order), or `{ kind: "passage", title, verses: [{ number, text }] }`. Only the last job is kept.

## 4. Service list

```json
{
  "id": "l_01J...",
  "title": "शनिबारको सेवा",
  "date": "2026-12-05",
  "items": [
    { "id": "i1", "type": "song", "songId": "s_tapaiko-prem-mahan-chha", "library": "public", "order": null },
    { "id": "i2", "type": "bible", "ref": { "translation": "[TRANSLATION_ID]", "book": "PSA", "chapter": 23, "verseStart": 1, "verseEnd": 6 } },
    { "id": "i3", "type": "song", "songId": "d_local-song", "library": "device", "order": ["v1", "c1"] }
  ],
  "settings": {
    "background": { "type": "color", "value": "#16233f" },
    "linesPerSlide": 2,
    "versesPerSlide": 1,
    "showRoman": false,
    "showReference": true,
    "textScale": 1
  },
  "updatedAt": "2026-11-30T10:00:00Z"
}
```

When a list is shared, items with `"library": "device"` are sent with the song title only, never the lyrics.

`background.type` is `color`, `image` (a built-in image), or `video` (task 2d-01): `value` is then a video id (`v_` and 16 hex digits) in this laptop's IndexedDB `media` store (`{ id, name, type, size, addedAt, blob }`, since database version 5). Videos stay on the laptop: states to other devices carry black instead, a shared list carries the default background, and backups leave videos out. `custom` (task 2d-02): `value` is an own image's id (`i_` and 16 hex digits), a JPEG of at most 1920×1080 and 300 KB in the same `media` store. Screens elsewhere get it in pieces (section 6); it is not shared with a list or backed up either.

A song item may have `"transpose": 2` (task 2c-01): semitones, -11 to 11, that this service moves the song's chords for the stage display and printed sheets. Missing means 0. The written lyrics are never changed.

Shared form (task 1c-01, `POST /api/lists`): `{ title, date, items, settings }`, where a song item is `{ type: "song", songId, library, title, order }` and a Bible item `{ type: "bible", ref }`. Item ids and the list id are not sent; the receiver gets new ones. Every song item carries its title, so a song the receiver does not have shows as "<title> (not in your library)"; such items keep the title in the list (`SongItem.title`, optional). The server stores only these fields (anything else, such as lyrics, is dropped), checks limits (title up to 200 letters, up to 200 items, a YYYY-MM-DD date, known settings ranges), and puts text in NFC.

The link is the operator page with `#list=<id>` (10 letters and digits). Opening it shows what the list holds and adds a copy only after "Add to my lists".

## 5. Operator state (saved locally for crash recovery)

```json
{
  "listId": "l_01J...",
  "itemId": "i1",
  "slideIndex": 0,
  "hide": "none",
  "doneItemIds": [],
  "outputOpen": true
}
```

`hide` is `none`, `clear`, or `black`.

### Operator state (crash recovery)

Saved in IndexedDB (`meta` store, key `operator.state`) on every change, and restored when the operator page loads:

```json
{
  "listId": "l_01J...",
  "open": { "kind": "item", "itemId": "i2" },
  "live": { "source": { "kind": "item", "itemId": "i2" }, "index": 3, "hide": "clear" },
  "message": null,
  "doneItemIds": ["i1"],
  "savedAt": "2026-12-05T10:00:00Z"
}
```

A source is `{ "kind": "item", "itemId" }`, `{ "kind": "song", "songId" }` (shown from search), or `{ "kind": "passage", "ref" }`. A state older than 12 hours, or for a different list than the current one, is not restored. Clear and Black are restored as they were, so a restore never reveals text the operator had hidden.

## 6. Live messages

The same messages go over `BroadcastChannel`, the WebSocket relay, and the WebRTC data channel. Slide content is included, so a display needs no library.

State, sent by the operator on every change and on request:

```json
{
  "type": "state",
  "session": "k3f9x2m7q1",
  "seq": 128,
  "hide": "none",
  "slide": {
    "kind": "song",
    "lines": ["तपाईंको प्रेम महान छ", "तपाईंको अनुग्रह अपार छ"],
    "roman": null,
    "reference": null
  },
  "next": { "lines": ["हरेक बिहान नयाँ छ", "तपाईंको करुणा मेरो साथ छ"] },
  "background": { "type": "color", "value": "#16233f" },
  "textScale": 1,
  "message": null
}
```

- `kind`: `song`, `bible`, or `empty`.
- `roman`: `null`, or an array with one smaller line per entry in `lines`, drawn under it: the romanized lyrics of a song, or the second translation of a Bible verse (task 2a-01). An empty string draws nothing under that line.
- `session`: a random id the operator window picks each time it loads. `seq` counts up from 1 within a session.
- The operator sends a state as soon as it loads (an empty slide if nothing is chosen), so an output window left open from before a reload drops its old slide.
- A display applies a state when it has none yet, when the `session` differs from the last one applied (the operator reloaded), or when `seq` is higher than the last one applied. Otherwise it ignores the state.
- `next` is used by the remote and the stage screen, not by the congregation display.
- For phone remotes (task 1c-04) a state also carries `title` (what is on screen), `position` (`{ index, count }`, or null with no slide), and `sections` (`[{ name, label, start }]`, one per section of a song, with the index of its first slide; empty for a Bible passage). Displays ignore them.
- For stage screens (task 2c-02): `slide.chords` and `next.chords` (only when the slide has chords: one list of `{ at, chord }` per line, already moved by the item's `transpose`), and `stageMessage` (a message to the stage only, or null). The congregation display and remotes ignore them; chords are never drawn there.
- `followQr` (task 2d-03): `{ link, code }` while the operator shows the follow-along QR code on the screens, or null. Displays draw it over the slide (not on Black).
- `timer` (task 2c-03): the service timer, or null: `{ mode: "down" | "up", running, ms, onScreen }`, where `ms` is the time left (`down`, negative once over) or passed (`up`) at the moment of sending. A screen counts on from when the state arrived, never from its own clock against the operator's. Stage screens always show it; displays only when `onScreen`.

Other messages:

```json
{ "type": "hello", "role": "display", "id": "p8w2c5n0d4" }
{ "type": "heartbeat", "role": "display", "id": "p8w2c5n0d4" }
{ "type": "bye", "id": "p8w2c5n0d4" }
{ "type": "request-state" }
{ "type": "ping" }
{ "type": "cmd", "action": "next" }
{ "type": "cmd", "action": "goto", "slideIndex": 4 }
{ "type": "cmd", "action": "jump", "section": "c1" }
{ "type": "cmd", "action": "hide", "value": "black" }
```

Own background images (task 2d-02): a display on another device that shows a `custom` background it does not have sends `{ "type": "request-image", "id": "i_..." }` (at most every 6 seconds). The operator answers with `{ "type": "image-part", "id", "index", "count", "data" }`, the JPEG as base64 in pieces of at most 40,000 characters (at most 12 pieces, so each message stays under the relay's 64 KB), over the relay and direct links; it also sends them when the image is chosen, and at most once per 5 seconds per image. The relay routes them like any device or operator message.

`role` is `display` (view-only), `remote` (may send `cmd`), or `stage` (a stage screen, task 2c-02: view-only like a display). A stage screen joins with the display code, so the relay treats it as a display; it says `stage` in its own `hello` and `heartbeat` so the operator counts it apart and never takes it for the projector being open (hard rule 7). The relay drops `cmd` messages from display connections.

### Relay (task 1c-02)

A room lives in the server's memory only; nothing is stored. `POST /api/rooms` gives the operator three keys: a secret `operatorToken`, a `displayCode` (view only), and a `remoteCode` (may send `cmd`). Codes are 6 characters from `ABCDEFGHJKMNPQRSTUVWXYZ23456789`; case, spaces, and dashes are ignored when typed. Every connection is `GET /ws/session/{key}`, and the key decides its role.

Since task 2d-03 there is a fourth key, `followCode`, for the congregation's phones (role `follow`). A `follow` message from the operator goes to followers only, and the room keeps the last one for each phone that joins; every other operator message goes to the screens and remotes, never to followers. Followers send nothing (the relay drops whatever they send). The relay sends the operator `{ "type": "followers", "count": n }` when the number changes (and when it reconnects). At most 250 followers per room, apart from the 20 devices, and `WEBPRESENT_MAX_FOLLOWERS` (5000) on the server. `follow`: `{ "type": "follow", "hide", "title", "slide": { "kind", "lines", "roman", "reference" } }`, sent only when it changed. A `restore` without `followCode` (keys saved by an older app) gets a new one.

The relay reads only a message's `type`. From the operator it goes to every device in the room; from a display or remote, to the operator only; `cmd` from a display is dropped. Devices never hear each other. Text frames only, at most 64 KB each; a display or remote may send 20 messages a second and the operator 60 (more are dropped); a connection too slow to keep up loses messages rather than holding up the room.

The operator keeps the keys in `localStorage` (`webpresent.room`), so a reload reconnects to the same room and joined devices stay joined. If its connection drops, the room waits 10 minutes for it. After that, or when the operator presses Stop (`POST /api/rooms/end`), or 24 hours after the room was made, devices are closed with code 4000 ("session ended"). A newer operator connection with the same token replaces the older one, which is closed with code 4001. Limits: 20 devices per room, 5 open rooms per address, `WEBPRESENT_MAX_ROOMS` (default 300, from the 1c-06 load check) on the whole server (503 `busy` beyond it). Unknown keys are 404 and count against the address (20 an hour), so codes cannot be found by trying.

Rooms live in memory, so a server restart loses them. The operator page then sees its key is unknown (`GET /api/rooms/exists/:key` → 404) and asks for the same room back with `POST /api/rooms { restore: { operatorToken, displayCode, remoteCode } }` (well-formed keys only; 409 `conflict` if any is in use). Screens and phones keep retrying their code (pauses of 1, 2, 3, then every 5 seconds) and get back in by themselves, keeping their last slide meanwhile.

### Direct links (task 1c-05)

A screen or phone also offers a WebRTC data channel (label `live`, ordered) to the operator through the relay:

```json
{ "type": "rtc-offer", "from": "p8w2c5n0d4", "role": "display", "sdp": "v=0..." }
{ "type": "rtc-answer", "to": "p8w2c5n0d4", "sdp": "v=0..." }
{ "type": "rtc-ice", "from": "p8w2c5n0d4", "candidate": { "candidate": "...", "sdpMid": "0" } }
{ "type": "rtc-ice", "to": "p8w2c5n0d4", "candidate": null }
```

The relay writes the connection's true `role` into every `rtc-offer` (whatever the device sent), and the operator takes `cmd` over a direct link only from a peer the relay called `remote`. No STUN or TURN server is used (`iceServers: []`): only local-network addresses are offered, so nothing about the devices goes to a third party; devices on other networks stay on the relay. Once open, the same live messages travel both ways: the operator sends states and pings over the relay and every direct link (devices drop repeats by `seq`); devices send `hello`, `heartbeat`, and `request-state` over both; a remote sends each `cmd` over exactly one path, direct if open, else the relay, so a tap is never applied twice. A link not open 15 seconds after offering, or one that fails or closes, is offered again 20 seconds later while the relay is up. While a direct link is open, a screen shows no "Reconnecting" note and a phone says it is connected on the local network.

### Phone remote (task 1c-04)

A phone opens `remote.html#code=<remote code>` (from the link or its QR code), or `remote.html#join` to type it, and joins as a remote (`hello`, `heartbeat`, `bye` with `role: "remote"`). It shows what is on screen (title, position, Clear or Black, lines), the next slide, section chips, Clear and Black toggles, and big Back and Next buttons. Its commands do on the operator's page what the same keys do there: `next` (which also starts the open item when nothing is on screen, and moves to the next item at the end), `back`, `goto`, `jump` (the chip rule in `app/src/operator/jump.ts`, which also lifts Clear and Black, like a chip), and `hide` (sets exactly `none`, `clear`, or `black`). Lock, kept on the phone only, makes taps do nothing until Unlock.

### Extra displays (task 1c-03)

A screen opens `output.html#code=<display code>` (from the link or its QR code), or `output.html#join` to type the code. It joins as a display: `hello` and `request-state` on every (re)connection, `heartbeat` every 2 seconds and in answer to `ping`, `bye` when closing. While the connection is down the last slide stays up, with a small "Reconnecting…" in the corner. When the room ends (close code 4000) the screen says the presentation has ended. A code that opens nothing sends the screen back to the code form with a message. The output window opened on the operator's own laptop (no hash) still uses only `BroadcastChannel`. A stage screen (task 2c-02) works the same way at `stage.html`, `stage.html#code=<display code>`, or `stage.html#join`; the code is in `lib/live/screen.svelte.ts`, shared with the output window. Every output window asks the browser to keep the screen on (Screen Wake Lock), asking again whenever it becomes visible.

`id` is a random id each display or remote picks when it loads. A display sends `hello` and `request-state` on load, `heartbeat` every 2 seconds, when it becomes visible, and at once in answer to the operator's `ping` (sent every 2 seconds), and `bye` when it closes. The ping matters because browsers slow the timers of hidden or covered windows to about once a minute, while message events still arrive promptly. The operator counts a display as connected while its last `hello` or `heartbeat` is under 5 seconds old. This lets the operator know the output is open even after the operator window reloads and loses its window handle.

## 7. Database tables (release 1b onward)

```
editors          id, email (unique, any case), password_hash (Argon2id), role (editor|admin), trusted (bool), created_at, disabled_at
sessions         token_hash (SHA-256 of the cookie token), editor_id, created_at, expires_at (30 days)
invites          token_hash, email, role, created_by, created_at, expires_at (7 days), used_at
songs            id, data (JSON Song, newest saved copy), version, published_version (NULL: never), updated_by, updated_at, published_at
song_versions    song_id, version, data, edited_by (NULL: imported), edited_at          (every save; never rewritten)
pending_changes  id, song_id, version, submitted_by, submitted_at, decision (NULL open | approved | rejected | replaced), decided_by, decided_at, note
                 (approval requests; they point at a saved version in song_versions; one open request per song)
shared_lists     id (random, 10 characters), data (JSON shared form, section 4), created_at, last_opened_at; deleted when not opened for WEBPRESENT_LIST_EXPIRY_DAYS (default 90)
reports          id, song_id, song_version, note, created_at, resolved_at, resolved_by   (no personal data)
missing_searches query (trimmed, NFC, lower case), count, first_seen_at, last_seen_at, dismissed_at
```

A song's status is derived: `draft` (never published), `published` (the newest version is live), or `changed` (published, with newer saved edits). `server_info.library_version` is the version of the library files.

Publishing a song rebuilds `songs/index.json`, `songs/all.json`, and `songs/manifest.json` from the live version of every published song, raising the library version by one. Each file is written to a temporary name and renamed into place, manifest last; the build's `.br` copies of these files are removed. The server also rebuilds them when it starts if any song is published, so the files never lag behind the database. Before the first publish, `server import-library <songs/all.json>` copies an existing library (from `tools/song-import`) into the database as published songs, continuing its version number.

Songs are checked by the shared `songs` crate (also used by `tools/song-import`): NFC, tidy lyrics, an id of `s_` plus lower-case letters, digits, and dashes, no legacy-font Nepali, section names that exist, length limits. A draft may lack lyrics, copyright, and a real license (`unknown`); publishing needs them.

## 8. API sketch

```
GET    /api/health                   { status, version, database, schemaVersion }; 503 if the database fails
POST   /api/login                    { email, password } → Editor + session cookie; 401 wrong_login; 429 after 5 failures per email (20 per address) in 15 min
POST   /api/logout                   ends the session, clears the cookie
GET    /api/me                       → Editor, or 401 not_logged_in
POST   /api/invites/accept           { token, password } → Editor + session cookie (201); 400 invite_invalid; 409 email_taken

GET    /api/songs                    → [{ id, title, titleRoman, number, status, version, updatedBy, updatedAt, pending, license, hasCopyright }], drafts included, newest change first; updatedBy is the editor's email (null for imported songs)
GET    /api/songs/:id                → { song, version, publishedVersion, status, updatedBy, updatedAt }
POST   /api/songs                    { song } → new draft (201); id made from the romanized title if missing; 409 song_exists
PUT    /api/songs/:id                { song, baseVersion } → next version; 409 version_conflict with `current` if someone saved meanwhile
POST   /api/songs/:id/publish        { version } → must be the newest version; checked with the publish rules; 403 needs_approval for untrusted editors; closes an open approval request as replaced
POST   /api/songs/:id/submit         { version } → the song with its `review`; newest version only, checked with the publish rules; replaces an older open request
                                     Song records carry `review`: the latest request { id, version, state (pending | approved | rejected | replaced), submittedBy, submittedAt, decidedAt, note } or null; the song list carries `pending`
GET    /api/admin/pending            → [{ id, songId, title, version, publishedVersion, submittedBy, submittedAt }], oldest first (admins)
POST   /api/admin/pending/:id/approve → 204; publishes that version (even if newer edits were saved since) and rebuilds the library
POST   /api/admin/pending/:id/reject { note } → 204; the editor sees the note on the song
PUT    /api/admin/editors/:id/trust  { trusted } → 204; editors only (admins are always trusted)
GET    /api/songs/:id/versions       → [{ version, editedBy, editedAt, published }], newest first
GET    /api/songs/:id/versions/:v    → that version's Song
POST   /api/songs/:id/restore/:v     → that version saved again as the newest (unpublished) version
POST   /api/songs/import             { songs: [song, ...] } (1 to 100) → { created: [{ index, id, title }], failed: [{ index, error, field }] }; every song a new draft; ids always made by the server, with -2, -3, ... added when taken, so an import never changes an existing song
POST   /api/songs/details            { ids (1 to 2000), change: { copyright?, license?, authors?, songbook? }, onlyMissing, dryRun } → { changed: [{ id, title, version }], kept: [id], same: [id], notFound: [id] }; any editor; empty fields change nothing; onlyMissing leaves songs that have a copyright line alone (kept); each changed song saved as a new version, all in one transaction; dryRun saves nothing; 400 for an unknown license or a change that sets nothing (task 1d-08)

POST   /api/lists                    { list } → { id } (201); no login; 20 per hour per address; body at most 64 KB
GET    /api/lists/:id                → { list, createdAt }; opening it keeps it from expiring; 404 when unknown or expired

POST   /api/reports                  { songId, songVersion?, note } → 204; no login; public (published) songs only, else 404; note 1 to 1000 letters
POST   /api/missing                  { query } → 204; no login; 1 to 100 letters; counted per text (at most 5000 texts kept)
                                     Both: 20 per hour per address, then 429 too_many_attempts. The address is never stored.
GET    /api/admin/reports            → [{ id, songId, songTitle, songVersion, note, createdAt, resolvedAt }], open first (admins)
POST   /api/admin/reports/:id/resolve → 204
GET    /api/admin/missing            → [{ query, count, lastSeenAt }], not dismissed, most asked first (admins)
POST   /api/admin/missing/dismiss    { query } → 204; hidden until someone asks for it again (the count is kept)

GET    /api/admin/editors            → Editor[] (admin only; 403 for editors)
POST   /api/admin/editors/invite     { email, role } → { token, email, role, expiresAt } (201); the token is shown once
DELETE /api/admin/editors/:id        disables the editor and ends their sessions (204); not yourself
GET    /api/admin/pending
POST   /api/admin/pending/:id/approve

POST   /api/rooms                    → { operatorToken, displayCode, remoteCode } (201); no login
POST   /api/rooms/end                { operatorToken } → 204; ends the room for every device
GET    /api/rooms/exists/:key        → 204 or 404 (a browser cannot tell why a WebSocket failed)
GET    /ws/session/:key              relay connection; the key decides the role (section 6, "Relay")
```

Errors are `{ "error": "<code>", "message": "<English text>" }`; the app shows a translated message for the code. `invalid` adds `field` (the song field at fault); `version_conflict` adds `current` (the record as it is now). An Editor is `{ id, email, role, trusted, createdAt, disabledAt }`; the password hash is never sent.

Limits to enforce: request body size, shared list size and expiry, rate limits on `lists`, `reports`, `missing`, and login, devices per relay room, rooms per address.

In place (1b-11): request bodies at most 16 KB, except `POST/PUT /api/songs...` and `POST /api/songs/import` (1 MB); login 5 failures per email and 20 per address per 15 minutes; reports and missing songs 20 per address per hour.

`GET /api/health` → `{ status, version, database, schemaVersion, backup (ok | stale | off), lastBackupHoursAgo }`; 503 when the database does not answer.

## 9. Import and export formats

| Format | Import | Export | Release |
|---|---|---|---|
| Plain text (lyrics rules above, songs separated by a line of `===`) | Yes | Yes | 1b |
| OpenLyrics XML (single files or a zip) | Yes | Yes | 1b |
| Full backup JSON (songs, device library, service lists, settings) | Yes | Yes | 1b |
| FreeShow show and project files | Yes | Yes (show) | 2a |
| ChordPro | Yes | Yes | 2c |
| OpenLP service files, PowerPoint, Word | Yes | No | Later |

Check each format's current documentation before writing its converter. Every importer outputs the Song shape in section 1 and runs Preeti detection and NFC normalization.

The readers are in `crates/formats` (Rust, built to `formats-wasm`, which only the editor's import screen loads; it is not stored for offline use). After reading, every song is checked with the draft rules; a song that breaks one is shown with the reason and cannot be selected. Songs that probably exist already where they are going (same title or first line) are shown but not selected.

Plain text (`.txt`, UTF-8 or UTF-16 with a byte order mark): songs separated by a line of `===`. Each song is either the `tools/song-import` header (`title:`, `title-roman:`, `lang:`, `songbook:`, `number:`, `author:` (repeatable), `copyright:`, `license:`, `order:`, `tags:` (comma-separated), `tune:` (a link)), a line `---`, and the lyrics; or just text, where the first line is the title and the rest the lyrics. If the first line is a section label there is no title line, and the first lyric line is used as the title. Unknown header fields are ignored with a warning. The language is guessed when not given (Devanagari: `ne`, else `en`).

OpenLyrics (`.xml`, versions 0.7 to 0.9): one song per file. Titles (one with `translit` is the romanized title), authors, copyright, songbooks, themes (as tags), and the verse order are read. Each `verse` becomes a section with a label line: `v` → Verse / पद, `c` → Chorus / कोरस (Nepali words when the song is Nepali), `p` → Pre-chorus, `b` → Bridge, `e` → Ending, `i` → Intro; other types become verses, with a warning. Several `lines` in a verse become stanzas; `<br/>` (and 0.7's `<line>`) end a line; chords (`<chord name="G"/>`, or `root` and `bass` in 0.9) are kept inline as `[G]`, comments are dropped, text inside chords and formatting tags is kept. `<key>` is read as the key, and written back with the chords. Verses with `translit` become the romanized lyrics; verses in another language are a translation and are left out, with a warning. The verse order is mapped to the app's section names by position.

FreeShow (`.show`, JSON `[id, show]`; or `.project`, JSON `{ project, shows }`, task 2a-03): the browser parses the JSON and the reader (`crates/formats/src/freeshow_read.rs`) checks its shape; unknown fields are ignored. A project's songs come in its service order (`project.shows`, items of type `show` or no type); other items are skipped, and shows the order does not name come after. For each show the active layout (or the first) is read in order: a slide with text starts a section, with its `children` as further stanzas of that section (each slide is one stanza); a slide listed again is that section sung again, which becomes the song order. Slides are never joined by group name, since most songs name every slide "Verse". The section kind comes from `globalGroup` or the group name (`verse`, `chorus`, `pre_chorus`, `bridge`, `tag` as an ending, `intro`); verses are numbered, other kinds only when there are several; Nepali songs get पद and कोरस labels. A line's text runs are joined, `<br>` ends a line and other HTML tags are removed; media items, chords, and notes are dropped. Details: title from `meta.title` or the show name; authors from `author` and `composer` (`artist` only when neither is given); `copyright`, with `CCLI` added as "(CCLI n)"; `number` under a songbook named "FreeShow". Preeti is converted before the labels are written. Warnings: `freeShowDropped` (always: text styles; and media, chords, notes when present) and `looksLikeScripture` (the show has FreeShow's `reference`, made from a Bible passage; the preview leaves it unticked).

ChordPro (`.cho`, `.chordpro`, `.chopro`, `.crd`, `.pro`, task 2c-01): one song per file. `{title}` (`{t}`), `{artist}`, `{composer}` and `{lyricist}` as authors, `{copyright}`, `{key}`; `{start_of_verse}` / `{sov}`, `{start_of_chorus}` / `{soc}`, `{start_of_bridge}` / `{sob}` (with an optional label) and a `{comment}` (`{c}`, `{ci}`, `{cb}`) that names a section start sections with a label line; `{chorus}` sings the last chorus again (the song order); inline `[chords]` are kept; `#` lines are skipped and other directives are skipped with a warning. Export writes the same directives, one file per song.

Zip (`.zip`): every `.txt`, `.xml` and ChordPro file inside is read; folders and macOS `__MACOSX` files are skipped. Stored and deflated entries only (no encryption, no Zip64), at most 2000 files and 64 MB unpacked.

Full backup:

```json
{
  "format": "webpresent-backup",
  "formatVersion": 1,
  "exportedAt": "2026-11-30T10:00:00Z",
  "deviceSongs": [],
  "serviceLists": [],
  "favorites": [],
  "churchTags": {},
  "settings": {}
}
```

`format` is a fixed identifier, not the app's display name, so renaming the app does not break old backups. `deviceSongs` are Song objects (ids `d_...`), `serviceLists` are section 4 lists, `favorites` are song ids, `churchTags` are the church's own tags by song id (task 2b-01; older backups have none), and `settings` are the interface settings (`theme`, `focus`, `liveCollapsed`, `locale`, `tipsDismissed`, `secondTranslation`). The backup is made and read in the browser only; it never goes to the server.

Restoring shows a summary first and asks to confirm. It merges: a song or list that is in both places keeps the copy with the newer `updatedAt` (so an old backup never undoes newer work), favourites are combined, the church's tags are combined song by song, and settings are taken from the backup. Entries of the wrong shape are left out and counted. A backup with a higher `formatVersion` than the app knows is refused.

Transfer file (task 2b-05, `transfer-YYYY-MM-DD.json.gz`): gzip-compressed JSON `{ "format": "webpresent-transfer", "formatVersion": 1, "exportedAt", "backup": <the full backup above>, "library": { "version", "rows": [search rows], "songs": [Song] } or null, "bible": { "index": [bible/index.json rows], "translations": [{ "manifest", "books": [book files], "words": <words.json> or null }] } }`. Restore reads it (gzip is recognised by its first two bytes) and shows the backup's summary plus the library and translations. Loading merges the backup as a restore does, replaces the library only when the file's version is higher than the one here, and stores the translations: manifests and `bible.index` in `meta`, books and word indexes (`<translation>/words`) in the `bible` store.

Export (`editor.html#export`): plain text writes every chosen song into one file with the header above (only the first songbook; no romanized lyrics). OpenLyrics writes one 0.9 file per song (labels become verse names, stanzas become `lines`, romanized lyrics become verses with `translit="en"`), in a zip (stored, not compressed) when there are several. Both read back into the same song with this app's importer.

FreeShow (`.show`, task 2a-04): one file per song, in a zip when there are several. The file is JSON `[showId, show]`, the form FreeShow's reader takes (`showId` is `webpresent-<song id>`, so exporting a song again replaces it in FreeShow). The show has `name` (the title), `category: null`, `settings: { activeLayout, template: null }`, `timestamps: { created (milliseconds), modified: null, used: null }`, `meta` (`title`, and `author`, `copyright`, `number` when the song has them), `slides`, one layout named "Default", and empty `quickAccess` and `media`. Slides are built with the slide builder and the operator's lines per slide. Each section's first pass is one parent slide (`group`: its label, or "पद १" / "Verse 1" for an unlabelled first verse; `globalGroup`: `verse`, `chorus`, `pre_chorus`, or `bridge`, none for an ending or intro; `color: null`) whose further slides are its `children` (slides with `group: null`). A slide's text is one text item (FreeShow's default box, `font-size: 100px;`) with one entry in `lines` per lyric line. The layout lists parent slides in the song order, so a repeated section is the same slide id again. Romanized lyrics are not written.
