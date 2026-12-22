<!-- Decorations for special days, hung over whatever theme is on. -->
<script lang="ts">
  import type { SpecialDay } from "$lib/seasons/calendar";

  let {
    day,
    lit,
    clicking,
    ongift,
  }: {
    day: SpecialDay["id"];
    /** Goes up with the clicks: while clicking, it moves the lights along. */
    lit: number;
    clicking: boolean;
    ongift: () => void;
  } = $props();

  const COLORS = ["#ff5f7a", "#ffd34f", "#6fdc6a", "#6cbcff"];
  const BULBS = Array.from({ length: 11 }, (_, i) => {
    const x = 14 + i * 34.8;
    const sag = (x % 125.3) / 125.3;
    return { x, y: 3 + 44 * sag * (1 - sag), color: COLORS[i % 4], tilt: (0.5 - sag) * 40 };
  });

  const BURSTS = [
    { x: 62, y: 54, s: 1, color: "#ffd34f", delay: 0 },
    { x: 312, y: 46, s: 1.15, color: "#ff7eb6", delay: -1.1 },
    { x: 258, y: 84, s: 0.7, color: "#7ce0ff", delay: -2 },
    { x: 108, y: 88, s: 0.65, color: "#a8ff8f", delay: -2.7 },
  ];
  const RAYS = Array.from({ length: 12 }, (_, i) => i * 30);

  let opened = $state(false);
  function open() {
    if (opened) return;
    opened = true;
    ongift();
  }
</script>

{#if day === "christmas"}
  <svg class="lights" class:clicking viewBox="0 0 376 40" aria-hidden="true">
    <path class="wire" d="M0 2 Q62.6 26 125.3 2 Q188 26 250.6 2 Q313.3 26 376 2" />
    {#each BULBS as b, i (i)}
      <g transform="translate({b.x} {b.y}) rotate({b.tilt})">
        <circle class="halo" class:on={clicking ? i % 4 === lit % 4 : false} style="fill:{b.color}; animation-delay:{(i % 4) * -0.9}s" cx="0" cy="9" r="9" />
        <rect class="socket" x="-2.5" y="0" width="5" height="4.5" rx="1" />
        <path d="M-3.6 5 Q0 2.5 3.6 5 Q5 11 0 15 Q-5 11 -3.6 5 Z" style="fill:{b.color}" />
      </g>
    {/each}
  </svg>

  <button type="button" class="gift" class:opened onclick={open} aria-label="Open the present" disabled={opened}>
    <svg viewBox="0 0 60 62">
      <path class="box" d="M8 28 H52 V56 Q52 59 49 59 H11 Q8 59 8 56 Z" />
      <path class="ribbon" d="M30 28 V59" />
      <g class="lid">
        <rect class="box" x="4" y="18" width="52" height="12" rx="3" />
        <path class="ribbon" d="M30 18 V30" />
        <path class="bow" d="M30 17 C18 2 8 12 30 17 C52 12 42 2 30 17 Z" />
      </g>
    </svg>
  </button>
{:else if day === "newyear"}
  <svg class="fireworks" viewBox="0 0 376 196" aria-hidden="true">
    {#each BURSTS as b, i (i)}
      <g transform="translate({b.x} {b.y}) scale({b.s})">
        <g class="burst" style="stroke:{b.color}; fill:{b.color}; animation-delay:{b.delay}s">
          {#each RAYS as r (r)}
            <g transform="rotate({r})"><path d="M0 -13 V-27" /><circle cx="0" cy="-34" r="1.8" /></g>
          {/each}
        </g>
      </g>
    {/each}
  </svg>
{/if}

<style>
  .lights,
  .fireworks {
    position: absolute;
    top: 0;
    left: 0;
    width: 100%;
    pointer-events: none;
    overflow: visible;
  }
  .wire {
    fill: none;
    stroke: #3f6b52;
    stroke-width: 2;
  }
  .socket {
    fill: #3f6b52;
  }
  .halo {
    opacity: 0.15;
    animation: blinker 3.6s ease-in-out infinite;
  }
  .clicking .halo {
    animation: none;
  }
  .clicking .halo.on {
    opacity: 0.75;
  }

  .gift {
    all: unset;
    position: absolute;
    right: 20px;
    bottom: 5px;
    width: 46px;
    height: 48px;
    cursor: pointer;
    z-index: 1;
  }
  .gift.opened {
    cursor: default;
  }
  .gift:focus-visible {
    outline: 3px dashed var(--primary);
    border-radius: 12px;
  }
  .gift svg {
    width: 100%;
    height: 100%;
    overflow: visible;
  }
  .gift:not(.opened):hover svg {
    animation: rattle 0.35s ease-in-out infinite;
  }
  .box {
    fill: #8f7bff;
    stroke: #5843b8;
    stroke-width: 2.5;
  }
  .ribbon {
    stroke: #ffd34f;
    stroke-width: 7;
  }
  .bow {
    fill: #ffd34f;
    stroke: #c7921a;
    stroke-width: 2;
    stroke-linejoin: round;
  }
  .lid {
    transition: transform 0.5s cubic-bezier(0.3, 1.6, 0.5, 1);
    transform-origin: 56px 30px;
  }
  .opened .lid {
    transform: translate(9px, 6px) rotate(68deg);
  }

  .burst {
    stroke-width: 3;
    stroke-linecap: round;
    opacity: 0;
    animation: burst 3.6s ease-out infinite;
  }

  @keyframes blinker {
    0%, 60%, 100% { opacity: 0.12; }
    30% { opacity: 0.65; }
  }
  @keyframes rattle {
    0%, 100% { transform: rotate(-5deg); }
    50% { transform: rotate(5deg); }
  }
  @keyframes burst {
    0% { transform: scale(0.05); opacity: 0; }
    6% { opacity: 1; }
    30% { transform: scale(1); opacity: 1; }
    48%, 100% { transform: translateY(7px) scale(1.12); opacity: 0; }
  }
  @media (prefers-reduced-motion: reduce) {
    .halo { animation: none; opacity: 0.4; }
    .burst { animation: none; opacity: 0.8; transform: scale(0.9); }
  }
</style>
