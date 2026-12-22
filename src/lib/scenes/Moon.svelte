<!-- The moon joins in on special days. Drawn around 0,0, radius about 18. -->
<script lang="ts">
  import type { SpecialDay } from "$lib/seasons/calendar";
  import { HEART } from "./shapes";
  let { x, y, day }: { x: number; y: number; day: SpecialDay["id"] | null } = $props();
</script>

<g transform="translate({x} {y})">
  <path fill={day === "halloween" ? "#ffb347" : "#fff3c4"} d="M-1 -18 A18 18 0 1 0 17 8 A14.5 14.5 0 0 1 -1 -18 Z" />
  {#if day}
    <g class="face"><path d="M-10 0 Q-8 -3 -6 0" /><path d="M-9 7 Q-6 10 -2 9" /></g>
  {/if}
  <g transform="translate(-7 -14) rotate(-24)" stroke-width="1.6" stroke-linejoin="round">
    {#if day === "christmas"}
      <path fill="#ee4b5a" stroke="#a32640" d="M-9 0 C-8 -12 1 -18 13 -11 C7 -10 8 -6 9 0 Z" /><circle cx="13" cy="-9" r="3.6" fill="#fff" /><path d="M-9 1 H9" stroke="#fff" stroke-width="5.5" stroke-linecap="round" />
    {:else if day === "newyear"}
      <path fill="#9a7bff" stroke="#5a3fc0" d="M-8 1 L0 -17 L8 1 Z" /><circle cy="-17" r="3" fill="#ffd84f" /><path d="M-5 -5 H5" stroke="#ff7eb6" stroke-width="3" />
    {:else if day === "halloween"}
      <path fill="#5c4290" stroke="#2c1c4c" d="M-8 1 L2 -18 L8 1 Z" /><path d="M-13 1 H13" stroke="#2c1c4c" stroke-width="4" stroke-linecap="round" />
    {:else if day === "birthday"}
      <path fill="#ffd34f" stroke="#b97f16" d="M-9 2 V-9 L-4 -4 L0 -11 L4 -4 L9 -9 V2 Z" />
    {:else if day === "patrick"}
      <path fill="#2fa45c" stroke="#14613a" d="M-7 0 L-6 -13 H6 L7 0 Z" /><path d="M-12 1 H12" stroke="#14613a" stroke-width="4" stroke-linecap="round" />
    {:else if day === "easter"}
      <path fill="#fff" stroke="#c9a3b8" d="M-6 0 C-10 -8 -8 -17 -4 -16 C0 -14 -1 -5 -1 0 Z M1 0 C1 -8 4 -17 8 -15 C11 -12 8 -5 6 0 Z" />
    {:else if day === "valentine"}
      <path fill="#ff4f8b" transform="translate(0 -4) scale(0.45)" d={HEART} />
    {/if}
  </g>
</g>

<style>
  .face path {
    fill: none;
    stroke: #b08a3c;
    stroke-width: 1.8;
    stroke-linecap: round;
  }
</style>
