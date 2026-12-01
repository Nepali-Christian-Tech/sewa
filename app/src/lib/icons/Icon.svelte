<script lang="ts">
  // One icon from the app's set (lib/icons/icons.ts). Always hidden from
  // screen readers: the control that holds it carries the name.
  import { ICONS, type IconName } from './icons';

  interface Props {
    name: IconName;
    size?: number;
  }

  let { name, size = 18 }: Props = $props();
</script>

<svg class="icon" aria-hidden="true" focusable="false" viewBox="0 0 24 24" width={size} height={size}>
  <path d={ICONS[name]} />
</svg>

<style>
  .icon {
    flex: none;
    fill: none;
    stroke: currentColor;
    stroke-width: 1.8;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
</style>
