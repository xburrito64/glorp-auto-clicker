<!-- Glorp's spring: blossom trees, a garden you plant yourself, a shower now and then. -->
<script lang="ts">
  import { fade, fly } from "svelte/transition";
  import { keep, recall } from "$lib/keep";
  import { gardenLines } from "$lib/seasons/spring";
  import Falling from "./Falling.svelte";
  import Flower from "./Flower.svelte";
  import Moon from "./Moon.svelte";
  import { PETAL } from "./shapes";
  import Toy from "./Toy.svelte";
  import type { SceneProps } from "./types";
  import Ufo from "./Ufo.svelte";

  let { phase, day, say, raining, rainbow }: SceneProps & { raining: boolean; rainbow: boolean } = $props();

  const petal = (x: number, y: number, r: number, s: number) => `<path transform='translate(${x} ${y}) rotate(${r}) scale(${s})' fill='#ffb3d1' d='${PETAL}'/>`;
  const PETALS = petal(20, 30, 20, 0.6) + petal(96, 70, 110, 0.5) + petal(150, 24, 60, 0.65) + petal(58, 128, 160, 0.55) + petal(128, 160, 30, 0.6);
  const drop = (x: number, y: number) => `<path d='M${x} ${y} l-3 13' stroke='#7fbdf0' stroke-width='2.2' stroke-linecap='round'/>`;
  const DROPS = drop(12, 8) + drop(48, 40) + drop(84, 14) + drop(30, 72) + drop(68, 88) + drop(98, 60);

  const TREES = [[40, 150, 1], [346, 146, 0.82]];

  /** The garden: every click plants the next flower. */
  const SPOTS = [[22, 180, "#ff8fc0"], [52, 186, "#ffd34f"], [84, 180, "#9fb4ff"], [36, 168, "#ff9d6b"], [104, 188, "#ff8fc0"], [70, 170, "#d59bff"]] as const;
  let planted = $state(recall("garden", 0));
  $effect(() => keep("garden", planted));
  function plant() {
    planted = Math.min(SPOTS.length, planted + 1);
    say(gardenLines[planted === SPOTS.length ? 3 : planted === 4 ? 2 : planted === 1 ? 0 : 1]);
  }
</script>

<svg class="land" viewBox="0 0 376 196" preserveAspectRatio="none" aria-hidden="true">
  {#if phase === "night"}<Moon x={336} y={54} {day} />{/if}
  {#if rainbow}
    <g class="rainbow" in:fade={{ duration: 2000 }} out:fade={{ duration: 2500 }}>
      {#each ["#ff7a8a", "#ffb35c", "#ffe26a", "#8fe07a", "#74c4ff", "#b79aff"] as c, i (c)}<path d="M{24 + i * 7} 170 A{164 - i * 7} {150 - i * 7} 0 0 1 {352 - i * 7} 170" style="stroke:{c}" />{/each}
    </g>
  {/if}
  <path fill="var(--scene-far)" d="M0 136 Q60 104 130 132 Q200 98 262 128 Q320 106 376 130 V196 H0 Z" />
  {#each TREES as [x, y, s] (x)}
    <g transform="translate({x} {y}) scale({s})">
      <path d="M-5 4 Q-2 -18 -7 -34 L1 -26 L8 -38 Q3 -18 6 4 Z" fill="#9a6a55" />
      <path class="blossom" d="M-34 -42 C-40 -62 -22 -76 -8 -72 C0 -88 26 -84 28 -68 C44 -64 42 -42 26 -38 C14 -28 -8 -30 -14 -34 C-24 -28 -34 -34 -34 -42 Z" />
      <circle cx="-14" cy="-56" r="5" class="puff" /><circle cx="12" cy="-68" r="6" class="puff" /><circle cx="18" cy="-48" r="4" class="puff" />
    </g>
  {/each}
  <path fill="var(--scene-mid)" d="M0 152 Q80 132 160 152 T376 146 V196 H0 Z" />
  <Ufo x={298} y={150} tilt={-9}>
    <!-- a flower pot now -->
    <path d="M-29 -9 q-2 -8 -5 -10 M-23 -11 q1 -9 4 -12 M25 -10 q3 -7 6 -9" stroke="#3f9a4a" stroke-width="2.2" fill="none" stroke-linecap="round" />
    <g transform="translate(-35 -21) scale(0.5)"><Flower color="#ffd34f" /></g><g transform="translate(-18 -26) scale(0.5)"><Flower color="#ff8fc0" /></g><g transform="translate(32 -21) scale(0.5)"><Flower color="#9fb4ff" /></g>
  </Ufo>
  <path fill="var(--scene-ground)" stroke="var(--scene-line)" stroke-width="1.5" d="M-2 166 Q60 152 128 165 T262 160 Q320 148 378 163 V198 H-2 Z" />
  {#each [126, 236, 252, 330, 362] as x, i (x)}<path class="grass" d="M{x} {182 + (i % 2) * 6} q-2 -7 -5 -8 M{x} {182 + (i % 2) * 6} v-10 M{x} {182 + (i % 2) * 6} q2 -7 5 -8" />{/each}
</svg>

<Toy x={8} y={150} w={108} h={46} label="Plant a flower" onclick={plant}>
  <svg viewBox="0 0 108 46">
    <path d="M6 34 Q12 18 34 21 Q58 10 80 20 Q102 20 104 34 Q98 45 54 44 Q10 45 6 34 Z" class="dirt" />
    {#each [[24, 32], [46, 28], [68, 34], [88, 30]] as [x, y] (x)}<ellipse cx={x} cy={y} rx="5" ry="2" class="hole" />{/each}
    {#each SPOTS.slice(0, planted) as [x, y, c], i (i)}
      <g transform="translate({x - 8} {y - 150})"><g class="grown">
        <path d="M0 4 Q1 -6 0 -14 M0 -2 q6 -2 8 -7" stroke="#2f8a3f" stroke-width="2.8" fill="none" stroke-linecap="round" />
        <g transform="translate(0 -18) scale(0.72)"><Flower color={c} /></g>
      </g></g>
    {/each}
  </svg>
</Toy>
{#if planted >= 4 && !raining && phase !== "night"}
  <!-- flies off when it rains -->
  <div class="bee-way" in:fly={{ x: -60, y: -30, duration: 900 }} out:fly={{ x: 60, y: -130, duration: 900 }}><div class="bee" aria-hidden="true"><svg viewBox="-14 -12 28 24">
    <ellipse cx="-2" cy="-7" rx="5" ry="6" class="wing" /><ellipse cx="4" cy="-7" rx="4.5" ry="5.5" class="wing" /><ellipse rx="10" ry="7" fill="#ffd34f" stroke="#4a3a1c" stroke-width="1.6" /><path d="M-3 -6.5 V6.5 M3 -6 V6" stroke="#4a3a1c" stroke-width="3" /><circle cx="7" cy="-1.5" r="1.4" fill="#4a3a1c" />
  </svg></div></div>
{/if}

{#if raining}
  <div class="weather" in:fade={{ duration: 1500 }} out:fade={{ duration: 2000 }}><Falling sheet={DROPS} tile={110} secs={0.75} /></div>
{:else}
  <div class="weather" in:fade={{ duration: 2000 }} out:fade={{ duration: 1500 }}><Falling sheet={PETALS} tile={180} secs={16} /></div>
{/if}

<style>
  .land { position: absolute; inset: 0; width: 100%; height: 100%; }
  .blossom { fill: var(--scene-tree); stroke: color-mix(in srgb, var(--scene-tree) 72%, #7a2a5a); stroke-width: 2; }
  .puff { fill: #fff; opacity: 0.45; }
  .grass { fill: none; stroke: var(--scene-line); stroke-width: 2.2; stroke-linecap: round; }
  .rainbow path { fill: none; stroke-width: 7.5; }
  .rainbow { opacity: 0.6; }
  .dirt { fill: #9b6b4a; stroke: #74492e; stroke-width: 2; }
  .hole { fill: #74492e; }
  .grown { animation: grow 0.5s cubic-bezier(0.3, 1.7, 0.5, 1); }
  .weather { position: absolute; inset: 0; z-index: 1; pointer-events: none; }
  .bee-way { position: absolute; inset: 0; z-index: 1; pointer-events: none; }
  .bee { position: absolute; left: 14px; top: 116px; width: 22px; height: 19px; z-index: 1; pointer-events: none; animation: buzz 7s ease-in-out infinite; will-change: transform; }
  .bee svg { width: 100%; height: 100%; }
  .wing { fill: #fff; stroke: #9fb7d0; stroke-width: 1; opacity: 0.9; }
  @keyframes grow { from { transform: scale(0); } }
  @keyframes buzz {
    0%, 100% { transform: translate(0, 10px); }
    20% { transform: translate(26px, -4px); }
    45% { transform: translate(62px, 14px); }
    70% { transform: translate(84px, -6px); }
    85% { transform: translate(40px, 6px); }
  }
</style>
