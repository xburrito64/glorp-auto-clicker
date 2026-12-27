<!--
  What lies along the top edge of the tray menu, where Glorp holds on: snow in winter, leaves in
  autumn and so on. Without a season it's his own slime, slowly dripping.
-->
<script lang="ts">
  import type { Season } from "$lib/seasons/calendar";
  import { LEAF, LEAF_COLORS, PETAL } from "$lib/scenes/shapes";

  let { season }: { season?: Season } = $props();

  /** Leaves on the edge: x, y, turn, size. */
  const LEAVES = [
    [20, 17, 70, 0.95], [34, 11, -50, 0.8], [50, 15, 100, 0.7], [208, 14, -75, 0.8], [224, 11, 35, 0.95], [240, 18, 95, 0.8], [196, 16, 60, 0.65],
  ];
  const FLOWERS = [
    [22, 9, "#ffb3d1"], [38, 13, "#fff"], [216, 12, "#ffe27a"], [233, 8, "#ffb3d1"],
  ] as const;
</script>

<svg class="edge" viewBox="0 0 256 44" aria-hidden="true">
  {#if season === "winter"}
    <path class="fill" d="M1 32 C-2 16 10 9 24 11 C38 3 58 6 70 10 C92 5 108 8 128 9 C150 5 168 8 186 10 C202 4 220 4 232 11 C246 9 258 16 255 32 Q251 41 245 33 Q239 27 232 31 Q226 39 219 30 Q208 24 196 28 Q190 34 183 27 Q160 22 128 25 Q100 22 76 27 Q69 37 61 29 Q50 25 40 30 Q33 41 26 31 Q17 26 11 34 Q5 40 1 32 Z" />
    <path class="shade" d="M12 25 Q20 18 32 20 M206 18 Q222 15 238 22" />
  {:else if season === "autumn"}
    {#each LEAVES as [x, y, turn, size], i (i)}
      <path class="leaf" d={LEAF} style="fill:{LEAF_COLORS[i % 5]}" transform="translate({x} {y}) rotate({turn}) scale({size})" />
    {/each}
  {:else if season === "spring"}
    <path class="fill" d="M1 32 C-1 18 10 13 22 14 L26 7 L30 14 L37 9 L40 14 H214 L218 7 L222 14 L229 9 L232 14 C246 13 257 18 255 32 Q248 24 238 25 H18 Q8 24 1 32 Z" />
    {#each FLOWERS as [x, y, color], i (i)}
      <g transform="translate({x} {y})">
        {#each [0, 72, 144, 216, 288] as turn (turn)}<path class="petal" d={PETAL} style="fill:{color}" transform="rotate({turn}) translate(0 -3.6) scale(0.52)" />{/each}
        <circle r="2.1" fill="#ffc94d" />
      </g>
    {/each}
  {:else if season === "summer"}
    <path class="fill" d="M1 32 C-2 17 12 10 30 12 C52 4 72 14 96 13 C130 10 160 14 184 12 C206 3 226 8 236 12 C250 12 258 19 255 32 Q246 23 226 26 Q200 21 176 25 Q128 22 80 26 Q50 21 28 26 Q10 23 1 32 Z" />
    <g class="grains"><circle cx="24" cy="19" r="1.2" /><circle cx="42" cy="16" r="1" /><circle cx="58" cy="20" r="1.2" /><circle cx="196" cy="18" r="1.2" /><circle cx="244" cy="21" r="1" /></g>
    <path class="star" d="M220 -1 l2.6 5.6 6.2 .5 -4.7 4 1.6 6 -5.7-3.2 -5.3 3.4 1.2-6.1 -4.9-3.8 6.2-.7 Z" transform="rotate(12 220 8)" />
  {:else}
    <path class="goo" d="M1 32 C-2 18 10 12 24 12 H232 C246 12 258 18 255 32 Q249 24 243 26 Q238 28 237 33 Q234 40 230 33 Q229 25 218 24 Q204 23 200 24 H56 Q46 24 44 29 Q42 35 38 29 Q36 24 30 24 Q24 25 23 33 Q22 42 18 42 Q13 42 13 33 Q12 24 1 32 Z" />
    <path class="shine" d="M12 20 Q18 16.5 27 16.5 M226 16.5 Q236 16.5 243 20" />
    <path class="drop" d="M0 0 Q4 6 4 9 A4 4 0 0 1 -4 9 Q-4 6 0 0 Z" />
  {/if}
</svg>

<style>
  .edge {
    position: absolute;
    left: 0;
    top: -14px;
    width: 256px;
    height: 44px;
    overflow: visible;
    pointer-events: none;
  }
  .fill {
    fill: var(--scene-ground);
    stroke: var(--scene-line);
    stroke-width: 2;
    stroke-linejoin: round;
  }
  .shade {
    fill: none;
    stroke: #fff;
    stroke-width: 3;
    stroke-linecap: round;
    opacity: 0.7;
  }
  .goo {
    fill: var(--glorp-mid);
    stroke: var(--glorp-outline);
    stroke-width: 2;
    stroke-linejoin: round;
  }
  .shine {
    fill: none;
    stroke: var(--glorp-light);
    stroke-width: 3;
    stroke-linecap: round;
  }
  .drop {
    fill: var(--glorp-mid);
    stroke: var(--glorp-outline);
    stroke-width: 1.6;
    animation: drip 6s ease-in infinite 1.5s both;
  }
  .leaf {
    stroke: #8f3f1f;
    stroke-width: 1.4;
    stroke-linejoin: round;
  }
  .petal {
    stroke: rgb(0 0 0 / 0.22);
    stroke-width: 1;
  }
  .grains {
    fill: var(--scene-line);
  }
  .star {
    fill: #ff9d7a;
    stroke: #c9603f;
    stroke-width: 1.8;
    stroke-linejoin: round;
  }
  @keyframes drip {
    0%, 55% { transform: translate(18px, 32px) scale(0); opacity: 1; }
    72% { transform: translate(18px, 33px) scale(0.9); opacity: 1; }
    92% { transform: translate(18px, 92px) scale(0.9); opacity: 0.8; }
    100% { transform: translate(18px, 112px) scale(0.7); opacity: 0; }
  }
</style>
