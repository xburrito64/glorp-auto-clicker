<!-- The new season sweeps through the whole window: snow, petals, a wave, or leaves. Halfway,
     everything is covered: that's when the look underneath changes. -->
<script lang="ts" module>
  export const GUST_MS = 1500;
  /** When the window is fully covered. */
  export const GUST_COVERED_MS = 700;
</script>

<script lang="ts">
  import { LEAF, LEAF_COLORS, PETAL } from "$lib/scenes/shapes";
  import type { Season } from "$lib/seasons/calendar";
  let { season }: { season: Season } = $props();

  const SPOTS = [[22, 30, 4], [80, 14, 2.5], [132, 52, 5], [50, 88, 3], [104, 112, 4], [152, 138, 2.5], [30, 146, 4.5]];
  const LOOKS: Record<Season, { edge: string; mid: string; bit: (r: number, i: number) => string }> = {
    winter: { edge: "#ffffff", mid: "#f3f9ff", bit: (r) => `<circle r='${r}' fill='#fff' stroke='#c3dcf5'/>` },
    spring: { edge: "#ffe3ef", mid: "#fff6fa", bit: (r, i) => `<path d='${PETAL}' transform='rotate(${i * 50}) scale(${r / 3.2})' fill='#ff9cc4'/>` },
    summer: { edge: "#7fdcf0", mid: "#c8f3fb", bit: (r) => `<circle r='${r * 1.7}' fill='#fff' fill-opacity='.5' stroke='#fff' stroke-width='1.6'/>` },
    autumn: { edge: "#ffc983", mid: "#ffe3bd", bit: (r, i) => `<path d='${LEAF}' transform='rotate(${i * 50}) scale(${r / 2.6})' fill='${LEAF_COLORS[i % 5]}' stroke='#8f3f1f' stroke-width='.8'/>` },
  };
  const look = $derived(LOOKS[season]);
  const bits = $derived(
    `url("data:image/svg+xml,${encodeURIComponent(`<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 170 170'>${SPOTS.map(([x, y, r], i) => `<g transform='translate(${x} ${y})'>${look.bit(r, i)}</g>`).join("")}</svg>`)}")`,
  );
</script>

<div class="gust" style="--ms:{GUST_MS}ms; --edge:{look.edge}; --mid:{look.mid}" aria-hidden="true">
  <div class="cloud"></div>
  <div class="flakes" style="background-image:{bits}"></div>
</div>

<style>
  .gust {
    position: fixed;
    inset: 0;
    z-index: 50;
    overflow: hidden;
    pointer-events: none;
  }
  .cloud,
  .flakes {
    position: absolute;
    top: -10%;
    bottom: -10%;
    left: -100%;
    width: 300%;
    will-change: transform;
  }
  .cloud {
    background: linear-gradient(97deg, transparent 4%, color-mix(in srgb, var(--edge) 75%, transparent) 17%, var(--edge) 26%, var(--mid) 50%, var(--edge) 74%, color-mix(in srgb, var(--edge) 75%, transparent) 83%, transparent 96%);
    animation: sweep var(--ms) cubic-bezier(0.45, 0.1, 0.55, 0.9) both;
  }
  .flakes {
    background-size: 170px 170px;
    animation: whirl var(--ms) ease-in both;
  }
  @keyframes sweep {
    0% { transform: translateX(-67%); }
    44% { transform: translateX(-4%); }
    54% { transform: translateX(4%); }
    100% { transform: translateX(67%); }
  }
  @keyframes whirl {
    0% { transform: translate(-60%, -30px); opacity: 0; }
    15%, 85% { opacity: 1; }
    100% { transform: translate(33%, 60px); opacity: 0; }
  }
</style>
