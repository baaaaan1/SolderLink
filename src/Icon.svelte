<script lang="ts">
  import iconSprite from './icons.svg?no-inline';
  import type { IconName } from './icons';

  let { name, size = 16 }: { name: IconName; size?: number } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 24 24" aria-hidden="true" focusable="false">
  <use href={`${iconSprite}#${name}`} />
</svg>

<style>
  svg { display: block; flex-shrink: 0; }
</style>
