<!-- Cousin Blorp flies by. Click him and Glorp gets beamed up. -->
<script lang="ts">
  import { beamedLines } from "$lib/seasons/days";
  import Blorp from "../Blorp.svelte";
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

{#if beaming}
  <div class="beam" aria-hidden="true"></div>
  <div class="over" aria-hidden="true"><Blorp /></div>
{/if}
{#key rounds}
  <div class="zoom" class:away={beaming}>
    <button type="button" class="flyby" onclick={call} onpointerenter={() => (met = true)} onpointerleave={() => (met = false)} class:waiting={met || beaming} aria-label="Wave at cousin Blorp"><Blorp /></button>
  </div>
{/key}

<style>
  .flyby { all: unset; position: absolute; left: 0; top: 40px; width: 54px; height: 35px; cursor: pointer; z-index: 1; animation: fly 15s linear infinite; will-change: transform; }
  .zoom { position: absolute; inset: 0; pointer-events: none; z-index: 1; transition: transform 0.45s cubic-bezier(0.6, -0.4, 0.8, 0.5); }
  .zoom.away { transform: translateY(-140px); }
  .flyby { pointer-events: auto; }
  .flyby.waiting { animation-play-state: paused; }
  .over { position: absolute; left: calc(50% - 45px); top: -4px; width: 90px; height: 58px; z-index: 4; animation: arrive 3s ease-in-out both; }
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
