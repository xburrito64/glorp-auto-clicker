<!-- Bats, and a pumpkin with somebody in it. -->
<script lang="ts">
  import { ghostLines } from "$lib/seasons/days";
  import Toy from "../Toy.svelte";
  import type { DayProps } from "../types";
  let { say }: DayProps = $props();

  let boos = $state(0);
  let haunted = $state(false);
  function knock() {
    if (haunted) return;
    haunted = true;
    say(ghostLines[boos % ghostLines.length]);
    boos += 1;
    setTimeout(() => (haunted = false), 2600);
  }
  const BATS = [[60, 34, 9, 1], [250, 26, 12, -1], [330, 92, 10, 1]];
</script>

{#each BATS as [x, y, secs, dir] (x)}
  <div class="bat" style="left:{(x / 376) * 100}%; top:{y}px; animation-duration:{secs}s; --dir:{dir}" aria-hidden="true">
    <svg viewBox="-20 -12 40 24"><path d="M0 -3 L-3 -8 L-4 -3 C-9 -10 -15 -9 -19 -6 C-15 -4 -15 0 -15 3 C-12 0 -10 1 -9 5 C-6 2 -3 3 0 8 C3 3 6 2 9 5 C10 1 12 0 15 3 C15 0 15 -4 19 -6 C15 -9 9 -10 4 -3 L3 -8 Z" fill="#3a2a5c" stroke="#8f77c9" stroke-width="1" /><circle cx="-1.8" cy="-0.5" r="1" fill="#ffe27a" /><circle cx="1.8" cy="-0.5" r="1" fill="#ffe27a" /></svg>
  </div>
{/each}

{#if haunted}
  <div class="ghost" aria-hidden="true"><svg viewBox="0 0 40 48"><path d="M4 44 V20 C4 6 12 2 20 2 C28 2 36 6 36 20 V44 L31 39 L25.5 45 L20 39 L14.5 45 L9 39 Z" fill="#fff" stroke="#a9b2d6" stroke-width="2.2" stroke-linejoin="round" /><circle cx="14" cy="18" r="3.2" fill="#2a2544" /><circle cx="26" cy="18" r="3.2" fill="#2a2544" /><ellipse cx="20" cy="26" rx="3.6" ry="5" fill="#2a2544" /><circle cx="9.5" cy="24" r="2.4" fill="#ffb3cb" /><circle cx="30.5" cy="24" r="2.4" fill="#ffb3cb" /></svg></div>
{/if}
<Toy x={300} y={138} w={62} h={52} label="Knock on the pumpkin" onclick={knock}>
  <svg viewBox="0 0 62 52">
    <path d="M29 12 Q28 4 35 2" stroke="#4f8a3f" stroke-width="5.5" fill="none" stroke-linecap="round" />
    <path d="M31 12 C38 6 60 10 59 31 C59 46 46 50 31 49 C16 50 3 46 3 31 C2 10 24 6 31 12 Z" fill="#ff9a3d" stroke="#a9501b" stroke-width="2.6" /><path d="M20 12 C12 20 12 40 20 48 M42 12 C50 20 50 40 42 48" stroke="#d9701f" stroke-width="2.2" fill="none" />
    <!-- carved to look like somebody we know -->
    <g class="cut" class:haunted><path d="M15 24 L20 17 L26 25 Z M36 25 L42 17 L47 24 Z" /><path d="M18 34 Q24 42 31 36 Q38 42 44 34 Q38 47 31 41 Q24 47 18 34 Z" /></g>
  </svg>
</Toy>

<style>
  .bat { position: absolute; width: 38px; height: 23px; margin-left: -19px; animation: flap ease-in-out infinite; will-change: transform; pointer-events: none; }
  .bat svg { width: 100%; height: 100%; }
  .cut { fill: #ffe27a; stroke: #a9501b; stroke-width: 1.6; stroke-linejoin: round; }
  .cut.haunted { fill: #fffbd0; filter: drop-shadow(0 0 5px #ffe27a); }
  .ghost { position: absolute; right: 26px; bottom: 34px; width: 40px; height: 48px; animation: boo 2.6s ease-in-out both; pointer-events: none; }
  .ghost svg { width: 100%; height: 100%; overflow: visible; }
  @keyframes flap {
    0%, 100% { transform: translate(0, 0) scale(1); }
    25% { transform: translate(calc(var(--dir) * 26px), -8px) scale(0.86, 1.1) rotate(8deg); }
    50% { transform: translate(calc(var(--dir) * 40px), 8px) scale(1.05, 0.9); }
    75% { transform: translate(calc(var(--dir) * 14px), 12px) scale(0.86, 1.1) rotate(-8deg); }
  }
  @keyframes boo { 0% { transform: translateY(44px) scale(0.5); opacity: 0; } 18%, 65% { transform: translateY(-14px) scale(1.15); opacity: 0.95; } 100% { transform: translateY(-80px) scale(1); opacity: 0; } }
</style>
