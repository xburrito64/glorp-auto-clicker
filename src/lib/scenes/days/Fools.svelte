<!-- A big red button. Don't press it. -->
<script lang="ts">
  import { flipLines, flippedBackLines } from "$lib/seasons/days";
  import Toy from "../Toy.svelte";
  import type { DayProps } from "../types";
  let { say, stunt }: DayProps = $props();

  let presses = 0;
  let down = $state(false);
  function press() {
    if (down) return;
    down = true;
    say(flipLines[presses++ % flipLines.length]);
    stunt("flip");
    setTimeout(() => {
      down = false;
      say(flippedBackLines[0]);
    }, 3000);
  }
</script>

<Toy x={300} y={134} w={62} h={56} label="Do not press" onclick={press}>
  <svg viewBox="0 0 62 56" class:down>
    <rect x="5" y="34" width="52" height="19" rx="5" fill="#ffd34f" stroke="#3a3326" stroke-width="2.6" /><path d="M10 52 L22 35 M24 52 L36 35 M38 52 L50 35" stroke="#3a3326" stroke-width="5" />
    <rect x="14" y="27" width="34" height="10" rx="4" fill="#59606f" stroke="#2a2e3a" stroke-width="2.4" />
    <g class="knob"><path d="M16 27 C16 10 46 10 46 27 Q31 33 16 27 Z" fill="#ff4545" stroke="#8f1b26" stroke-width="2.6" /><path d="M22 21 Q25 16 31 16" stroke="#ffb3a8" stroke-width="3" fill="none" stroke-linecap="round" /></g>
    <g transform="translate(31 4) rotate(-4)"><rect x="-27" y="-9" width="54" height="14" rx="3" fill="#fff" stroke="#3a3326" stroke-width="1.8" /><text text-anchor="middle" y="1.5" font-size="8.5">do not press</text></g>
  </svg>
</Toy>

<style>
  text { font-family: var(--font-display); font-weight: 700; fill: #d42c3a; }
  .knob { transition: transform 0.12s; }
  .down .knob { transform: translateY(6px); }
</style>
