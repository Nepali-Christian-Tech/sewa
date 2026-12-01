<script lang="ts">
  // Lines of a slide with each chord above the letters it starts on
  // (task 2c-01), for the stage screen. Without chords, just the lines.
  import { chordPieces, type ChordAt } from '../lib/lyrics/chordPieces';

  interface Props {
    lines: string[];
    chords: ChordAt[][] | null | undefined;
  }

  let { lines, chords }: Props = $props();
</script>

{#each lines as line, l (l)}
  {#if chords && chords[l]?.length}
    <p class="line with-chords">
      {#each chordPieces(line, chords[l]) as piece, p (p)}<span class="piece"
          ><span class="chord">{piece.chord ?? ''}</span><span class="words">{piece.text}</span></span
        >{/each}
    </p>
  {:else}
    <!-- The chord row stays empty, so lines with and without chords keep the same spacing. -->
    <p class="line" class:spaced={!!chords}>
      {#if chords}<span class="piece"><span class="chord"></span><span class="words">{line}</span></span>{:else}{line}{/if}
    </p>
  {/if}
{/each}

<style>
  .line {
    margin: 0;
  }

  .with-chords,
  .spaced {
    display: flex;
    flex-wrap: wrap;
    justify-content: center;
    align-items: flex-end;
  }

  .piece {
    display: inline-flex;
    flex-direction: column;
    white-space: pre;
  }

  .chord {
    min-height: 1.15em;
    padding-right: 0.3em;
    color: #ffc266;
    font-size: 0.62em;
    font-weight: 700;
    line-height: 1.15;
    text-align: left;
  }
</style>
