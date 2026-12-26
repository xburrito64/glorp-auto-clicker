<!-- Glorp's winter: falling snow, his parked ufo, and a pile of snow that wants to be a snowman. -->
<script lang="ts">
  import { keep, recall } from "$lib/keep";
  import { snowmanLines } from "$lib/seasons/winter";
  import Moon from "./Moon.svelte";
  import SnowBoom from "./SnowBoom.svelte";
  import type { SceneProps } from "./types";

  let { phase, day, say, onsplat }: SceneProps & { /** Some of the snow hits Glorp. */ onsplat: () => void } = $props();

  const pine = (x: number, y: number, h: number) => {
    const w = h * 0.36;
    return `M${x} ${y - h} L${x + w * 0.55} ${y - h * 0.58} H${x + w * 0.3} L${x + w * 0.8} ${y - h * 0.28} H${x + w * 0.45} L${x + w} ${y} H${x - w} L${x - w * 0.45} ${y - h * 0.28} H${x - w * 0.8} L${x - w * 0.3} ${y - h * 0.58} H${x - w * 0.55} Z`;
  };
  const pineSnow = (x: number, y: number, h: number) =>
    `M${x} ${y - h} L${x + h * 0.13} ${y - h * 0.72} Q${x + h * 0.05} ${y - h * 0.66} ${x} ${y - h * 0.73} Q${x - h * 0.06} ${y - h * 0.65} ${x - h * 0.13} ${y - h * 0.72} Z`;
  const PINES = [
    [26, 146, 62], [56, 150, 44], [346, 144, 56], [322, 147, 36],
  ];

  /** 0 = just a heap, 3 = finished. One more click: he swells, wobbles and bursts. */
  const SWELL_MS = 480;
  const SPLAT_MS = 420;
  let step = $state(recall("snowman", 0));
  $effect(() => keep("snowman", step));
  let swelling = $state(false);
  let booms = $state(0);
  function build() {
    if (swelling) return;
    if (step < 3) {
      say(snowmanLines[step]);
      step += 1;
      return;
    }
    swelling = true;
    setTimeout(() => {
      swelling = false;
      booms += 1;
      step = 0;
      say(snowmanLines[3]);
      setTimeout(onsplat, SPLAT_MS);
    }, SWELL_MS);
  }
</script>

<svg class="land" viewBox="0 0 376 196" preserveAspectRatio="none" aria-hidden="true">
  {#if phase === "night"}
    <Moon x={336} y={58} {day} />
  {/if}
  <path class="far" d="M0 140 Q50 104 112 132 Q170 92 236 128 Q300 100 376 134 V196 H0 Z" />
  {#each PINES as [x, y, h], i (i)}
    <path class="tree" d={pine(x, y, h)} />
    <path class="tree-snow" d={pineSnow(x, y, h)} />
  {/each}
  <path class="mid" d="M0 152 Q70 130 150 152 T376 146 V196 H0 Z" />

  <!-- the ufo he came with, snowed in -->
  <g transform="translate(300 146) rotate(-13)">
    <path class="dome" d="M-16 -8 C-16 -30 16 -30 16 -8 Z" />
    <path class="dome-shine" d="M-9 -13 C-8 -20 -4 -23 0 -23.5" />
    <ellipse class="saucer" cx="0" cy="-3" rx="36" ry="10" />
    <path class="saucer-snow" d="M-31 -8 Q-22 -13 -14 -11 Q0 -6 15 -11 Q24 -13 31 -8 Q22 -4 16 -6 Q8 -1 0 -5 Q-9 -1 -16 -6 Q-24 -4 -31 -8 Z" />
    <circle class="light" cx="-22" cy="0" r="2.6" /><circle class="light" cx="-8" cy="3" r="2.6" />
    <circle class="light" cx="8" cy="3" r="2.6" /><circle class="light" cx="22" cy="0" r="2.6" />
  </g>
  <path class="ground" d="M0 168 Q60 152 128 166 T262 160 Q320 146 376 164 V196 H0 Z" />
</svg>

<div class="snow far-snow"></div>
<div class="snow mid-snow"></div>

<button type="button" class="snowman" onclick={build} aria-label="Build a snow-glorp">
  {#key step}
    <svg viewBox="0 0 80 96" class:built={step > 0 && !swelling} class:swelling class:settling={step === 0 && booms > 0}>
      {#if step === 0}
        <path class="ball" d="M10 90 Q18 72 34 78 Q44 66 56 78 Q68 78 72 90 Z" />
      {:else}
        <path class="ball" d="M12 78 C12 58 24 50 40 50 C56 50 68 58 68 78 C68 90 56 92 40 92 C24 92 12 90 12 78 Z" />
        {#if step > 1}
          <path class="ball" d="M22 40 L21 17 L33 25 Q40 23 47 25 L59 17 L58 40 C58 52 50 57 40 57 C30 57 22 52 22 40 Z" />
        {/if}
        {#if step > 2}
          <path class="twig" d="M40 24 Q38 14 44 7" /><circle class="berry" cx="45" cy="6" r="4" />
          <circle class="coal" cx="32" cy="38" r="3" /><circle class="coal" cx="48" cy="38" r="3" />
          <path class="smile" d="M34 45 Q37 49 40 45.5 Q43 49 46 45" />
          <path class="twig" d="M14 68 L3 58 M5 60 L2 64 M66 68 L77 58 M75 60 L78 64" />
          <path class="mini-scarf" d="M25 55 Q40 63 55 55" />
          <circle class="coal" cx="40" cy="71" r="2.4" /><circle class="coal" cx="40" cy="80" r="2.4" />
        {/if}
      {/if}
    </svg>
  {/key}
  {#key booms}{#if booms > 0}<SnowBoom />{/if}{/key}
</button>
{#key booms}{#if booms > 0}<span class="splat" style="--ms:{SPLAT_MS}ms"><i></i></span>{/if}{/key}

<style>
  .land {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
  }
  .far { fill: var(--scene-far); }
  .mid { fill: var(--scene-mid); }
  .ground { fill: var(--scene-ground); stroke: var(--scene-line); stroke-width: 1.5; }
  .tree { fill: var(--scene-tree); }
  .tree-snow { fill: var(--scene-ground); }
  .dome { fill: var(--scene-window); stroke: var(--scene-tree); stroke-width: 2; opacity: 0.95; }
  .dome-shine { fill: none; stroke: #fff; stroke-width: 2.5; stroke-linecap: round; }
  .saucer { fill: #a99be8; stroke: #6656ab; stroke-width: 2; }
  .saucer-snow { fill: var(--scene-ground); }
  .light { fill: var(--glorp-orb); }

  /* Whole sheets of snow, each moved as one piece: dozens of flakes for the price of two. */
  .snow {
    position: absolute;
    left: -20px;
    right: -20px;
    top: calc(var(--tile) * -1);
    bottom: 0;
    background-size: var(--tile) var(--tile);
    animation: snow var(--fall) linear infinite;
    will-change: transform;
    pointer-events: none;
  }
  .far-snow {
    --tile: 150px;
    --fall: 15s;
    opacity: 0.8;
    background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 150 150'%3E%3Cg fill='%23fff'%3E%3Ccircle cx='12' cy='20' r='1.6'/%3E%3Ccircle cx='48' cy='62' r='1.3'/%3E%3Ccircle cx='84' cy='14' r='1.8'/%3E%3Ccircle cx='121' cy='48' r='1.4'/%3E%3Ccircle cx='30' cy='104' r='1.7'/%3E%3Ccircle cx='72' cy='128' r='1.3'/%3E%3Ccircle cx='104' cy='94' r='1.6'/%3E%3Ccircle cx='140' cy='120' r='1.8'/%3E%3C/g%3E%3C/svg%3E");
  }
  .mid-snow {
    z-index: 1; /* these fall in front of Glorp */
    --tile: 210px;
    --fall: 11s;
    background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 210 210'%3E%3Cg fill='%23fff'%3E%3Ccircle cx='24' cy='40' r='2.8'/%3E%3Ccircle cx='92' cy='18' r='2.2'/%3E%3Ccircle cx='160' cy='66' r='3'/%3E%3Ccircle cx='58' cy='112' r='2.4'/%3E%3Ccircle cx='128' cy='138' r='2.7'/%3E%3Ccircle cx='190' cy='172' r='2.2'/%3E%3Ccircle cx='36' cy='186' r='3'/%3E%3C/g%3E%3C/svg%3E");
  }

  .snowman {
    all: unset;
    position: absolute;
    left: 18px;
    bottom: 4px;
    width: 66px;
    height: 79px;
    cursor: pointer;
    z-index: 1;
  }
  .snowman svg {
    width: 100%;
    height: 100%;
    overflow: visible;
    transform-origin: 50% 95%;
  }
  .snowman svg.built { animation: plop 0.45s cubic-bezier(0.3, 1.7, 0.5, 1); }
  .snowman svg.swelling { animation: swell 0.48s ease-in both; }
  /* What's left piles up again while the bits come down. */
  .snowman svg.settling { animation: settle 0.5s 0.35s cubic-bezier(0.3, 1.5, 0.5, 1) both; }
  /* One snowball goes the whole way to Glorp's head. */
  .splat { position: absolute; left: 51px; top: 130px; z-index: 2; pointer-events: none; animation: over var(--ms) linear both; }
  .splat i { display: block; width: 24px; height: 24px; margin: -12px; border-radius: 50%; background: #fff; border: 2px solid #a9c6e6; box-sizing: border-box; animation: arc var(--ms) both; }
  .snowman:hover svg { filter: brightness(1.03); }
  .snowman:focus-visible { outline: 3px dashed var(--primary); border-radius: 16px; }
  .ball { fill: #fff; stroke: #a9c6e6; stroke-width: 2.5; stroke-linejoin: round; }
  .coal { fill: #2a3550; }
  .smile { fill: none; stroke: #2a3550; stroke-width: 2.2; stroke-linecap: round; }
  .twig { fill: none; stroke: #8a6046; stroke-width: 2.6; stroke-linecap: round; }
  .berry { fill: #ff5f7a; }
  .mini-scarf { fill: none; stroke: #6fd65a; stroke-width: 6; stroke-linecap: round; }

  @keyframes snow {
    0% { transform: translate(0, 0); }
    25% { transform: translate(10px, calc(var(--tile) * 0.25)); }
    50% { transform: translate(0, calc(var(--tile) * 0.5)); }
    75% { transform: translate(-10px, calc(var(--tile) * 0.75)); }
    100% { transform: translate(0, var(--tile)); }
  }
  @keyframes swell {
    0% { transform: scale(1); }
    20% { transform: scale(1.1, 0.94) rotate(-4deg); }
    40% { transform: scale(0.98, 1.08) rotate(5deg); }
    60% { transform: scale(1.16, 1.02) rotate(-6deg); }
    80% { transform: scale(1.1, 1.16) rotate(6deg); }
    100% { transform: scale(1.3, 1.22) rotate(0); }
  }
  @keyframes settle { 0% { transform: scale(0.7, 0); } 100% { transform: scale(1); } }
  @keyframes over { to { transform: translateX(137px); } }
  @keyframes arc {
    0% { transform: translateY(0) scale(0.4); animation-timing-function: ease-out; }
    55% { transform: translateY(-86px) scale(1.1); animation-timing-function: ease-in; }
    99% { transform: translateY(-60px) scale(1); opacity: 1; }
    100% { transform: translateY(-60px) scale(1.5); opacity: 0; }
  }
  @keyframes plop {
    0% { transform: scale(1.25, 0.6); }
    100% { transform: scale(1, 1); }
  }
  @media (prefers-reduced-motion: reduce) {
    .snow { animation: none; }
  }
</style>
