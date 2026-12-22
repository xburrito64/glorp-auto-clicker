<!-- Glorp's summer: a beach, a ufo that floats, a ball that comes back. -->
<script lang="ts">
  import { ballLines } from "$lib/seasons/summer";
  import Moon from "./Moon.svelte";
  import Toy from "./Toy.svelte";
  import type { SceneProps } from "./types";
  import Ufo from "./Ufo.svelte";

  let { phase, day, say }: SceneProps = $props();

  // Hit the ball: it flies to Glorp and he heads it back. Hit it again soon to keep the rally going.
  const FLIGHT_MS = 950;
  const PATIENCE_MS = 1800;
  let flying = $state(false);
  let rally = $state(0);
  let dropTimer: ReturnType<typeof setTimeout> | undefined;
  function hit() {
    if (flying) return;
    clearTimeout(dropTimer);
    rally += 1;
    flying = true;
    const now = rally;
    setTimeout(() => {
      if (now === 1) say(ballLines.first);
      else if (now === 5) say(ballLines.five);
      else if (now === 10) say(ballLines.ten);
    }, FLIGHT_MS / 2);
    setTimeout(() => {
      flying = false;
      dropTimer = setTimeout(() => {
        if (rally > 2) say(ballLines.dropped);
        rally = 0;
      }, PATIENCE_MS);
    }, FLIGHT_MS);
  }

  const FLIES = [[60, 92, 5], [112, 70, 7], [268, 84, 6], [320, 104, 8], [30, 128, 6.5], [346, 74, 5.5]];
</script>

<svg class="land" viewBox="0 0 376 196" preserveAspectRatio="none" aria-hidden="true">
  {#if phase === "night"}
    <Moon x={322} y={52} {day} />
    <path d="M296 128 h40 M304 136 h26 M310 144 h12" stroke="#fff3c4" stroke-width="2.5" stroke-linecap="round" opacity="0.55" />
  {:else}
    <!-- the sun copied his shades -->
    <g transform="translate({phase === 'glow' ? '98 106' : '330 48'})">
      <circle r="31" class="sun-glow" /><circle r="21" class="sun" />
      <path d="M-14 -7 H-1 Q-2 3 -8 3 Q-14 2 -14 -7 Z M1 -7 H14 Q13 3 7 3 Q2 2 1 -7 Z M-2 -6 H2" fill="#22304f" stroke="#22304f" stroke-width="1.5" stroke-linejoin="round" /><path d="M-6 9 Q0 14 6 9" fill="none" stroke="#b9661c" stroke-width="2.2" stroke-linecap="round" />
    </g>
  {/if}
  <path fill="var(--scene-far)" d="M0 122 H376 V196 H0 Z" />
  <path d="M34 134 q8 -5 16 0 t16 0 M160 130 q8 -5 16 0 t16 0 M236 146 q8 -5 16 0 M100 146 q8 -5 16 0 t16 0" class="ripple" />
  <!-- palm tree -->
  <path d="M30 172 Q40 130 26 92" fill="none" stroke="#a9784e" stroke-width="9" stroke-linecap="round" /><path d="M35 156 l8 -2 M37 140 l7 -1 M36 124 l7 0 M33 108 l7 1" stroke="#7d5433" stroke-width="2" />
  <path class="palm" d="M26 92 C10 74 -8 78 -14 92 C0 86 12 88 26 92 C16 96 4 106 4 120 C14 106 20 100 26 92 C36 98 44 108 42 122 C36 104 32 98 26 92 C42 86 56 90 62 104 C62 84 44 76 26 92 C30 78 44 68 58 72 C44 62 28 72 26 92 C22 74 8 66 -4 68 C10 70 20 78 26 92 Z" />
  <circle cx="23" cy="96" r="4.5" fill="#7d5433" /><circle cx="31" cy="98" r="4.5" fill="#8f6340" />
</svg>

<div class="boat" aria-hidden="true"><svg viewBox="-46 -58 92 70">
  <path d="M10 -10 L16 -46" stroke="#fff" stroke-width="3" />
  <path d="M-14 -36 C-8 -58 36 -60 44 -30 Q34 -36 25 -33 Q15 -40 5 -36 Q-4 -41 -14 -36 Z" fill="#ff7d6b" stroke="#c44a42" stroke-width="2" stroke-linejoin="round" /><path d="M5 -36 C6 -48 12 -52 16 -53 C22 -50 26 -42 25 -33 Q15 -40 5 -36 Z" fill="#fff" />
  <Ufo x={0} y={2} /><path d="M-42 6 q7 -6 14 0 t14 0 t14 0 t14 0 t14 0 t14 0" class="foam" />
</svg></div>

<svg class="land" viewBox="0 0 376 196" preserveAspectRatio="none" aria-hidden="true">
  <path fill="var(--scene-mid)" d="M0 158 Q50 146 110 156 T230 154 T376 158 V196 H0 Z" />
  <path d="M0 160 Q50 148 110 158 T230 156 T376 160" class="foam" />
  <path fill="var(--scene-ground)" stroke="var(--scene-line)" stroke-width="1.5" d="M-2 170 Q60 158 130 168 T262 166 Q320 158 378 168 V198 H-2 Z" />
  <g fill="var(--scene-line)"><circle cx="90" cy="184" r="1.6" /><circle cx="252" cy="180" r="1.6" /><circle cx="352" cy="176" r="1.6" /><circle cx="24" cy="188" r="1.6" /><circle cx="290" cy="190" r="1.6" /></g>
  <path d="M262 186 l3 -7 l3 7 l7 0 l-5 4 l2 7 l-7 -4 l-6 4 l2 -7 l-6 -4 Z" fill="#ff9d7a" stroke="#d56a4a" stroke-width="1.5" stroke-linejoin="round" />
</svg>

<div class="ball-path" class:flying>
  <Toy x={0} y={0} w={38} h={38} label="Play ball" onclick={hit}>
    <svg viewBox="-20 -20 40 40" class="ball">
      <circle r="17" fill="#fff" /><path d="M0 -17 A17 17 0 0 1 14.7 -8.5 Q4 -8 0 0 Q-3 -8 0 -17 Z" fill="#ff6f7d" /><path d="M14.7 8.5 A17 17 0 0 1 0 17 Q-5 8 0 0 Q6 6 14.7 8.5 Z" fill="#ffd34f" /><path d="M-14.7 8.5 A17 17 0 0 1 -14.7 -8.5 Q-8 -2 0 0 Q-8 4 -14.7 8.5 Z" fill="#5bb8ff" /><circle r="17" fill="none" stroke="#4d6b85" stroke-width="2.2" /><circle r="3" fill="#fff" stroke="#4d6b85" stroke-width="1.5" />
    </svg>
  </Toy>
</div>
{#if rally > 1}{#key rally}<span class="rally">{rally}</span>{/key}{/if}

{#if phase !== "day"}
  {#each FLIES as [x, y, secs], i (i)}<span class="fly" style="left:{x}px; top:{y}px; animation-duration:{secs}s; animation-delay:{-i * 1.3}s"></span>{/each}
{/if}

<style>
  .land { position: absolute; inset: 0; width: 100%; height: 100%; }
  .sun { fill: #ffd84f; stroke: #f5a93a; stroke-width: 2; }
  .sun-glow { fill: #fff2ae; opacity: 0.55; }
  .palm { fill: var(--scene-tree); stroke: color-mix(in srgb, var(--scene-tree) 65%, #103a2a); stroke-width: 1.5; stroke-linejoin: round; }
  .ripple, .foam { fill: none; stroke: #fff; stroke-linecap: round; }
  .ripple { stroke-width: 2; opacity: 0.45; }
  .foam { stroke-width: 3; opacity: 0.85; }
  .boat { position: absolute; left: 262px; top: 84px; width: 92px; height: 70px; animation: float 5s ease-in-out infinite; will-change: transform; pointer-events: none; }
  .boat svg { width: 100%; height: 100%; overflow: visible; }
  .ball-path { position: absolute; left: 62px; top: 152px; width: 38px; height: 38px; z-index: 2; }
  .ball-path :global(button) { width: 38px; height: 38px; }
  .flying { animation: over 0.95s linear; }
  .flying .ball { animation: hop 0.95s linear; }
  .rally { position: absolute; left: 74px; top: 118px; font-family: var(--font-display); font-weight: 700; font-size: 24px; color: #fff; text-shadow: 0 2px 6px rgb(0 0 0 / 0.35); animation: count 0.95s ease-out forwards; pointer-events: none; }
  .fly { position: absolute; width: 5px; height: 5px; border-radius: 50%; background: #f6ff9a; box-shadow: 0 0 8px 3px rgb(240 255 120 / 0.6); animation: fly ease-in-out infinite; will-change: transform, opacity; pointer-events: none; }
  @keyframes float { 0%, 100% { transform: translateY(0) rotate(-3deg); } 50% { transform: translateY(4px) rotate(3deg); } }
  @keyframes over { 0%, 100% { transform: translateX(0); } 50% { transform: translateX(76px); } }
  @keyframes hop {
    0%, 100% { transform: translateY(0) rotate(0); animation-timing-function: ease-out; }
    28% { transform: translateY(-88px) rotate(200deg); animation-timing-function: ease-in; }
    50% { transform: translateY(-66px) rotate(360deg); animation-timing-function: ease-out; }
    68% { transform: translateY(-96px) rotate(180deg); animation-timing-function: ease-in; }
  }
  @keyframes count { 0% { transform: scale(0.4); opacity: 0; } 25% { transform: scale(1.2); opacity: 1; } 100% { transform: translateY(-14px); opacity: 0; } }
  @keyframes fly { 0%, 100% { transform: translate(0, 0); opacity: 0; } 25% { transform: translate(14px, -12px); opacity: 1; } 50% { transform: translate(26px, 4px); opacity: 0.2; } 75% { transform: translate(8px, 12px); opacity: 1; } }
</style>
