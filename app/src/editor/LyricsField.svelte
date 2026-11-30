<script lang="ts">
  // Lyrics box with section labels highlighted (docs/DESIGN.md section 4).
  //
  // A textarea cannot colour single lines, so a layer behind it shows the
  // same text, invisible, with label lines given a background. The two
  // use exactly the same font, size, padding, and wrapping, and scroll
  // together, so the highlight sits under the right line. Labels are found
  // by the Rust parser's own rule (labelLines), so a highlighted line is
  // exactly a line that starts a section.

  interface Props {
    id: string;
    value: string;
    /** One flag per line of `value`: is it a section label? */
    labels: boolean[];
    invalid?: boolean;
    describedBy?: string;
  }

  let { id, value = $bindable(), labels, invalid = false, describedBy }: Props = $props();

  let backdrop: HTMLDivElement;
  const lines = $derived(value.split('\n'));

  function syncScroll(event: Event) {
    const area = event.currentTarget as HTMLTextAreaElement;
    backdrop.scrollTop = area.scrollTop;
    backdrop.scrollLeft = area.scrollLeft;
  }
</script>

<div class="field">
  <div class="backdrop" bind:this={backdrop} aria-hidden="true">
    {#each lines as line, i (i)}<div class="row" class:label={labels[i]}>{line || ' '}</div>{/each}
  </div>
  <textarea
    {id}
    bind:value
    spellcheck="false"
    aria-invalid={invalid}
    aria-describedby={describedBy}
    onscroll={syncScroll}
  ></textarea>
</div>

<style>
  .field {
    position: relative;
    height: 100%;
    min-height: 360px;
  }

  /* Identical text layout in both layers. */
  .backdrop,
  textarea {
    position: absolute;
    inset: 0;
    margin: 0;
    padding: var(--space-4);
    font: inherit;
    font-size: var(--text-tile);
    line-height: var(--leading-lyrics);
    white-space: pre-wrap;
    overflow-wrap: break-word;
    border: 1px solid transparent;
    border-radius: var(--radius-md);
  }

  .backdrop {
    overflow: hidden;
    color: transparent;
    background: var(--bg);
  }

  .row.label {
    background: color-mix(in srgb, var(--accent) 28%, transparent);
    border-radius: 3px;
  }

  textarea {
    resize: none;
    overflow-y: auto;
    background: transparent;
    color: var(--text);
    border-color: var(--line-strong);
  }

  textarea:focus {
    border-color: var(--accent);
    outline: none;
  }

  textarea[aria-invalid='true'] {
    border-color: var(--danger);
  }
</style>
