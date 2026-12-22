<!--
  Everything Glorp can wear, plus the snow that lies on him, drawn in his own 240x240 space.
  Glorp.svelte places the layers, so each piece moves with the right part of him.
-->
<script lang="ts" module>
  import type { Outfit } from "../index";

  /** Where the glowing antenna orb goes: with a hat on, it's the pompom. */
  export const orbSpot = (hat: Outfit["hat"]) =>
    hat === "santa" ? { x: 170, y: 50 } : hat === "party" ? { x: 126, y: 27 } : { x: 132, y: 24 };
</script>

<script lang="ts">
  let {
    layer,
    hat,
    pile = 0,
  }: {
    layer: "hat" | "brim" | "scarf" | "snow" | "ear-l" | "ear-r" | "drift";
    hat?: Outfit["hat"];
    pile?: number;
  } = $props();

  // The pile on his head: a soft heap that gets wider and taller, with a wobbly lower edge.
  const heap = $derived.by(() => {
    const w = 20 + 13 * Math.min(1.2, pile);
    const h = 4 + 17 * pile;
    const x = (f: number) => 120 + w * f;
    const edge = 70 + w * 0.17;
    return (
      `M${x(-1)} ${edge} C${x(-1.12)} ${edge - h * 0.75} ${x(-0.62)} ${67 - h * 0.85} ${x(-0.3)} ${66 - h * 0.92}` +
      ` C${x(-0.1)} ${62 - h * 1.12} ${x(0.28)} ${62 - h * 1.1} ${x(0.46)} ${67 - h * 0.86}` +
      ` C${x(0.75)} ${68 - h * 0.8} ${x(1.14)} ${edge - h * 0.6} ${x(1)} ${edge}` +
      ` Q${x(0.8)} ${edge + 10} ${x(0.58)} ${edge + 1} Q${x(0.34)} ${edge + 11} ${x(0.1)} ${edge}` +
      ` Q${x(-0.16)} ${edge + 13} ${x(-0.42)} ${edge + 1} Q${x(-0.72)} ${edge + 9} ${x(-1)} ${edge} Z`
    );
  });
  // Fast asleep, the snow climbs up around him in three soft humps.
  const drift = $derived(Math.max(0, pile - 1) / 0.6);
  const driftTop = $derived(
    `M-14 224 C16 ${222 - 6 * drift} 22 ${218 - 38 * drift} 58 ${218 - 38 * drift}` +
      ` C82 ${218 - 38 * drift} 88 ${218 - 22 * drift} 106 ${218 - 23 * drift}` +
      ` C124 ${218 - 24 * drift} 134 ${218 - 47 * drift} 168 ${218 - 46 * drift}` +
      ` C208 ${218 - 45 * drift} 220 ${222 - 5 * drift} 254 224`,
  );
</script>

{#if layer === "hat" && hat === "santa"}
  <path class="red" d="M83 78 C84 50 98 25 124 21 C148 18 166 30 172 48 C162 42 150 42 143 47 C152 56 156 66 157 78 Z" />
  <path class="fold" d="M143 47 C137 42 131 40 124 40" />
  <path class="shine" d="M97 56 C101 44 108 35 118 31" />
  {#if pile > 0.1}
    <path class="snow" d="M{124 - 15 - 7 * pile} {27 + 2 * pile} C{118 - 6 * pile} {17 - 7 * pile} {136 + 2 * pile} {13 - 8 * pile} {146 + 5 * pile} {25} Q138 30 131 24 Q122 31 {124 - 15 - 7 * pile} {27 + 2 * pile} Z" />
  {/if}
{:else if layer === "hat" && hat === "party"}
  <path class="party" d="M91 78 L126 27 L152 77 Q121 66 91 78 Z" />
  <path class="band b1" d="M115.5 44 L133.5 42 L138.5 51.5 L108 54.5 Z" />
  <path class="band b2" d="M101 65 L144.5 62 L148 69.5 Q121 62 97 71 Z" />
  <circle class="dot" cx="119" cy="59.5" r="2.8" /><circle class="dot" cx="133" cy="58" r="2.8" />
{:else if layer === "brim" && hat === "santa"}
  <path class="fluff-line" d="M80 83 Q120 60 160 83" />
  <path class="fluff" d="M80 83 Q120 60 160 83" />
  <path class="fluff-dots" d="M84 85 Q120 65 156 85" />
{:else if layer === "scarf"}
  <g class="scarf">
    <path class="wool-line" d="M46 171 Q120 200 194 171" />
    <path class="wool" d="M46 171 Q120 200 194 171" />
    <path class="wool-stripes" d="M46 171 Q120 200 194 171" />
    <g class="tail">
      <path class="wool-end" d="M64 181 L85 187 C84 200 81 210 77 219 L55 212 C60 202 63 192 64 181 Z" />
      <path class="stripe" d="M61.5 194 L83 200 M58.5 203 L80 209.5" />
      <path class="fringe" d="M57 213 L54 220 M63 215 L60 222 M69 217 L67 224 M75 218.5 L73 225" />
    </g>
    <path class="knot" d="M61 176 Q75 172 88 182 Q88 193 76 194 Q62 191 61 176 Z" />
  </g>
{:else if layer === "snow" && !hat && pile > 0.08}
  <path class="snow" d={heap} />
{:else if layer === "ear-l" && pile > 0.15}
  <path class="snow" d="M{54 - 3 * pile} {49 + 3 * pile} C{52 - 5 * pile} {38 - 9 * pile} {66 + pile} {24 - 9 * pile} {74 + 4 * pile} {43 + 4 * pile} Q69 49 64 43 Q59 52 {54 - 3 * pile} {49 + 3 * pile} Z" />
{:else if layer === "ear-r" && pile > 0.15}
  <path class="snow" d="M{186 + 3 * pile} {49 + 3 * pile} C{188 + 5 * pile} {38 - 9 * pile} {174 - pile} {24 - 9 * pile} {166 - 4 * pile} {43 + 4 * pile} Q171 49 176 43 Q181 52 {186 + 3 * pile} {49 + 3 * pile} Z" />
{:else if layer === "drift" && drift > 0}
  <path class="drift-fill" d="{driftTop} Q120 246 -14 224 Z" />
  <path class="drift-line" d={driftTop} />
{/if}

<style>
  .red {
    fill: #ee4b5a;
    stroke: #a32640;
    stroke-width: 4;
    stroke-linejoin: round;
  }
  .fold,
  .shine {
    fill: none;
    stroke: #a32640;
    stroke-width: 3;
    stroke-linecap: round;
  }
  .shine {
    stroke: #ff8f97;
    stroke-width: 5;
  }
  .fluff,
  .fluff-line,
  .fluff-dots,
  .wool,
  .wool-line,
  .wool-stripes {
    fill: none;
    stroke-linecap: round;
  }
  .fluff-line {
    stroke: #a9bdd8;
    stroke-width: 21;
  }
  .fluff {
    stroke: #ffffff;
    stroke-width: 15;
  }
  .fluff-dots {
    stroke: #dbe6f5;
    stroke-width: 4;
    stroke-dasharray: 0.1 13;
  }
  .party {
    fill: #9a7bff;
    stroke: #5a3fc0;
    stroke-width: 4;
    stroke-linejoin: round;
  }
  .b1 {
    fill: #ffd84f;
  }
  .b2 {
    fill: #ff7eb6;
  }
  .dot {
    fill: #fff;
  }
  .wool-line {
    stroke: #a32640;
    stroke-width: 22;
  }
  .wool {
    stroke: #f0596a;
    stroke-width: 15;
  }
  .wool-stripes {
    stroke: #fff3ea;
    stroke-width: 15;
    stroke-linecap: butt;
    stroke-dasharray: 7 19;
    stroke-dashoffset: -9;
  }
  .wool-end,
  .knot {
    fill: #f0596a;
    stroke: #a32640;
    stroke-width: 3.5;
    stroke-linejoin: round;
  }
  .stripe {
    stroke: #fff3ea;
    stroke-width: 4.5;
  }
  .fringe {
    stroke: #a32640;
    stroke-width: 3.5;
    stroke-linecap: round;
  }
  .drift-fill {
    fill: var(--scene-ground, #fff);
  }
  .drift-line {
    fill: none;
    stroke: var(--scene-line, #b3cdea);
    stroke-width: 2.5;
    stroke-linecap: round;
  }
  .snow {
    fill: #ffffff;
    stroke: #b3cdea;
    stroke-width: 3;
    stroke-linejoin: round;
  }
</style>
