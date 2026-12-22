<!-- Hearts in the air, and a letter from Glorp. -->
<script lang="ts">
  import { letterLines } from "$lib/seasons/days";
  import Burst from "../Burst.svelte";
  import Falling from "../Falling.svelte";
  import { HEART } from "../shapes";
  import Toy from "../Toy.svelte";
  import type { DayProps } from "../types";
  let { say }: DayProps = $props();

  const h = (x: number, y: number, s: number, c: string, r: number) => `<path transform='translate(${x} ${y}) rotate(${r}) scale(${s})' fill='${c}' d='${HEART}'/>`;
  const HEARTS = h(30, 40, 0.45, "#ff7eb0", -14) + h(120, 24, 0.3, "#ff4f8b", 10) + h(160, 110, 0.5, "#ffb0cf", 16) + h(70, 140, 0.36, "#ff4f8b", -8);

  let reads = $state(0);
  let open = $state(false);
  function read() {
    open = !open;
    if (open) say(letterLines[reads++ % letterLines.length]);
  }
</script>

<Falling sheet={HEARTS} tile={190} secs={14} up opacity={0.85} />
<Toy x={306} y={146} w={54} h={42} label="Read the letter" onclick={read}>
  <svg viewBox="0 0 54 42" class:open>
    <path d="M4 14 H50 V40 H4 Z" fill="#ffd3e4" stroke="#c25a8c" stroke-width="2.4" stroke-linejoin="round" />
    <g class="paper"><rect x="9" y="12" width="36" height="26" rx="2" fill="#fff" stroke="#d9a5bf" stroke-width="1.6" /><path d="M14 19 H34 M14 24 H40" stroke="#d9a5bf" stroke-width="2" stroke-linecap="round" /><path d={HEART} transform="translate(38 18) scale(0.22)" fill="#ff4f8b" /></g>
    <path d="M4 14 L27 30 L50 14 V40 H4 Z" fill="#ffc0d8" stroke="#c25a8c" stroke-width="2.4" stroke-linejoin="round" />
    {#if !open}<path d="M4 14 H50 L27 31 Z" fill="#ffd9e8" stroke="#c25a8c" stroke-width="2.4" stroke-linejoin="round" /><path d={HEART} transform="translate(27 27) scale(0.42)" fill="#ff4f8b" stroke="#a8265a" stroke-width="2" />{:else}<path d="M4 14 L27 -2 L50 14" fill="none" stroke="#c25a8c" stroke-width="2.4" stroke-linejoin="round" />{/if}
  </svg>
</Toy>
{#if open}<Burst x={333} y={156} shape="heart" count={8} />{/if}

<style>
  .paper { transition: transform 0.4s cubic-bezier(0.3, 1.5, 0.5, 1); }
  .open .paper { transform: translateY(-15px); }
</style>
