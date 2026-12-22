<!-- Clovers, and a pot of (chocolate) gold. -->
<script lang="ts">
  import { goldLines } from "$lib/seasons/days";
  import Burst from "../Burst.svelte";
  import Falling from "../Falling.svelte";
  import Toy from "../Toy.svelte";
  import type { DayProps } from "../types";
  let { say }: DayProps = $props();

  const clover = (x: number, y: number, s: number, r: number, n = 3) =>
    `<g transform='translate(${x} ${y}) rotate(${r}) scale(${s})'><path d='M0 0 q1 6 4 10' stroke='#1f7a43' stroke-width='2' fill='none'/>${Array.from({ length: n }, (_, i) => `<path transform='rotate(${(i * 360) / n})' fill='#3fb768' stroke='#1f7a43' stroke-width='1' d='M0 0 C-9 -4 -7 -13 0 -9 C7 -13 9 -4 0 0 Z'/>`).join("")}</g>`;
  const CLOVERS = clover(28, 34, 0.75, 20) + clover(120, 70, 0.6, 140) + clover(170, 20, 0.7, 250) + clover(66, 130, 0.85, 80, 4) + clover(150, 160, 0.65, 10);

  let grabs = $state(0);
  function grab() {
    say(goldLines[grabs % goldLines.length]);
    grabs += 1;
  }
</script>

<Falling sheet={CLOVERS} tile={200} secs={15} opacity={0.9} />
<Toy x={304} y={138} w={58} h={52} label="Grab some gold" onclick={grab}>
  <svg viewBox="0 0 58 52">
    {#each [[14, 13], [24, 9], [35, 9], [45, 13], [19, 16], [29, 14], [40, 16]] as [x, y] (x)}<circle cx={x} cy={y} r="7" fill="#ffd34f" stroke="#c7921a" stroke-width="2" />{/each}
    <path d="M7 20 C-1 38 8 49 29 49 C50 49 59 38 51 20 Z" fill="#3b4258" stroke="#1e2335" stroke-width="2.6" /><rect x="3" y="15" width="52" height="8" rx="4" fill="#4c546e" stroke="#1e2335" stroke-width="2.4" /><path d="M12 30 Q11 38 17 43" stroke="#7f89a8" stroke-width="3" fill="none" stroke-linecap="round" />
  </svg>
</Toy>
{#key grabs}{#if grabs > 0}<Burst x={333} y={150} shape="coin" count={11} />{/if}{/key}
