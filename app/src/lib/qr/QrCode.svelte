<script lang="ts">
  // A QR code as an SVG (task 1c-03), black on white with the quiet zone
  // the standard asks for, so phone cameras read it in either theme.
  import { qrPath, type QrPath } from './qr';

  interface Props {
    text: string;
    label: string;
    /** Width and height in CSS pixels. */
    size?: number;
  }

  let { text, label, size = 168 }: Props = $props();

  let qr = $state.raw<QrPath | null>(null);

  $effect(() => {
    const wanted = text;
    let stale = false;
    void qrPath(wanted).then((made) => {
      if (!stale) qr = made;
    });
    return () => (stale = true);
  });

  /** Four modules of white around the code. */
  const QUIET = 4;
</script>

{#if qr}
  <svg
    role="img"
    aria-label={label}
    width={size}
    height={size}
    viewBox={`${-QUIET} ${-QUIET} ${qr.size + QUIET * 2} ${qr.size + QUIET * 2}`}
    shape-rendering="crispEdges"
  >
    <rect x={-QUIET} y={-QUIET} width={qr.size + QUIET * 2} height={qr.size + QUIET * 2} fill="#fff" />
    <path d={qr.path} fill="#000" />
  </svg>
{:else}
  <div class="placeholder" style:width="{size}px" style:height="{size}px"></div>
{/if}

<style>
  svg,
  .placeholder {
    display: block;
    border-radius: var(--radius-sm);
  }

  .placeholder {
    background: #fff;
    opacity: 0.2;
  }
</style>
