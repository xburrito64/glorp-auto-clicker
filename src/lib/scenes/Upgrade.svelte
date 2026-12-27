<!-- An update: cousin Blorp beams the old Glorp up, and brings the new one down (or the old one back). -->
<script lang="ts">
  import Blorp from "./Blorp.svelte";
  let { way }: { way: "up" | "down" | "back" } = $props();
</script>

<div class="beam {way}" aria-hidden="true"></div>
<div class="ufo {way}" aria-hidden="true"><div class="hover"><Blorp /></div></div>

<style>
  .ufo { position: absolute; left: calc(50% - 45px); top: -2px; width: 90px; height: 58px; z-index: 4; animation: arrive 2.3s ease-in-out both; }
  .ufo.down { animation-name: visit; }
  /* He was hovering there all along. */
  .ufo.back { animation-name: depart; }
  .hover { width: 100%; height: 100%; animation: bob 1.6s ease-in-out infinite; }
  .beam { position: absolute; left: calc(50% - 82px); top: 36px; width: 164px; bottom: 6px; z-index: 1; clip-path: polygon(34% 0, 66% 0, 100% 100%, 0 100%); background: linear-gradient(rgb(255 250 170 / 0.9), rgb(200 255 190 / 0.35)); transform-origin: top; animation: beam 2.3s ease-in-out both; }
  @keyframes arrive { 0% { transform: translateY(-90px); } 24%, 100% { transform: translateY(0); } }
  @keyframes visit { 0%, 100% { transform: translateY(-90px); } 22%, 82% { transform: translateY(0); } }
  @keyframes depart { 0%, 82% { transform: translateY(0); } 100% { transform: translateY(-90px); } }
  @keyframes beam { 0%, 20%, 92%, 100% { transform: scaleY(0); opacity: 0; } 32%, 80% { transform: scaleY(1); opacity: 1; } }
  @keyframes bob { 0%, 100% { transform: translateY(0) rotate(-2deg); } 50% { transform: translateY(5px) rotate(2deg); } }
</style>
