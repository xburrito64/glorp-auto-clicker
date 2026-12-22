// The heap of leaves he sleeps under: a scatter of leaves, thick enough to hide everything but his ears.
import { LEAF_COLORS } from "$lib/scenes/shapes";

const HEAP = Array.from({ length: 64 }, (_, i) => {
  const row = Math.floor(i / 8);
  return { x: -2 + (i % 8) * 34 + (row % 2) * 17 + ((i * 7) % 9), y: 88 + row * 18 + ((i * 5) % 11), r: (i * 67) % 360, c: LEAF_COLORS[(i * 3) % 5] };
});

/** The leaves lying there when he's this buried (pile goes from 1 to 1.6). */
export function heapLeaves(pile: number) {
  const top = 222 - 142 * Math.min(1, Math.max(0, pile - 1) / 0.5);
  return HEAP.filter((l) => l.y > top + ((l.x - 120) / 135) ** 2 * (222 - top) * 0.75);
}
