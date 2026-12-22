<!-- The snow-glorp bursts: snow everywhere, and everything he was made of rains down.
     Drawn in his own 80x96 box. -->
<script lang="ts">
  /** Snowballs: from x, y; how far they fly; size; delay. */
  const SNOW = Array.from({ length: 20 }, (_, i) => {
    const a = (i / 20) * Math.PI * 2 + (i % 3) * 0.2;
    const far = 34 + ((i * 17) % 30);
    return { x: 40 + Math.cos(a) * 14, y: 58 + Math.sin(a) * 20, dx: Math.cos(a) * far, dy: Math.sin(a) * far * 0.7 - 34, r: 3.5 + ((i * 7) % 6), late: (i % 4) * 0.03 };
  });
  const PUFFS = [[24, 66, 20], [56, 64, 22], [40, 40, 20], [40, 78, 26]];
</script>

<svg viewBox="0 0 80 96" aria-hidden="true">
  {#each PUFFS as [x, y, r], i (i)}<circle class="puff" cx={x} cy={y} {r} style="animation-delay:{i * 0.03}s" />{/each}
  {#each SNOW as s, i (i)}
    <circle class="bit snow" cx={s.x} cy={s.y} r={s.r} style="--dx:{s.dx}px; --dy:{s.dy}px; --floor:{88 - s.y}px; animation-delay:{s.late}s" />
  {/each}
  <!-- what he wore and saw with -->
  <circle class="bit coal" cx="32" cy="38" r="3" style="--dx:-26px; --dy:-46px; --floor:51px; --turn:0deg" />
  <circle class="bit coal" cx="48" cy="38" r="3" style="--dx:22px; --dy:-58px; --floor:50px; --turn:0deg" />
  <circle class="bit coal" cx="40" cy="71" r="2.4" style="--dx:36px; --dy:-30px; --floor:18px; --turn:0deg" />
  <circle class="bit berry" cx="45" cy="6" r="4" style="--dx:8px; --dy:-52px; --floor:82px; --turn:0deg" />
  <path class="bit twig" d="M14 68 L3 58 M5 60 L2 64" style="--dx:-20px; --dy:-40px; --floor:24px; --turn:-400deg" />
  <path class="bit twig" d="M66 68 L77 58 M75 60 L78 64" style="--dx:18px; --dy:-48px; --floor:24px; --turn:380deg" />
  <path class="bit scarf" d="M25 55 Q40 63 55 55" style="--dx:-6px; --dy:-64px; --floor:32px; --turn:340deg" />
</svg>

<style>
  svg {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    overflow: visible;
    pointer-events: none;
  }
  .bit {
    transform-box: fill-box;
    transform-origin: center;
    animation: burst 1.7s both;
  }
  .snow { fill: #fff; stroke: #a9c6e6; stroke-width: 1.8; animation-duration: 1.1s; }
  .puff { fill: #fff; transform-box: fill-box; transform-origin: center; animation: puff 0.75s ease-out both; }
  .coal { fill: #2a3550; }
  .berry { fill: #ff5f7a; }
  .twig { fill: none; stroke: #8a6046; stroke-width: 2.6; stroke-linecap: round; }
  .scarf { fill: none; stroke: #6fd65a; stroke-width: 6; stroke-linecap: round; }
  /* Up and out, down again, lie there for a moment, sink into the snow. */
  @keyframes burst {
    0% { transform: translate(0, 0) rotate(0); opacity: 1; animation-timing-function: cubic-bezier(0.1, 0.7, 0.5, 1); }
    32% { transform: translate(calc(var(--dx) * 0.6), var(--dy)) rotate(calc(var(--turn, 0deg) * 0.5)); opacity: 1; animation-timing-function: cubic-bezier(0.5, 0, 0.9, 0.5); }
    64% { transform: translate(var(--dx), var(--floor)) rotate(var(--turn, 0deg)); opacity: 1; }
    82% { transform: translate(var(--dx), var(--floor)) rotate(var(--turn, 0deg)); opacity: 1; }
    100% { transform: translate(var(--dx), calc(var(--floor) + 5px)) rotate(var(--turn, 0deg)) scale(0.6); opacity: 0; }
  }
  @keyframes puff {
    0% { transform: scale(0.5); opacity: 0.95; }
    100% { transform: scale(2); opacity: 0; }
  }
</style>
