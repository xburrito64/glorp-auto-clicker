<!-- Things drifting down (or up): whole sheets moved as one piece, dozens of bits for the price of one. -->
<script lang="ts">
  let { sheet, tile, secs, front = false, up = false, opacity = 1 }: { sheet: string; tile: number; secs: number; front?: boolean; up?: boolean; opacity?: number } = $props();
  const image = $derived(`url("data:image/svg+xml,${encodeURIComponent(`<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 ${tile} ${tile}'>${sheet}</svg>`)}")`);
</script>

<div class="sheet" class:front class:up style='--tile:{tile}px; --secs:{secs}s; opacity:{opacity}; background-image:{image}'></div>

<style>
  .sheet {
    position: absolute;
    left: -20px;
    right: -20px;
    top: calc(var(--tile) * -1);
    bottom: 0;
    background-size: var(--tile) var(--tile);
    animation: fall var(--secs) linear infinite;
    will-change: transform;
    pointer-events: none;
  }
  .front { z-index: 1; }
  .up { animation-direction: reverse; }
  @keyframes fall {
    0% { transform: translate(0, 0); }
    25% { transform: translate(12px, calc(var(--tile) * 0.25)); }
    50% { transform: translate(0, calc(var(--tile) * 0.5)); }
    75% { transform: translate(-12px, calc(var(--tile) * 0.75)); }
    100% { transform: translate(0, var(--tile)); }
  }
  @media (prefers-reduced-motion: reduce) {
    .sheet { animation: none; }
  }
</style>
