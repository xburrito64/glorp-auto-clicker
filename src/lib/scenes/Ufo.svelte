<!-- The ufo Glorp came with. It turns up in every season. Drawn around 0,0, 72 wide. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  let { x, y, tilt = 0, children }: { x: number; y: number; tilt?: number; children?: Snippet } = $props();
</script>

<g transform="translate({x} {y}) rotate({tilt})">
  <path class="dome" d="M-16 -8 C-16 -30 16 -30 16 -8 Z" />
  <path class="shine" d="M-9 -13 C-8 -20 -4 -23 0 -23.5" />
  <ellipse class="saucer" cx="0" cy="-3" rx="36" ry="10" />
  {#each [[-22, 0], [-8, 3], [8, 3], [22, 0]] as [lx, ly] (lx)}<circle class="light" cx={lx} cy={ly} r="2.6" />{/each}
  {@render children?.()}
</g>

<style>
  .dome { fill: var(--scene-window, #d8f4ff); stroke: #5d6c9a; stroke-width: 2; }
  .shine { fill: none; stroke: #fff; stroke-width: 2.5; stroke-linecap: round; }
  .saucer { fill: #a99be8; stroke: #6656ab; stroke-width: 2; }
  .light { fill: var(--glorp-orb); }
</style>
