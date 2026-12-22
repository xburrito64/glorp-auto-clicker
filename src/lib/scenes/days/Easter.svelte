<!-- Five eggs, not very well hidden, and a basket to put them in. -->
<script lang="ts">
  import { eggLines } from "$lib/seasons/days";
  import Burst from "../Burst.svelte";
  import Toy from "../Toy.svelte";
  import type { DayProps } from "../types";
  let { say }: DayProps = $props();

  const EGGS = [
    { x: 116, y: 128, turn: -14, a: "#ff9cc4", b: "#fff3a8" },
    { x: 262, y: 118, turn: 18, a: "#8fd0ff", b: "#ffffff" },
    { x: -5, y: 74, turn: 40, a: "#c6a4ff", b: "#ffe27a" },
    { x: 354, y: 22, turn: -160, a: "#ffd34f", b: "#ff7eb6" },
    { x: 226, y: 172, turn: 80, a: "#8fe6a0", b: "#ff9d6b" },
  ];
  let found = $state<number[]>([]);
  function find(i: number) {
    found.push(i);
    say(eggLines[found.length - 1]);
  }
</script>

{#snippet egg(a: string, b: string)}
  <path d="M10 1 C16 1 19 10 19 15 C19 21 15 24 10 24 C5 24 1 21 1 15 C1 10 4 1 10 1 Z" fill={a} stroke="#7d5a78" stroke-width="1.6" />
  <path d="M2 11.5 L6 8.5 L10 11.5 L14 8.5 L18 11.5" fill="none" stroke={b} stroke-width="2.6" stroke-linejoin="round" /><circle cx="6" cy="17.5" r="1.8" fill={b} /><circle cx="10" cy="19.5" r="1.8" fill={b} /><circle cx="14" cy="17.5" r="1.8" fill={b} />
{/snippet}

{#each EGGS as e, i (i)}
  {#if !found.includes(i)}
    <Toy x={e.x} y={e.y} w={20} h={25} label="An Easter egg" onclick={() => find(i)}><svg viewBox="0 0 20 25"><g transform="rotate({e.turn} 10 12.5)">{@render egg(e.a, e.b)}</g></svg></Toy>
  {/if}
{/each}

<div class="basket" aria-hidden="true">
  <svg viewBox="0 0 64 60">
    <path d="M8 34 C8 0 56 0 56 34" fill="none" stroke="#a9743f" stroke-width="5" />
    {#each found as f, i (f)}<g class="in"><g transform="translate({6 + i * 8.5} {14 + (i % 2) * 5}) rotate({(i - 2) * 9} 10 12)">{@render egg(EGGS[f].a, EGGS[f].b)}</g></g>{/each}
    <path d="M4 34 H60 L54 56 Q32 61 10 56 Z" fill="#dba665" stroke="#8b5c2c" stroke-width="2.6" stroke-linejoin="round" /><path d="M7 41 H57 M9 48 H55 M18 35 L21 57 M32 35 V58 M46 35 L43 57" stroke="#b27c41" stroke-width="2.4" /><path d="M2 35 q5 -7 10 0 q5 -8 10 0 q5 -7 10 0 q5 -8 10 0 q5 -7 10 0 q5 -6 9 0" fill="#7ed069" stroke="#3f9a4a" stroke-width="1.6" />
  </svg>
</div>
{#if found.length === 5}<Burst x={332} y={158} count={18} /><Burst x={332} y={158} shape="star" count={7} />{/if}

<style>
  .basket { position: absolute; right: 12px; bottom: 5px; width: 58px; height: 54px; pointer-events: none; z-index: 1; }
  .basket svg { width: 100%; height: 100%; overflow: visible; }
  .in { animation: drop 0.4s cubic-bezier(0.3, 1.5, 0.5, 1); }
  @keyframes drop { from { transform: translateY(-40px); opacity: 0; } }
</style>
