<!-- A gust of snow that sweeps through the whole window. Halfway, everything is white: that's
     when the look underneath changes. -->
<script lang="ts" module>
  export const GUST_MS = 1500;
  /** When the window is fully covered. */
  export const GUST_COVERED_MS = 700;
</script>

<div class="gust" style="--ms:{GUST_MS}ms" aria-hidden="true">
  <div class="cloud"></div>
  <div class="flakes"></div>
</div>

<style>
  .gust {
    position: fixed;
    inset: 0;
    z-index: 50;
    overflow: hidden;
    pointer-events: none;
  }
  .cloud,
  .flakes {
    position: absolute;
    top: -10%;
    bottom: -10%;
    left: -100%;
    width: 300%;
    will-change: transform;
  }
  .cloud {
    background: linear-gradient(97deg, transparent 4%, rgb(255 255 255 / 0.75) 17%, #fff 26%, #f3f9ff 50%, #fff 74%, rgb(255 255 255 / 0.75) 83%, transparent 96%);
    animation: sweep var(--ms) cubic-bezier(0.45, 0.1, 0.55, 0.9) both;
  }
  .flakes {
    background-size: 170px 170px;
    background-image: url("data:image/svg+xml,%3Csvg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 170 170'%3E%3Cg fill='%23fff' stroke='%23c3dcf5' stroke-width='1'%3E%3Ccircle cx='22' cy='30' r='4'/%3E%3Ccircle cx='80' cy='14' r='2.5'/%3E%3Ccircle cx='132' cy='52' r='5'/%3E%3Ccircle cx='50' cy='88' r='3'/%3E%3Ccircle cx='104' cy='112' r='4'/%3E%3Ccircle cx='152' cy='138' r='2.5'/%3E%3Ccircle cx='30' cy='146' r='4.5'/%3E%3C/g%3E%3C/svg%3E");
    animation: whirl var(--ms) ease-in both;
  }
  @keyframes sweep {
    0% { transform: translateX(-67%); }
    44% { transform: translateX(-4%); }
    54% { transform: translateX(4%); }
    100% { transform: translateX(67%); }
  }
  @keyframes whirl {
    0% { transform: translate(-60%, -30px); opacity: 0; }
    15%, 85% { opacity: 1; }
    100% { transform: translate(33%, 60px); opacity: 0; }
  }
</style>
