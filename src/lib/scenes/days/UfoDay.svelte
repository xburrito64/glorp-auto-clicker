<!-- Cousin Blorp flies by. Click him and Glorp gets beamed up. -->
<script lang="ts">
  import { beamedLines } from "$lib/seasons/days";
  import type { DayProps } from "../types";
  let { say, stunt }: DayProps = $props();

  let beaming = $state(false);
  let trips = 0;
  let rounds = $state(0);
  let met = $state(false);
  function call() {
    if (beaming) return;
    beaming = true;
    stunt("beam");
    setTimeout(() => {
      beaming = met = false;
      rounds += 1;
      say(beamedLines[trips++ % beamedLines.length]);
    }, 3000);
  }
</script>

{#snippet blorp()}
  <svg viewBox="-40 -36 80 52">
    <path d="M-18 -8 C-18 -34 18 -34 18 -8 Z" fill="#dff6ff" stroke="#5d6c9a" stroke-width="2.2" />
    <path d="M-9 -9 C-10 -20 -5 -24 0 -24 C5 -24 10 -20 9 -9 Z" fill="#7cc6ff" stroke="#2f5f9a" stroke-width="1.8" /><path d="M-7 -20 L-9 -28 L-2 -24 M7 -20 L9 -28 L2 -24" fill="#7cc6ff" stroke="#2f5f9a" stroke-width="1.8" stroke-linejoin="round" /><circle cx="-3.6" cy="-16" r="2" fill="#1d2433" /><circle cx="3.6" cy="-16" r="2" fill="#1d2433" /><path d="M-2 -12 Q0 -10 2 -12" fill="none" stroke="#1d2433" stroke-width="1.5" stroke-linecap="round" />
    <ellipse cx="0" cy="-3" rx="38" ry="11" fill="#ff9d6b" stroke="#a9502f" stroke-width="2.4" /><circle cx="-24" cy="-1" r="3" fill="#fff3a8" /><circle cx="-9" cy="3" r="3" fill="#fff3a8" /><circle cx="9" cy="3" r="3" fill="#fff3a8" /><circle cx="24" cy="-1" r="3" fill="#fff3a8" />
  </svg>
{/snippet}

{#if beaming}
  <div class="beam" aria-hidden="true"></div>
  <div class="over" aria-hidden="true">{@render blorp()}</div>
{/if}
{#key rounds}
  <div class="zoom" class:away={beaming}>
    <button type="button" class="flyby" onclick={call} onpointerenter={() => (met = true)} onpointerleave={() => (met = false)} class:waiting={met || beaming} aria-label="Wave at cousin Blorp">{@render blorp()}</button>
  </div>
{/key}

<style>
  .flyby { all: unset; position: absolute; left: 0; top: 40px; width: 54px; height: 35px; cursor: pointer; z-index: 1; animation: fly 15s linear infinite; will-change: transform; }
  .zoom { position: absolute; inset: 0; pointer-events: none; z-index: 1; transition: transform 0.45s cubic-bezier(0.6, -0.4, 0.8, 0.5); }
  .zoom.away { transform: translateY(-140px); }
  .flyby { pointer-events: auto; }
  .flyby.waiting { animation-play-state: paused; }
  .over { position: absolute; left: calc(50% - 45px); top: -4px; width: 90px; height: 58px; z-index: 4; animation: arrive 3s ease-in-out both; }
  .flyby :global(svg), .over :global(svg) { width: 100%; height: 100%; overflow: visible; }
  .beam { position: absolute; left: calc(50% - 82px); top: 34px; width: 164px; bottom: 6px; z-index: 1; clip-path: polygon(34% 0, 66% 0, 100% 100%, 0 100%); background: linear-gradient(rgb(255 250 170 / 0.9), rgb(200 255 190 / 0.35)); transform-origin: top; animation: beam 3s ease-in-out both; }
  @keyframes fly {
    0% { transform: translate(-70px, 0) rotate(5deg); }
    25% { transform: translate(60px, 16px) rotate(-3deg); }
    50% { transform: translate(170px, -26px) rotate(5deg); }
    75% { transform: translate(290px, 14px) rotate(-3deg); }
    100% { transform: translate(400px, -6px) rotate(5deg); }
  }
  @keyframes arrive { 0%, 9%, 100% { transform: translateY(-90px); } 20%, 88% { transform: translateY(0); } }
  @keyframes beam { 0%, 12%, 90%, 100% { transform: scaleY(0); opacity: 0; } 22%, 80% { transform: scaleY(1); opacity: 1; } }
</style>
