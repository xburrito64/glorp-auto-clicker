<!-- Bits that fly up out of something and fall down again. Remount it ({#key}) for a new one. -->
<script lang="ts">
  import { HEART, STAR } from "./shapes";
  let { x, y, shape = "confetti", count = 12 }: { x: number; y: number; shape?: "confetti" | "coin" | "heart" | "star"; count?: number } = $props();

  const COLORS = ["#ff5f7a", "#ffd34f", "#6fdc6a", "#6cbcff", "#c08bff"];
  const bits = $derived(
    Array.from({ length: count }, (_, i) => {
      const side = count > 1 ? (i / (count - 1)) * 2 - 1 : 0;
      return { dx: side * 62 + ((i * 13) % 11) - 5, dy: -52 - ((i * 29) % 46), turn: ((i * 137) % 720) - 360, delay: (i % 4) * 0.04, color: COLORS[i % 5] };
    }),
  );
</script>

<div class="burst" style="left:{(x / 376) * 100}%; top:{(y / 196) * 100}%" aria-hidden="true">
  {#each bits as b, i (i)}
    <span class="bit {shape}" style="--dx:{b.dx}px; --dy:{b.dy}px; --turn:{b.turn}deg; --c:{b.color}; animation-delay:{b.delay}s">
      {#if shape === "heart"}<svg viewBox="-20 -16 40 38"><path d={HEART} /></svg>{:else if shape === "star"}<svg viewBox="-16 -16 32 32"><path d={STAR} /></svg>{/if}
    </span>
  {/each}
</div>

<style>
  .burst {
    position: absolute;
    z-index: 2;
    pointer-events: none;
  }
  .bit {
    position: absolute;
    width: 7px;
    height: 10px;
    margin: -5px;
    border-radius: 2px;
    background: var(--c);
    opacity: 0;
    animation: up 1.25s cubic-bezier(0.2, 0.7, 0.5, 1) forwards;
  }
  .coin {
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: #ffd34f;
    border: 2px solid #c7921a;
  }
  .heart,
  .star {
    width: 16px;
    height: 16px;
    background: none;
  }
  .heart path { fill: #ff4f8b; stroke: #fff; stroke-width: 2.5; }
  .star path { fill: #ffd34f; stroke: #c7921a; stroke-width: 2; }
  @keyframes up {
    0% { transform: translate(0, 0) scale(0.3); opacity: 1; }
    45% { transform: translate(calc(var(--dx) * 0.7), var(--dy)) rotate(calc(var(--turn) * 0.6)) scale(1); opacity: 1; }
    80% { opacity: 1; }
    100% { transform: translate(var(--dx), 26px) rotate(var(--turn)) scale(0.9); opacity: 0; }
  }
</style>
