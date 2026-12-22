<!-- One flower head, centered on 0,0, about 24 units wide. -->
<script lang="ts">
  let { color }: { color: string } = $props();
</script>

{#each [0, 72, 144, 216, 288] as r (r)}
  <ellipse cx="0" cy="-7.5" rx="5.6" ry="7" transform="rotate({r})" style="fill:{color}; stroke:color-mix(in srgb, {color} 65%, #702050); stroke-width:1.6" />
{/each}
<circle r="5" fill="#ffe06a" stroke="#d99a2b" stroke-width="1.6" />
