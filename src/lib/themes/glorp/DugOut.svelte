<!-- Buried Glorp gets free: the whole heap of leaves or snow flies apart. Remount it for each time. -->
<script lang="ts">
  import { LEAF } from "$lib/scenes/shapes";
  import { heapLeaves } from "./heap";
  import Wardrobe from "./Wardrobe.svelte";
  let { pile, leaves }: { pile: number; leaves: boolean } = $props();

  const flight = (x: number, i: number) => {
    const side = (x - 120) / 120;
    return `--dx:${side * 90 + ((i * 23) % 40) - 20}px; --dy:${-46 - ((i * 31) % 80) * (1.2 - Math.abs(side) * 0.5)}px; --turn:${((i * 97) % 500) - 250}deg; animation-delay:${(i % 5) * 0.02}s`;
  };
  const clumps = Array.from({ length: 24 }, (_, i) => ({ x: 14 + ((i * 89) % 212), y: 186 + ((i * 17) % 30), r: 6 + ((i * 5) % 9) }));
</script>

{#if leaves}
  {#each heapLeaves(pile) as l, i (i)}
    <g class="fly" style={flight(l.x, i)}><path class="leaf" d={LEAF} transform="translate({l.x} {l.y}) rotate({l.r}) scale(2.3)" style="fill:{l.c}" /></g>
  {/each}
{:else}
  <g class="sink"><Wardrobe layer="drift" {pile} /></g>
  {#each clumps as c, i (i)}<circle class="fly clump" cx={c.x} cy={c.y} r={c.r} style={flight(c.x, i)} />{/each}
{/if}

<style>
  .fly {
    transform-box: fill-box;
    transform-origin: center;
    animation: apart 1.05s both;
  }
  .leaf { stroke: #8f3f1f; stroke-width: 1.4; stroke-linejoin: round; }
  .clump { fill: #fff; stroke: #b3cdea; stroke-width: 2; }
  .sink { transform-origin: 120px 226px; animation: sink 0.4s ease-in both; }
  @keyframes apart {
    0% { transform: translate(0, 0); opacity: 1; animation-timing-function: cubic-bezier(0.15, 0.7, 0.5, 1); }
    45% { transform: translate(calc(var(--dx) * 0.7), var(--dy)) rotate(calc(var(--turn) * 0.6)); opacity: 1; animation-timing-function: ease-in; }
    75% { opacity: 1; }
    100% { transform: translate(var(--dx), 40px) rotate(var(--turn)); opacity: 0; }
  }
  @keyframes sink { to { transform: scale(1.1, 0); } }
</style>
