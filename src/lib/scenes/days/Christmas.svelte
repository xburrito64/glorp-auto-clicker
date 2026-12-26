<!-- String lights that follow the clicks, and a new present every day. What's inside stays. -->
<script lang="ts">
  import { GIFTS, giftLines, type Gift } from "$lib/seasons/winter";
  import Burst from "../Burst.svelte";
  import Toy from "../Toy.svelte";
  import type { DayProps } from "../types";
  import GiftItem from "./GiftItem.svelte";

  let { season, lit, clicking, say, gifts, giftsWaiting, onunpack }: DayProps = $props();

  const COLORS = ["#ff5f7a", "#ffd34f", "#6fdc6a", "#6cbcff"];
  const BULBS = Array.from({ length: 11 }, (_, i) => {
    const x = 14 + i * 34.8;
    const sag = (x % 125.3) / 125.3;
    return { x, y: 3 + 44 * sag * (1 - sag), color: COLORS[i % 4], tilt: (0.5 - sag) * 40 };
  });

  /** Where each thing goes: center and size. The nose and the box go to Glorp, who then wears them. */
  const PLACES = $derived<Record<Gift | "hug", { x: number; y: number; s: number }>>({
    slime: { x: 286, y: 176, s: 30 },
    mouse: { x: 256, y: 183, s: 24 },
    cane: { x: 108, y: 164, s: 40 },
    socks: { x: 62, y: 38, s: 28 },
    // Up on the treetop, if there is a tree.
    star: season === "winter" ? { x: 26, y: 79, s: 24 } : { x: 312, y: 38, s: 24 },
    nose: { x: 188, y: 132, s: 18 },
    box: { x: 188, y: 172, s: 70 },
    hug: { x: 188, y: 130, s: 40 },
  });
  const FROM = { x: 334, y: 160 };

  let flying = $state<Gift | "hug" | null>(null);
  /** Its own thing, so the confetti can come down after the present has landed. */
  let bang = $state<{ hug: boolean } | null>(null);
  function open() {
    if (flying) return;
    if (giftsWaiting < 1) {
      say(giftLines[gifts.length === GIFTS.length ? "all" : "tomorrow"]);
      return;
    }
    const left = GIFTS.filter((g) => !gifts.includes(g));
    const gift = left.length ? left[Math.floor(Math.random() * left.length)] : null;
    flying = gift ?? "hug";
    bang = { hug: !gift };
    setTimeout(() => say(giftLines[gift ?? "hug"]), 450);
    setTimeout(() => {
      flying = null;
      onunpack(gift);
    }, 1150);
  }
  const lidOff = $derived(giftsWaiting < 1 || flying !== null);
</script>

<svg class="lights" class:clicking viewBox="0 0 376 40" aria-hidden="true">
  <path class="wire" d="M0 2 Q62.6 26 125.3 2 Q188 26 250.6 2 Q313.3 26 376 2" />
  <!-- each color glows as one -->
  {#each COLORS as color, c (c)}
    <g class="halo" class:on={clicking && c === lit % 4} style="fill:{color}; animation-delay:{c * -0.9}s">
      {#each BULBS.filter((_, i) => i % 4 === c) as b (b.x)}<circle transform="translate({b.x} {b.y}) rotate({b.tilt})" cy="9" r="9" />{/each}
    </g>
  {/each}
  {#each BULBS as b, i (i)}
    <g transform="translate({b.x} {b.y}) rotate({b.tilt})">
      <rect class="socket" x="-2.5" y="0" width="5" height="4.5" rx="1" />
      <path d="M-3.6 5 Q0 2.5 3.6 5 Q5 11 0 15 Q-5 11 -3.6 5 Z" style="fill:{b.color}" />
    </g>
  {/each}
</svg>

{#each gifts.filter((g) => g !== "nose" && g !== "box") as g (g)}
  {@const p = PLACES[g]}
  <div class="item {g}" class:clicking class:press={g === "mouse" && clicking && lit % 2 === 0} style="left:{(p.x / 376) * 100}%; top:{(p.y / 196) * 100}%; width:{p.s}px; height:{p.s}px"><GiftItem id={g} /></div>
{/each}

<Toy x={310} y={143} w={46} h={48} label="Open the present" onclick={open}>
  <svg viewBox="0 0 60 62" class:closed={!lidOff} class="gift">
    <path class="box" d="M8 28 H52 V56 Q52 59 49 59 H11 Q8 59 8 56 Z" />
    <path class="ribbon" d="M30 28 V59" />
    <g class="lid" class:off={lidOff}>
      <rect class="box" x="4" y="18" width="52" height="12" rx="3" />
      <path class="ribbon" d="M30 18 V30" />
      <path class="bow" d="M30 17 C18 2 8 12 30 17 C52 12 42 2 30 17 Z" />
    </g>
    {#if giftsWaiting > 1 && !flying}
      <!-- the ones from the days before -->
      <g class="tag" transform="translate(47 45) rotate(-8)"><rect x="-10" y="-8" width="20" height="16" rx="5" /><text text-anchor="middle" y="4.5">×{giftsWaiting}</text></g>
    {/if}
  </svg>
</Toy>

{#key bang}
  {#if bang}<Burst x={FROM.x} y={FROM.y} count={14} />{/if}
  {#if bang?.hug}<Burst x={FROM.x} y={FROM.y} shape="heart" count={9} />{/if}
{/key}
{#if flying}
  {@const p = PLACES[flying]}
  <div class="flight" style="left:{(p.x / 376) * 100}%; top:{(p.y / 196) * 100}%; width:{p.s}px; height:{p.s}px; --fx:{FROM.x - p.x}px; --fy:{FROM.y - p.y}px; --start:{26 / p.s}">
    <div class="arc" class:hug={flying === "hug"}><GiftItem id={flying} /></div>
  </div>
{/if}

<style>
  .lights { position: absolute; top: 0; left: 0; width: 100%; pointer-events: none; overflow: visible; }
  .wire { fill: none; stroke: #3f6b52; stroke-width: 2; }
  .socket { fill: #3f6b52; }
  .halo { opacity: 0.15; animation: blinker 3.6s ease-in-out infinite; }
  .clicking .halo { animation: none; }
  .clicking .halo.on { opacity: 0.75; }

  .item { position: absolute; transform: translate(-50%, -50%); pointer-events: none; }
  .slime, .mouse { z-index: 1; }
  .slime.clicking { animation: bop 0.5s ease-in-out infinite; }
  .mouse.press { transform: translate(-50%, -44%) scale(1.06, 0.92); }

  .gift.closed:hover { animation: rattle 0.35s ease-in-out infinite; }
  .box { fill: #8f7bff; stroke: #5843b8; stroke-width: 2.5; }
  .ribbon { stroke: #ffd34f; stroke-width: 7; }
  .bow { fill: #ffd34f; stroke: #c7921a; stroke-width: 2; stroke-linejoin: round; }
  .tag rect { fill: #fff; stroke: #5843b8; stroke-width: 2; }
  .tag text { font-family: var(--font-display); font-weight: 700; font-size: 12px; fill: #5843b8; }
  .lid { transition: transform 0.5s cubic-bezier(0.3, 1.6, 0.5, 1); transform-origin: 56px 30px; }
  .lid.off { transform: translate(9px, 6px) rotate(68deg); }

  .flight { position: absolute; transform: translate(-50%, -50%); z-index: 3; pointer-events: none; animation: across 1.15s ease-in-out both; }
  .arc { width: 100%; height: 100%; animation: arc 1.15s both; }

  /* The hug goes right into him. */
  .arc.hug { animation-name: hug; }
  @keyframes hug {
    0% { transform: translateY(8px) scale(0.1); }
    25% { transform: translateY(-38px) scale(var(--start)); }
    60% { transform: translateY(-40px) scale(1.4) rotate(-12deg); }
    80% { transform: translateY(0) scale(1.5); opacity: 1; }
    100% { transform: translateY(6px) scale(0.2); opacity: 0; }
  }
  @keyframes blinker { 0%, 60%, 100% { opacity: 0.12; } 30% { opacity: 0.65; } }
  @keyframes rattle { 0%, 100% { transform: rotate(-5deg); } 50% { transform: rotate(5deg); } }
  @keyframes bop { 0%, 100% { transform: translate(-50%, -50%) scale(1.08, 0.9); } 50% { transform: translate(-50%, -62%) scale(0.95, 1.06); } }
  @keyframes across {
    0%, 20% { transform: translate(calc(-50% + var(--fx)), calc(-50% + var(--fy))); }
    100% { transform: translate(-50%, -50%); }
  }
  @keyframes arc {
    0% { transform: translateY(8px) scale(0.1); }
    25% { transform: translateY(-38px) scale(var(--start)); }
    55% { transform: translateY(-46px) scale(1.25) rotate(-12deg); }
    100% { transform: translateY(0) scale(1); }
  }
  @media (prefers-reduced-motion: reduce) { .halo { animation: none; opacity: 0.4; } }
</style>
