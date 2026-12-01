# Design

The chosen direction is **Control Room v2**: a dark, three-panel operator screen sized for 1366×768 laptops.

Design canvas (private to the owner until shared): https://claude.ai/artifact/AuUpWnJPdn1ZqqWj3mDQX1

Export these artboards into `design/` as images for reference: Control Room v2, Live panel states, Song Editor, Quick search results, Bible passage panel. The Song Editor, Quick search, and Bible panel artboards use the earlier v1 styling. Build them with the v2 tokens below.

## 1. Tokens

### Color (dark theme, default)

| Token | Value | Use |
|---|---|---|
| `--bg` | `#0f1114` | App background, inputs |
| `--panel` | `#171a1f` | Top bar, footer, tiles, strips |
| `--side` | `#13161a` | Left and right panels |
| `--raised` | `#1f242b` | Selected item, live tile, secondary buttons |
| `--line` | `#262b33` | Borders |
| `--line-strong` | `#3a414c` | Dashed borders, key hints |
| `--line-next` | `#5b6675` | "Next" tile border |
| `--text` | `#e8eaed` | Primary text |
| `--text-muted` | `#9aa3ae` | Labels, hints |
| `--text-dim` | `#7d8794` | Finished items |
| `--accent` | `#f5a524` | Live state, primary button, links |
| `--info` | `#8ab4f8` | Waiting states (a song waiting for approval). Light theme `#1a5fb4` |
| `--on-accent` | `#1a1203` | Text on accent |
| `--slide` | `#16233f` | Default slide background |

Built-in slide backgrounds: navy `#16233f`, black `#000000`, forest `#12382e`, maroon `#4a1626`, plus a small set of bundled images (`app/public/backgrounds/`: dawn, mountains, light, waves; simple SVG placeholders until real photos with a license are chosen). Slide text is white with a soft shadow. Images get a dark overlay so text stays readable.

A light theme is required. It is a second set of the same tokens (`:root[data-theme='light']` in `app/src/styles/tokens.css`): background `#f6f7f9`, panels white and `#eef0f3`, text `#15181d` and `#4c5562`, and a darker accent `#965300` with white text on it, because the dark theme's amber is too faint on white. Every text colour keeps at least 4.5:1 contrast. Slides look the same in both themes.

Theme, Focus mode, the collapsed live panel, and the interface language are remembered on the device (`localStorage`). While the live panel is collapsed, the live rail shows the live status, so the live state is always visible. If the output window closes mid-service, the live panel opens again by itself and shows a warning with Reopen output.

### Type

- Interface: Inter, with Noto Sans Devanagari for Devanagari. Fallback `system-ui, sans-serif`. Bundle both fonts for offline use.
- Sizes: 11px uppercase labels (letter-spacing 0.08em), 12 to 13px secondary, 14px body, 17px slide-tile lyrics, 20px item title. In the Nepali interface labels are 13px with no letter spacing (Devanagari has no capitals and reads badly small and spaced).
- Devanagari needs line-height 1.6 for single lines and 1.8 for lyric blocks, and weight 500, so matras are not clipped.
- Projector slide: weight 600, line-height about 1.5, `text-wrap: balance`, auto-fit to the screen.

### Icons

- One small set in `app/src/lib/icons/icons.ts`, drawn by `Icon.svelte`: stroke icons on a 24×24 grid, stroke 1.8, round ends, `currentColor`. No icon font, no library, no emoji.
- 16px in the top bar, 18px in menus and panels.
- An icon is never the only name of a control: the control also shows text, or has an `aria-label` and a `title` (the hover tip).

### Shape and spacing

- Radius: 6px small controls, 8px buttons and inputs, 10px tiles and main buttons.
- Spacing steps: 4, 6, 8, 12, 14, 16, 20, 24.
- Control heights: 30 to 36px secondary, 44px hide buttons, 56px Next and Back.

## 2. Operator screen layout

```
+--------------------------------------------------------------+
| Sewa App  [ search ............ / ]      10:42 Share Settings |  48px
+-----------+--------------------------------+-----------------+
| Service   | Title  Edit            Display | ON SCREEN label |
| list      | Jump to: V1 C V2 Bridge        | live preview    |
| 256px     | slide tiles (text-first grid)  | Back   | Next   |
|           |                                | Hide: Clear/Black|
|           |                                | Background      |
|           | Up next ......... Go to next   | Output / Remote |
+-----------+--------------------------------+-----------------+
| status                                         undo toast    |
+--------------------------------------------------------------+
```

- Left panel 256px, right panel 304px, middle takes the rest.
- The right panel collapses to a 92px **live rail**: the live status, a small sketch of the screen, Present (while not presenting), Next, Back, Clear (T), Black (B), and Background and Message buttons that open the full panel. The choice is remembered.
- Focus mode hides the left panel.
- From 701 to 1100px wide: the left panel is 220px, the live panel starts as the rail (opening it lasts for the visit), and the Settings button shows only its icon.
- At 700px wide and under (phones), the panels stack.
- Footer: status on the left and the undo toast on the right. While it has nothing to show, it holds a strip of the main keys (Space and → Next, ← Back, T, B, /) and an "All shortcuts" button for `?`. Not in focus mode or below 900px.

### Top bar

Search (focus with `/`), then the right-hand group: first the language and theme controls, a thin divider, then the devices chip, clock, and Settings. The language and theme controls are a joined En | ने switch (the language in use filled amber, each written in its own script; the full name, English or नेपाली, is its accessible name and hover tip) and a sun/moon icon button for light or dark. The same two controls open the right-hand group of every page: the editor pages (before the account and Log out; in the song editor before Publish and Save, so Save keeps the corner), Help, and the phone remote (smaller, before Lock). Settings shows only its icon at 1100px and under, so they fit.

Settings is a menu in four groups, each item with an icon:

- Appearance: Focus mode (drawn as a switch).
- This service: other screens and phones, pre-service check.
- Songs: my songs on this device, export and backup, editor login.
- Help: help, keyboard shortcuts (`?`), install app (only when the browser offers it).

### Service list

- Each item has an icon for its type (song or Bible).
- The current item has a raised background and an accent border.
- Finished items are dimmed with a check mark.
- Move and remove are in a menu on each item, shown on hover or focus. Items can also be dragged.
- Removing shows an Undo in the footer for six seconds. Ctrl+Z (Cmd+Z) undoes add, remove, move, and rename, newest first.
- "+ Add song or verse" focuses the search.
- An item counts as finished once the screen moves on to a different item.
- The list picker at the top shows title and date, newest service first. Its menu has New list, Rename, Copy as a new service (dated today; titled "… (copy)" when the original is also dated today), and Delete list (with a confirmation whose Cancel button has focus).
- Lines per slide is saved with the list, so it applies to the whole service.

### Middle panel

- Title, with an Edit link when the user is an editor or the song is device-only.
- Display button opens a popover: lines per slide (2, 4, 6), text size nudge, Romanized on or off. For a Bible item: verses per slide (1, 2, 3), reference on slide, and text size. Text size runs from 60% to 160%. Larger raises the size limit but never past what fits, so text is never pushed off the screen; a full slide is already as large as it can be.
- Jump chips for the song's sections, each showing its key.
- Slide tiles: text-first, left-aligned, section label on top. The live tile has an accent border and a LIVE tag. The next tile has a lighter border and a NEXT tag.
- **One click on a tile shows it immediately.**
- Up next strip with "Go to next item". After the last slide, Next moves to the first slide of the next item.

### Right panel

- A solid status label: `ON SCREEN · TEXT SHOWING`, `TEXT CLEARED · BACKGROUND ONLY`, `BLACK SCREEN`, `BACKGROUND ONLY · NO SLIDE CHOSEN` (output open, nothing shown yet), or `NOT PRESENTING`.
- The middle panel shows the item that is open, which need not be the one on screen. Opening an item never changes the screen; clicking one of its tiles does. The service list marks the item on screen with a dot.
- Live preview at 16:9.
- Back (small) and Next (large, accent).
- Hide group, visually separated from Next: Clear text and Black, spaced apart. Each is a toggle. When active it becomes "Show text again" or "Back to slide". Turning one on turns the other off.
- Clicking a slide tile or a jump chip means "show this": it also lifts Clear and Black. Next and Back (buttons or keys) keep the current Clear or Black, so a stray key press during a black screen moves the preview but never reveals text.
- Background swatches and an Image button. Under them the church's own backgrounds stored on this laptop: images (task 2d-02) as thumbnails, shown on every screen, and videos (task 2d-01) as dark swatches with a play icon, each with a small remove button; then "Add image…" and "Add video…" side by side. A video plays only in the output window on this laptop; the preview shows a still frame.
- Output row: status, Reopen, Close.
- Remote row: status, Show QR. Display row (release 1c): Add a display.
- **Follow along** (task 2d-03): in the Devices dialog, under the screen and remote codes, the follow code with its QR code, a short note, "Phones following: n", and "Show the QR code on the screens". On the screens the QR code sits on the right over the slide in a dark box, with "Scan to follow the words on your phone" and the code under it. The phone page (`follow.html`) is dark: the item's title and A−/A+ at the top (44 px wide buttons), the words large and centred, the romanized line smaller under each line, the reference under the verse.
- Message: opens a small input and shows a notice over the slide until dismissed. The notice sits along the bottom of the slide and the text refits above it. It stays up through Clear text and is hidden by Black.

### Not presenting yet

Before the output window is open, the live preview area shows a large **Present** button and the status label reads `NOT PRESENTING`. Everything else works, so a service can be prepared first. If the output window is closed mid-service, this state returns as a warning.

## 3. Output (projector) screen

- Fullscreen slide only. No interface.
- **Double-tap or double-click toggles fullscreen.** The `F` key does the same. On a TV remote, OK does the same.
- On opening, a hint "Double-tap for fullscreen" shows for a few seconds and fades.
- Double-tap zoom and text selection are disabled. The cursor hides after two seconds without movement.
- Text is centered, auto-fitted, balanced, with safe margins of about 6% on each side.
- Each written line stays on one row. A line wraps (balanced) only when wrapping makes the text at least 1.5 times larger, so ordinary lyric slides keep their lines and only overlong lines wrap. Lines also wrap when even the smallest size would not fit them on one row (long verses in the small live preview), so text never runs off the screen.
- Romanized lines, when on, sit under each Devanagari line at about 60% size. A second Bible translation sits the same way under each verse.
- Bible reference, when on, sits below the verse at about 45% size.
- A short crossfade between slides.
- In Chrome and Edge, with permission, Present opens the window fullscreen on the second display. Elsewhere, the operator drags the window across and double-clicks.
- Remote displays request a screen wake lock and show a small "reconnecting" mark if the connection drops, keeping the last slide.

## 4. Other screens

- **Quick search dropdown:** results under the search box. Each row has the title, a romanized line, and Add to list and Show now. Enter adds, Shift+Enter shows now. With an empty query it lists recent and favorite songs.
  - **Collections** (task 2b-01): with an empty query, a "Collections" row of chips (each tag in use, with its song count) sits above favourites and recent. Choosing one shows "Searching in [tag] ×" and lists its songs; typing searches within it; × or Backspace in an empty box leaves it.
  - **Verses by their words** (task 2a-02): when the text is not a reference and has three letters or more, a "Verses" group follows the songs (searched a moment after typing stops): the reference, then up to three lines of the verse with the matched words in bold amber. Arrow keys reach them after the songs; Enter adds the verse to the list, Shift+Enter shows it now. At most 20 are shown, with a note to add words when there are more. "Report missing song" is not offered when verses were found. The word index starts loading in the background when typing starts, so the first search does not wait for it.
- **Tune link** (task 2b-02): "Tune ↗" first among the tools beside an open song's title, only when the song has a tune link. A click opens it in a new tab; it is never opened by itself, and never shown on the projector or other screens. The hover tip names the site.
- **Tags button** (task 2b-01): beside an open song's title, before Display, with the number of tags. A popover lists the song's own tags (from the library, read only) and the church's own tags (this device only) with × to remove (Undo appears after a removal, hard rule 6), and a box to add more (comma-separated, with suggestions from tags in use).
- **Bible panel:** the middle panel for a passage. Reference title, translation chip, verses per slide, reference on slide, previous and next chapter.
  - **Second translation** (task 2a-01): a "Second translation" picker beside the translation chip, None or any other translation the app has (from `bible/index.json`; hidden when there is no other). The choice is remembered on this device. On screen each verse shows in the first translation with the second smaller under it, then both references (`यूहन्ना ३:१६ · John 3:16`). The slide tiles show the first translation only.
- **Song editor:** fields (title, romanized title, number, author, copyright, language), a lyrics text area with highlighted section labels, tools (Paste and clean up, Convert Preeti, Roman typing), live slide preview, song order chips, Version history, Save draft, Publish. Warn on long lines and likely duplicates.
  - In `editor.html#song/<id>` (`#song/new` for a new one); the editor's home is the song list.
  - Editor top bar (every editor page except the song editor): Back to presenting, then the pages Songs, This device, Import, Export, Admin (Songs only with an account, Admin only for admins; the open page underlined in amber), then the language and theme controls, the account, and Log out.
  - **Shared song list** (task 1d-07): title "Shared library" with the song count, Import and New song. Status tabs with counts: All, Drafts, Changes not published, Waiting for approval, Published (a waiting song also counts under its own status). Search (title in Devanagari or roman, romanized title, or number; `/` focuses it) and Sort (last changed, number, title). A table: checkbox, number, title with the romanized title under it, status (an icon and words, not colour alone: tick Published, dashed circle Draft, amber dot Changes not published, and a blue clock line for Waiting for approval), version, last changed with who (You, the name before the @, or Imported). The whole row opens the song. 200 rows are drawn at a time, with Show more. Choosing songs swaps the column names for a bar: count, Publish… (or Send for approval…), Export (text or OpenLyrics), Clear selection. Below 900px Version is hidden; at 700px and under each song is a two-line row (title, then status) and checkboxes appear after Select.
  - **Set copyright** (task 1d-08): a Missing copyright tab (no copyright line, or a license other than permission or public domain) and "Set copyright…" on the selection bar. The dialog has Copyright, License (keep, permission, public domain, not known), Authors, Songbook, and Which songs: "Only songs with no copyright yet" (the default, so details entered by hand are never overwritten) or "All chosen songs". Check asks the server what would happen without saving ("38 songs will change · 4 already have a copyright and are kept"); Save then saves all of them in one go (all or none). Afterwards, Publish… (or Send for approval…) opens the publish dialog for the changed songs.
  - Order on screen: a sticky bar with the title, status, unsaved state, and Save; then title, romanized title, and language in one row; then the lyrics (the main work), filling the window height, with line numbers and long lines marked on their row; then Details (songbook, number, license, authors, copyright, tune link with Open ↗ once valid, tags), folded to one summary line. A side panel on the right holds the slide previews (16:9, numbered, lines per slide 2, 4, 6), the order chips, and history.
  - A new song shows "Paste the lyrics to begin" over the empty lyrics box, with Paste and clean up.
  - Songs on this device: a full-width table (number, title, last changed) with a search box and New song. Checkboxes choose songs for Export, Add to service list, Set details, and Delete (asks first, then Undo).
  - Selecting lines in the lyrics box shows a bar: Make a section, Split long lines, Join lines, Convert Preeti, Duplicate, Move up, Move down, Delete lines. Find and replace sits with the tools. Each can be undone.
  - The shared song list has checkboxes and Publish (or Send for approval). A dialog lists what will be published and what stays as it is, with the reason, before anything is sent.
  - Label lines are highlighted using the parser's own rule (`labelLines` in the lyrics WASM), so a highlighted line is exactly a section start. The preview uses the same slide builder as the operator screen, with its own lines-per-slide choice.
  - Save draft is enabled only with unsaved changes; Publish only when everything is saved. If someone saved meanwhile, a banner names them and offers "Show their version" or "Save mine on top". A refused save or publish marks and focuses the field at fault. Leaving with unsaved changes asks first.
  - History lists every version (live and newest marked); View shows its text; Restore asks first (Cancel focused) and saves it again as a new draft version.
  - Tools above the lyrics (task 1b-05), each undoable with one Undo button:
    - **Paste and clean up** opens a box: paste from anywhere; spaces, tabs, invisible characters, and extra blank lines are tidied; Preeti is detected and converted (a ticked box the user can untick); when a block repeats and the text has no labels, it becomes labelled stanzas (पद १, कोरस…) with the repeats as the song order. A preview shows the result before it replaces the lyrics.
    - **Convert Preeti** converts the selected text, or all of it.
    - **Roman typing** (toggle): the word before the caret becomes Devanagari at Space or Enter. Scheme: `a aa i ii u uu e ai o au`, `R` for ृ, capitals `T Th D Dh N Sh` for ट ठ ड ढ ण ष, `M ~ H` for ं ँ ः, `NG NY` for ङ ञ, `ksh`/`x` क्ष, `gy` ज्ञ, `|` for ।. Two consonants together join (`pr` → प्र); a final consonant stays plain (`raam` → राम).
    - Pasting Preeti straight into the lyrics box offers "Convert it" for exactly the pasted part.
  - Warnings under the lyrics (advice, never blocking): lines over 40 visible letters ("will be small or wrap", with the line number), and likely duplicates (same title as any song on the server, drafts included, or same first line as a published song, compared loosely like search), linking to that song.
- **Import preview:** a table of detected songs with title, sections, language, a Preeti-converted flag, a duplicate flag, and include or skip. Destination: device-only library, or public library for editors.
- **Phone remote:** large Next, Back, Clear, Black, section jump buttons, current and next slide text. A lock toggle to prevent accidental touches.
- **Login:** email and password only. Lives in `editor.html`, a separate page opened from Settings → Editor login, so the operator screen never waits on the server.
- **Accept invite:** the invite link opens `editor.html#invite=<token>`; the person chooses a password (typed twice) and is logged in. The token is removed from the address afterwards.
- **Manage editors (admins):** invite by email and role, which shows a one-time link to copy or share on WhatsApp; a list with role, status (active, new, removed), and date; Remove asks for confirmation with Cancel focused. The list refreshes when the tab is shown again.
- **Admin:** editors list with invite and remove, pending changes, reports, missing-song log.
- **Pre-service check:** output open, library cached, every list item loads, fonts loaded, storage healthy.
- **First run:** a sample service list and three or four tips.
- **Help:** connecting a projector, extending the display, fullscreen, installing the app.
- **Transfer to a church without internet** (task 2b-05): a card on the Export screen between Full backup and Restore, with what the file holds and how to use it (open the app once with internet on the other device, then Restore this file with none), and "Save a transfer file" ("Collecting the library and the Bible…" while it works). Restore takes the file too and lists the library (replaced, or kept when the one here is the same or newer) and each translation before asking to confirm.
- **Dates in the Nepali interface** (task 2b-04): every date shows the Bikram Sambat date beside it, "२०२४-०१-१५ (१ माघ २०८०)": service list names in the list picker, last changed, version history, and the admin screens. Outside the BS table (2075 to 2086) only the English date is shown.
- **Lyric sheets** (task 2b-03, `print.html`, a new tab): a toolbar (name, sheet count, "Write repeated sections out in full", "Each song on a new page", Print or save as PDF) over the sheets as they print, white pages on grey, always in the light theme. Printed: the sheets only, A4, black on white. A song sheet: number and title, each section's label then its stanzas, a repeat as its label "(again)", then authors · copyright under a thin line. A passage sheet: the reference, then the verses with small verse numbers. Opened from the service list menu (Print lyric sheets), an item's menu (Print), and the selection bars of both song lists. A song with chords (task 2c-01) prints them small and bold above the letters they start on, in the service's key, with the key in a small box after the title; "Chords" in the toolbar (shown only when a song has them) hides them.
- **Chords** (task 2c-01): the song editor has a Key field beside the language. The Display popover has a Chords row for a song in the list that has chords: −, the key as sung ("G → A", or "+2" when no key is written; pressing it goes back to the written key), +. Chords never show on the projector or remote screens.
- **Service timer** (task 2c-03): a Timer section in the live panel, under Message: a minutes box with Count down, and Count up; while running, the time (large) with Pause/Resume and Stop timer, and "Show on the main screen too". On the main screen it is small in the top right corner over a dark box; a countdown past zero shows the time over with a minus sign, in red.
- **Stage display** (task 2c-02, `stage.html`, dark, for a monitor facing the band): a top bar with a large clock, the song title and slide position ("३ / ८"), and a pill saying what the projector shows (words on screen in green; text cleared or black screen in red, with the words dimmed but still readable). Under it, the stage message in an amber band when there is one. The slide on screen fills the middle, large and centred, with chords in amber above the letters they start on; a Bible slide shows its reference. A strip at the bottom shows the next slide with its chords ("Last slide" at the end). Double-tap or F for fullscreen. Opened from the Devices dialog ("Open a stage display on this laptop", no network) or on another screen by the stage link with the screen code. The large timer beside the clock is the service timer (task 2c-03) when one is running. The live panel shows a **Stage message** field (like Message) while a stage screen is open or a stage message is out.

## 5. States to build

- Empty service list (first run).
- No search results, with "Report missing song".
- Offline (quiet footer status, never a blocking message).
- Output not open, and output closed mid-service.
- Text cleared and black screen.
- Line too long to fit (operator sees a small warning on the tile).
- Song not in this device's library (from a shared list).
- New version ready (quiet prompt, never during presenting).
- Storage nearly full. Unsupported browser.

## 6. Keyboard shortcuts

| Key | Action |
|---|---|
| Space, Right, Down, Page Down | Next slide |
| Left, Up, Page Up | Previous slide |
| 1 to 9 | Jump to verse 1 to 9 |
| C | Jump to chorus |
| R | Jump to bridge |
| T | Clear text (toggle) |
| B | Black screen (toggle) |
| / | Focus search |
| Enter (in search) | Add to list |
| Shift + Enter (in search) | Show now |
| Ctrl/Cmd + Z | Undo last list change |
| F (output window) | Fullscreen |
| ? | Shortcut help |
| Esc | Close popover or search |

The v2 artboard shows `B` on both the Bridge chip and the Black button. Bridge uses `R` so the two do not collide.

Shortcuts are ignored while typing in an input, when Ctrl, Alt, or Cmd is held, and when a held key auto-repeats (so holding `T` cannot flicker Clear on and off).

Letter and number shortcuts follow the physical key, not the typed character, so they keep working when the computer's keyboard is set to Nepali. When a device sends no physical key (some on-screen keyboards and remote tools), the typed character is used.

With nothing on screen yet, Next shows the first slide of the open song.

Space always means Next, even when a button has focus. Enter still presses the focused button, so every button stays reachable by keyboard.

Jumping (number keys, `C`, `R`, or a chip): if the current slide is already in that section, go back to the start of this pass ("sing the chorus again"). Otherwise go to the next pass of that section, or the first one if none comes later.

## 7. Accessibility and safety

- Real `button`, `a`, `input`, and `label` elements. Visible focus rings.
- Text contrast at least 4.5:1. Live and next are distinguished by labels and border weight, not color alone.
- Minimum touch target 44px on the phone remote.
- Every destructive action has an undo.

## 8. Still to design

Projector slide details, phone remote, login, Settings menu contents, Display popover, import preview, admin screens, light theme, first run, and the problem states in section 5.
