<!-- Fireworks. -->
<script lang="ts">
  const BURSTS = [
    { x: 62, y: 54, s: 1, color: "#ffd34f", delay: 0 },
    { x: 312, y: 46, s: 1.15, color: "#ff7eb6", delay: -1.1 },
    { x: 258, y: 84, s: 0.7, color: "#7ce0ff", delay: -2 },
    { x: 108, y: 88, s: 0.65, color: "#a8ff8f", delay: -2.7 },
  ];
  const RAYS = Array.from({ length: 12 }, (_, i) => i * 30);
</script>

<svg viewBox="0 0 376 196" aria-hidden="true">
  {#each BURSTS as b (b.x)}
    <g transform="translate({b.x} {b.y}) scale({b.s})">
      <g class="burst" style="stroke:{b.color}; fill:{b.color}; animation-delay:{b.delay}s">
        {#each RAYS as r (r)}<g transform="rotate({r})"><path d="M0 -13 V-27" /><circle cx="0" cy="-34" r="1.8" /></g>{/each}
      </g>
    </g>
  {/each}
</svg>

<style>
  svg { position: absolute; top: 0; left: 0; width: 100%; pointer-events: none; overflow: visible; }
  .burst { stroke-width: 3; stroke-linecap: round; opacity: 0; animation: burst 3.6s ease-out infinite; }
  @keyframes burst {
    0% { transform: scale(0.05); opacity: 0; }
    6% { opacity: 1; }
    30% { transform: scale(1); opacity: 1; }
    48%, 100% { transform: translateY(7px) scale(1.12); opacity: 0; }
  }
  @media (prefers-reduced-motion: reduce) { .burst { animation: none; opacity: 0.8; transform: scale(0.9); } }
</style>
