<!-- Something in the scene you can click. Position and size in the scene's own 376x196 pixels. -->
<script lang="ts">
  import type { Snippet } from "svelte";
  let {
    x,
    y,
    w,
    h,
    label,
    onclick,
    children,
  }: { x: number; y: number; w: number; h: number; label: string; onclick: () => void; children: Snippet } = $props();
</script>

<button type="button" {onclick} aria-label={label} style="left:{(x / 376) * 100}%; top:{(y / 196) * 100}%; width:{w}px; height:{h}px">
  {@render children()}
</button>

<style>
  button {
    all: unset;
    position: absolute;
    cursor: pointer;
    z-index: 1;
    transition: transform 0.12s;
  }
  button:active {
    transform: scale(0.94);
  }
  button:focus-visible {
    outline: 3px dashed var(--primary);
    border-radius: 14px;
  }
  button > :global(svg) {
    width: 100%;
    height: 100%;
    overflow: visible;
  }
</style>
