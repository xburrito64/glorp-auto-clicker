<!-- Glorp's autumn: falling leaves, and a heap that rustles. -->
<script lang="ts">
  import { rustleLines } from "$lib/seasons/autumn";
  import Falling from "./Falling.svelte";
  import Moon from "./Moon.svelte";
  import { LEAF, LEAF_COLORS } from "./shapes";
  import Toy from "./Toy.svelte";
  import type { SceneProps } from "./types";
  import Ufo from "./Ufo.svelte";

  let { phase, day, say }: SceneProps = $props();

  const leaf = (x: number, y: number, r: number, s: number, c: number) => `<path transform='translate(${x} ${y}) rotate(${r}) scale(${s})' fill='${LEAF_COLORS[c]}' stroke='#8f3f1f' stroke-width='.8' d='${LEAF}'/>`;
  const FAR = leaf(24, 30, 30, 0.5, 0) + leaf(90, 74, 130, 0.45, 1) + leaf(140, 20, 250, 0.5, 2) + leaf(52, 124, 200, 0.5, 3);
  const NEAR = leaf(40, 44, 70, 0.85, 1) + leaf(150, 90, 200, 0.8, 2) + leaf(84, 170, 320, 0.9, 0) + leaf(196, 196, 20, 0.75, 3);

  const TREES = [[34, 152, 1.05, 1], [70, 150, 0.7, 0], [342, 148, 0.95, 3]];
  const HEAP = [[14, 38, 20, 0], [30, 40, 100, 1], [48, 41, 220, 2], [66, 38, 320, 3], [22, 28, 150, 2], [40, 27, 40, 3], [58, 28, 260, 0], [32, 18, 190, 1], [48, 17, 80, 4]];

  /** Someone lives in there: each rustle brings up the next one, and then they hide again. */
  let out = $state<number | null>(null);
  let next = 0;
  let hideTimer: ReturnType<typeof setTimeout> | undefined;
  function rustle() {
    clearTimeout(hideTimer);
    const who = next;
    next = (next + 1) % rustleLines.length;
    out = who;
    say(rustleLines[who]);
    hideTimer = setTimeout(() => (out = null), 3400);
  }
</script>

<svg class="land" viewBox="0 0 376 196" preserveAspectRatio="none" aria-hidden="true">
  {#if phase === "night"}<Moon x={318} y={54} {day} />{/if}
  <path fill="var(--scene-far)" d="M0 134 Q64 98 134 130 Q204 96 260 126 Q318 102 376 130 V196 H0 Z" />
  {#each TREES as [x, y, s, c] (x)}
    <g transform="translate({x} {y}) scale({s})">
      <path d="M-5 6 Q-2 -18 -9 -32 L0 -24 L9 -36 Q3 -16 6 6 Z" fill="#7d4d36" />
      <path style="fill:color-mix(in srgb, {LEAF_COLORS[c]} {phase === 'night' ? 55 : 100}%, var(--scene-tree))" class="crown" d="M-28 -34 C-38 -50 -26 -66 -14 -66 C-10 -82 16 -84 20 -68 C36 -64 38 -44 26 -36 C14 -26 -16 -24 -28 -34 Z" />
    </g>
  {/each}
  <path fill="var(--scene-mid)" d="M0 152 Q70 132 150 152 T376 146 V196 H0 Z" />
  <Ufo x={296} y={148} tilt={-12}>
    {#each [[-24, -10, 40, 0], [-11, -7, 120, 3], [21, -10, 200, 2], [4, -25, 80, 1]] as [x, y, r, c] (x)}<path d={LEAF} transform="translate({x} {y}) rotate({r}) scale(0.62)" style="fill:{LEAF_COLORS[c]}; stroke:#8f3f1f; stroke-width:1.4" />{/each}
  </Ufo>
  <path fill="var(--scene-ground)" stroke="var(--scene-line)" stroke-width="1.5" d="M-2 168 Q60 152 128 166 T262 160 Q320 146 378 164 V198 H-2 Z" />
  {#each [[112, 186, 30, 0], [136, 190, 210, 1], [250, 186, 80, 2], [276, 178, 300, 3], [352, 176, 150, 0], [230, 192, 10, 3], [306, 190, 120, 1]] as [x, y, r, c] (x)}
    <path d={LEAF} transform="translate({x} {y}) rotate({r}) scale(0.72 0.6)" style="fill:{LEAF_COLORS[c]}; stroke:#8f3f1f; stroke-width:1.2" />
  {/each}
</svg>

<Falling sheet={FAR} tile={160} secs={17} opacity={0.9} />
<Falling sheet={NEAR} tile={220} secs={13} front />

<Toy x={14} y={126} w={80} h={66} label="Rustle through the leaves" onclick={rustle}>
  <svg viewBox="0 -18 80 66">
    <g class="who" class:out={out !== null}>
      {#if out === 0}
        <path d="M14 30 L12 20 L18 19 L17 9 L25 12 L27 2 L34 8 L40 0 L45 8 L53 4 L54 13 L62 13 L60 22 L66 28 Z" fill="#8a6248" stroke="#5c3b28" stroke-width="2" stroke-linejoin="round" />
        <path d="M22 32 C20 18 30 12 40 12 C52 12 60 20 58 32 Z" fill="#ffdcb8" stroke="#5c3b28" stroke-width="2" /><circle cx="33" cy="22" r="2.6" fill="#2a1d18" /><circle cx="47" cy="22" r="2.6" fill="#2a1d18" /><circle cx="40" cy="27" r="3" fill="#2a1d18" /><circle cx="28" cy="27" r="3" fill="#ff9fa8" opacity=".7" /><circle cx="52" cy="27" r="3" fill="#ff9fa8" opacity=".7" />
      {:else if out === 1}
        <path d="M32 34 L34 14 H46 L48 34 Z" fill="#fff0da" stroke="#8c6a4c" stroke-width="2" /><path d="M18 16 C18 -6 62 -6 62 16 Q40 22 18 16 Z" fill="#e8483f" stroke="#99262c" stroke-width="2" /><circle cx="30" cy="8" r="3.4" fill="#fff" /><circle cx="43" cy="4" r="3" fill="#fff" /><circle cx="52" cy="11" r="3" fill="#fff" /><circle cx="37" cy="24" r="1.6" fill="#4a3324" /><circle cx="44" cy="24" r="1.6" fill="#4a3324" />
      {:else if out === 2}
        <path d="M40 36 V12" stroke="#7f8ca6" stroke-width="5" stroke-linecap="round" /><ellipse cx="40" cy="2" rx="9" ry="12" fill="#cdd6e6" stroke="#7f8ca6" stroke-width="2.4" /><path d="M36 -4 Q35 2 37 6" stroke="#fff" stroke-width="2.5" fill="none" stroke-linecap="round" />
      {/if}
    </g>
    <g class="heap" class:shake={out !== null}>
      <path d="M2 46 C6 28 22 10 40 10 C58 10 74 28 78 46 Z" fill="#c9672f" />
      {#each HEAP as [x, y, r, c] (r)}<path d={LEAF} transform="translate({x} {y}) rotate({r}) scale(1.05)" style="fill:{LEAF_COLORS[c]}; stroke:#8f3f1f; stroke-width:1.3" />{/each}
    </g>
  </svg>
</Toy>

<style>
  .land { position: absolute; inset: 0; width: 100%; height: 100%; }
  .crown { stroke: #7a3420; stroke-width: 2; }
  .who { transform: translateY(34px); transition: transform 0.35s cubic-bezier(0.3, 1.6, 0.5, 1); }
  .who.out { transform: translateY(-9px); }
  .heap { transform-origin: 40px 46px; }
  .heap.shake { animation: shake 0.45s ease-in-out; }
  @keyframes shake { 0%, 100% { transform: rotate(0); } 25% { transform: rotate(-4deg) scale(1.05, 0.95); } 60% { transform: rotate(4deg); } }
</style>
