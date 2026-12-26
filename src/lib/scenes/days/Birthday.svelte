<!-- Glorp's birthday: balloons, and a cake with one candle for every year. -->
<script lang="ts">
  import { keep, recall } from "$lib/keep";
  import { ageIn, candleLines, relitLines } from "$lib/seasons/days";
  import Burst from "../Burst.svelte";
  import Toy from "../Toy.svelte";
  import type { DayProps } from "../types";
  let { say, year }: DayProps = $props();

  const age = $derived(ageIn(year));
  const candles = $derived(Array.from({ length: Math.min(age, 7) }, (_, i) => 32 + (i - (Math.min(age, 7) - 1) / 2) * 6));
  let burning = $state(recall("candles", true));
  $effect(() => keep("candles", burning));
  let wishes = $state(0);
  function blow() {
    burning = !burning;
    say(burning ? relitLines[0] : candleLines[wishes++ % candleLines.length]);
  }
  const BALLOONS = [[24, 62, "#ff7a9c", 0], [54, 42, "#ffd34f", -1.5], [82, 74, "#74c4ff", -3], [330, 58, "#b18cff", -2], [356, 84, "#7fe08a", -0.7]] as const;
</script>

{#each BALLOONS as [x, y, c, d] (x)}
  <div class="balloon" style="left:{(x / 376) * 100}%; top:{y - 22}px; animation-delay:{d}s" aria-hidden="true">
    <svg viewBox="0 0 30 78"><path d="M15 38 Q10 52 16 62 T14 78" fill="none" stroke="#8d93a8" stroke-width="1.6" /><path d="M15 2 C25 2 28 11 28 18 C28 27 21 34 15 36 C9 34 2 27 2 18 C2 11 5 2 15 2 Z M12 40 L15 35 L18 40 Z" style="fill:{c}; stroke:color-mix(in srgb, {c} 60%, #402050)" stroke-width="1.8" stroke-linejoin="round" /><path d="M8 15 Q9 8 14 7" fill="none" stroke="#fff" stroke-width="2.6" stroke-linecap="round" opacity="0.8" /></svg>
  </div>
{/each}

<Toy x={298} y={130} w={66} h={62} label={burning ? "Blow out the candle" : "Light the candle"} onclick={blow}>
  <svg viewBox="0 0 64 60">
    <ellipse cx="32" cy="54" rx="30" ry="5" fill="#fff" stroke="#b9bfd4" stroke-width="2" />
    <path d="M7 34 H57 V52 Q32 58 7 52 Z" fill="#ffd9a8" stroke="#a9693c" stroke-width="2.4" stroke-linejoin="round" /><path d="M7 43 Q32 49 57 43" stroke="#ff8fb1" stroke-width="4" fill="none" />
    <path d="M7 34 C7 26 57 26 57 34 V38 q-4 7 -8 0 q-5 8 -9 1 q-4 6 -8 0 q-5 8 -9 0 q-4 6 -8 0 q-4 5 -8 -1 Z" fill="#8fe866" stroke="#2a7f3c" stroke-width="2.2" stroke-linejoin="round" />
    {#each candles as x, i (i)}
      <rect x={x - 1.8} y="17" width="3.6" height="13" rx="1.5" fill={i % 2 ? "#74c4ff" : "#ff7eb6"} stroke="#5a4a78" stroke-width="1.2" />
      {#if burning}<path d="M{x} 5 C{x + 5} 11 {x + 3} 16 {x} 16 C{x - 3} 16 {x - 5} 11 {x} 5 Z" fill="#ffd34f" stroke="#ff8a3d" stroke-width="1.8" />{:else}<path class="smoke" d="M{x} 15 q-4 -4 0 -8 t0 -8" />{/if}
    {/each}
  </svg>
</Toy>
{#if wishes > 0 && !burning}<Burst x={331} y={150} count={18} />{/if}

<style>
  .balloon { position: absolute; width: 30px; height: 78px; margin-left: -15px; transform-origin: 50% 100%; animation: sway 5s ease-in-out infinite; will-change: transform; pointer-events: none; }
  .balloon svg { width: 100%; height: 100%; overflow: visible; }
  .smoke { fill: none; stroke: #c9cfdf; stroke-width: 2.4; stroke-linecap: round; opacity: 0; animation: smoke 1.6s ease-out; }
  @keyframes sway { 0%, 100% { transform: rotate(-5deg); } 50% { transform: rotate(5deg) translateY(-4px); } }
  @keyframes smoke { 0% { opacity: 0.9; transform: translateY(4px); } 100% { opacity: 0; transform: translateY(-12px); } }
</style>
