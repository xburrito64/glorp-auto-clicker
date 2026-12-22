<!-- What can come out of a Christmas present, drawn in 40x40. -->
<script lang="ts">
  import type { Gift } from "$lib/seasons/winter";
  import { HEART, STAR } from "../shapes";
  let { id }: { id: Gift | "hug" } = $props();
</script>

<svg viewBox="0 0 40 40" aria-hidden="true">
  {#if id === "slime"}
    <path d="M4 36 C2 20 10 10 20 10 C30 10 38 20 36 36 Q28 40 20 37 Q12 40 4 36 Z" fill="#8fe866" stroke="#2a7f3c" stroke-width="2.4" stroke-linejoin="round" />
    <path d="M20 10 Q19 5 23 3" fill="none" stroke="#2a7f3c" stroke-width="2.2" stroke-linecap="round" /><circle cx="24" cy="3" r="3" fill="#ff8fb1" stroke="#2a7f3c" stroke-width="1.4" />
    <circle cx="14" cy="23" r="3.6" fill="#1d2433" /><circle cx="26" cy="23" r="3.6" fill="#1d2433" /><circle cx="12.8" cy="21.6" r="1.3" fill="#fff" /><circle cx="24.8" cy="21.6" r="1.3" fill="#fff" /><path d="M17.5 28 Q20 30.5 22.5 28" fill="none" stroke="#1d2433" stroke-width="1.8" stroke-linecap="round" /><ellipse cx="9.5" cy="28" rx="2.5" ry="1.5" fill="#ff8fb1" /><ellipse cx="30.5" cy="28" rx="2.5" ry="1.5" fill="#ff8fb1" />
  {:else if id === "nose"}
    <circle cx="20" cy="20" r="15" fill="#ff6a6a" opacity="0.35" /><circle cx="20" cy="20" r="10" fill="#ff3f55" stroke="#a32640" stroke-width="2.4" /><circle cx="16" cy="16" r="3" fill="#fff" />
  {:else if id === "mouse"}
    <path d="M20 12 C20 2 34 10 36 2" fill="none" stroke="#5c6680" stroke-width="2.4" stroke-linecap="round" />
    <path d="M7 24 C7 14 13 11 20 11 C27 11 33 14 33 24 C33 33 28 38 20 38 C12 38 7 33 7 24 Z" fill="#fff" stroke="#5c6680" stroke-width="2.4" /><path class="button" d="M8.5 23 C8.5 15 13 12.5 19 12.3 V23 Z" fill="#ffd9e6" /><path d="M7.5 23 H32.5 M20 12 V23" stroke="#5c6680" stroke-width="1.8" />
    <circle cx="15" cy="29" r="1.7" fill="#1d2433" /><circle cx="25" cy="29" r="1.7" fill="#1d2433" /><path d="M18 32 Q20 34 22 32" fill="none" stroke="#1d2433" stroke-width="1.6" stroke-linecap="round" />
  {:else if id === "box"}
    <path d="M6 14 L2 6 L18 11 Z M34 14 L38 6 L22 11 Z" fill="#c48a52" stroke="#94622f" stroke-width="2" stroke-linejoin="round" /><path d="M5 13 H35 L33 36 H7 Z" fill="#dba36b" stroke="#94622f" stroke-width="2.4" stroke-linejoin="round" /><path d="M17 13 H23 V22 H17 Z" fill="#f3dcb4" />
  {:else if id === "star"}
    <path d={STAR} transform="translate(20 21) scale(1.15)" fill="#ffe27a" stroke="#d99a2b" stroke-width="2" stroke-linejoin="round" /><circle cx="16.5" cy="20" r="1.7" fill="#6b4a14" /><circle cx="23.5" cy="20" r="1.7" fill="#6b4a14" /><path d="M18 24 Q20 26 22 24" fill="none" stroke="#6b4a14" stroke-width="1.5" stroke-linecap="round" />
  {:else if id === "socks"}
    {#each [[0, 0], [17, 3]] as [x, y] (x)}<g transform="translate({x} {y})"><path d="M5 5 H15 V20 C20 22 21 31 14 31 H8 C3 31 5 24 5 20 Z" fill="#6cbcff" stroke="#2f6aa6" stroke-width="2" stroke-linejoin="round" /><path d="M5 12 H15 M5 17 H15" stroke="#fff" stroke-width="2.4" /><rect x="3.5" y="2" width="13" height="6" rx="2.5" fill="#fff" stroke="#2f6aa6" stroke-width="1.6" /></g>{/each}
  {:else if id === "cane"}
    <path d="M15 38 V14 C15 2 31 2 31 14" fill="none" stroke="#a32640" stroke-width="9" stroke-linecap="round" /><path d="M15 38 V14 C15 2 31 2 31 14" fill="none" stroke="#fff" stroke-width="6" stroke-linecap="round" /><path d="M15 38 V14 C15 2 31 2 31 14" fill="none" stroke="#f0455a" stroke-width="6" stroke-dasharray="5 6" />
  {:else}
    <path d={HEART} transform="translate(20 18)" fill="#ff4f8b" stroke="#a8265a" stroke-width="2" />
  {/if}
</svg>

<style>
  svg { width: 100%; height: 100%; display: block; overflow: visible; }
</style>
