<script lang="ts">
  // Lyrics box with section labels highlighted (docs/DESIGN.md section 4).
  //
  // A textarea cannot colour single lines, so a layer behind it draws the
  // text: label lines in amber on a light tint, long lines with a wavy
  // underline, and line numbers in the left margin. The textarea on top
  // has transparent text and keeps the caret, selection, and typing. The
  // two use exactly the same font, size, weight, padding, and wrapping,
  // and scroll together, so every letter sits in the same place. Labels
  // are found by the Rust parser's own rule (labelLines), so a highlighted
  // line is exactly a line that starts a section.
  //
  // Task 1b-05 adds two helpers here:
  // - Roman typing: with it on, the word before the caret is converted
  //   (prabhu → प्रभु) when Space or Enter is pressed.
  // - Pasting Preeti text: the paste is kept as it is, and the page is
  //   told where it landed, so it can offer to convert exactly that part.
  import { tick } from 'svelte';
  import { localDigits } from '../lib/i18n/i18n.svelte';

  interface Props {
    id: string;
    value: string;
    /** One flag per line of `value`: is it a section label? */
    labels: boolean[];
    invalid?: boolean;
    describedBy?: string;
    /** Converts a romanized word; set when Roman typing is on. */
    romanTyping?: ((word: string) => string) | null;
    /** Says whether pasted text is Preeti. */
    isPreeti?: (text: string) => boolean;
    /** Preeti text was pasted between `start` and `end`. */
    onpreetipaste?: (start: number, end: number) => void;
    /** 1-based numbers of lines to mark as too long (task 1d-05). */
    warnLines?: ReadonlySet<number>;
    /** The selection changed (task 1d-06: actions on selected lines). */
    onselection?: (start: number, end: number) => void;
  }

  let {
    id,
    value = $bindable(),
    labels,
    invalid = false,
    describedBy,
    romanTyping = null,
    isPreeti,
    onpreetipaste,
    warnLines = new Set(),
    onselection,
  }: Props = $props();

  function reportSelection() {
    onselection?.(area.selectionStart, area.selectionEnd);
  }

  /** Selects `start..end` in the box after the text changed (line actions). */
  export async function selectRange(start: number, end: number) {
    await tick(); // the new value must be in the textarea first
    area.focus();
    area.setSelectionRange(start, end);
    syncScroll();
    reportSelection();
  }

  let backdrop: HTMLDivElement;
  let area: HTMLTextAreaElement;
  const lines = $derived(value.split('\n'));

  function syncScroll() {
    backdrop.scrollTop = area.scrollTop;
    backdrop.scrollLeft = area.scrollLeft;
  }

  /** Replaces `start..end` with `text` and puts the caret at `caret`. */
  async function splice(start: number, end: number, text: string, caret: number) {
    value = value.slice(0, start) + text + value.slice(end);
    await tick(); // let Svelte write the new value into the textarea first
    area.setSelectionRange(caret, caret);
    syncScroll();
  }

  function onKeydown(event: KeyboardEvent) {
    if (!romanTyping || event.isComposing || event.ctrlKey || event.altKey || event.metaKey) return;
    if (event.key !== ' ' && event.key !== 'Enter') return;
    const caret = area.selectionStart;
    if (caret !== area.selectionEnd) return;
    // The romanized word just typed: letters and the scheme's marks.
    const word = /[A-Za-z~|]+$/.exec(value.slice(0, caret))?.[0];
    if (!word) return;
    const converted = romanTyping(word);
    if (converted === word) return;
    event.preventDefault();
    const typed = event.key === 'Enter' ? '\n' : ' ';
    const start = caret - word.length;
    void splice(start, caret, converted + typed, start + converted.length + 1);
  }

  function onPaste(event: ClipboardEvent) {
    const text = event.clipboardData?.getData('text/plain') ?? '';
    if (!text || !isPreeti?.(text)) return;
    // Paste it ourselves, so we know exactly where it went.
    event.preventDefault();
    const start = area.selectionStart;
    const end = area.selectionEnd;
    const clean = text.replace(/\r\n?/g, '\n');
    void splice(start, end, clean, start + clean.length).then(() => onpreetipaste?.(start, start + clean.length));
  }
</script>

<div class="field">
  <div class="backdrop" bind:this={backdrop} aria-hidden="true">
    <!-- Line numbers sit in the left padding, beside the first row of each
         line. The warning list under the box says the same for screen readers. -->
    {#each lines as line, i (i)}<div class="row" class:label={labels[i]} class:warn={warnLines.has(i + 1)}
        ><span class="num">{localDigits(i + 1)}</span><span class="text">{line || ' '}</span></div
      >{/each}
  </div>
  <textarea
    {id}
    bind:this={area}
    bind:value
    spellcheck="false"
    aria-invalid={invalid}
    aria-describedby={describedBy}
    onscroll={syncScroll}
    onkeydown={onKeydown}
    onpaste={onPaste}
    onselect={reportSelection}
    onkeyup={reportSelection}
    onmouseup={reportSelection}
    oninput={reportSelection}
  ></textarea>
</div>

<style>
  /* Design: "Song editor" board. The box border and background belong to
     the editor around this field. */
  .field {
    position: relative;
    height: 100%;
  }

  /* Identical text layout in both layers. Left padding holds the numbers. */
  .backdrop,
  textarea {
    position: absolute;
    inset: 0;
    margin: 0;
    padding: 10px var(--space-4) 10px 44px;
    font: inherit;
    font-size: 16px;
    font-weight: 500;
    line-height: 1.75;
    white-space: pre-wrap;
    overflow-wrap: break-word;
    border: 0;
  }

  .backdrop {
    overflow: hidden;
    color: var(--text);
    background: var(--bg);
  }

  .row {
    position: relative;
  }

  /* The tint spans the whole row, number margin included. */
  .row.label {
    margin: 0 calc(-1 * var(--space-4)) 0 -44px;
    padding: 0 var(--space-4) 0 44px;
    background: color-mix(in srgb, var(--accent) 10%, transparent);
  }

  .row.label .text {
    color: var(--accent);
  }

  /* Too long for one row on a slide: a wavy underline and an amber number. */
  .row.warn .text {
    text-decoration: underline wavy var(--accent) 1px;
    text-underline-offset: 6px;
  }

  .num {
    position: absolute;
    left: -44px;
    width: 32px;
    text-align: right;
    color: var(--text-dim);
    font-size: var(--text-small);
    font-weight: 400;
    /* The row's line height, so the number sits level with the text. */
    line-height: 28px;
    font-variant-numeric: tabular-nums;
    user-select: none;
  }

  .row.label .num {
    left: 0;
  }

  .row.warn .num {
    color: var(--accent);
    font-weight: 700;
  }

  textarea {
    resize: none;
    overflow-y: auto;
    background: transparent;
    /* The backdrop draws the letters; this layer keeps the caret. */
    color: transparent;
    caret-color: var(--text);
  }

  textarea::selection {
    background: rgb(110 155 240 / 0.35);
  }

  textarea:focus {
    outline: none;
  }

  /* Windows high contrast: draw the text in the textarea itself. */
  @media (forced-colors: active) {
    textarea {
      color: CanvasText;
    }

    .backdrop .text {
      visibility: hidden;
    }
  }
</style>