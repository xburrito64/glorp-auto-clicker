<!--
  Everything Glorp can wear, plus the snow or leaves that lie on him, drawn in his own 240x240 space.
  Glorp.svelte places the layers, so each piece moves with the right part of him.
-->
<script lang="ts" module>
  import type { Outfit } from "../index";

  /** Where the glowing antenna orb goes: with a hat on, it's the pompom. */
  const ORBS: Partial<Record<NonNullable<Outfit["hat"]>, { x: number; y: number }>> = {
    santa: { x: 170, y: 50 },
    party: { x: 126, y: 27 },
    lucky: { x: 156, y: 44 },
    crown: { x: 120, y: 34 },
    witch: { x: 166, y: 40 },
  };
  export const orbSpot = (hat: Outfit["hat"]) => (hat && ORBS[hat]) || { x: 132, y: 24 };
  /** These hats swallow the antenna; with the others it sticks out as usual. */
  export const hidesAntenna = (hat: Outfit["hat"]) => !!hat && hat in ORBS;
</script>

<script lang="ts">
  import Flower from "$lib/scenes/Flower.svelte";
  import { LEAF, LEAF_COLORS } from "$lib/scenes/shapes";

  let {
    layer,
    hat,
    pile = 0,
    leaves = false,
    scarf = "red",
    glasses,
    down = false,
    nose = false,
    box = false,
    bloom = 0,
  }: {
    layer: "hat" | "brim" | "scarf" | "snow" | "ear-l" | "ear-r" | "drift" | "sprout" | "face" | "front";
    hat?: Outfit["hat"];
    pile?: number;
    /** What piles up is leaves, not snow. */
    leaves?: boolean;
    scarf?: Outfit["scarf"];
    glasses?: Outfit["glasses"];
    /** Shades on his eyes instead of his forehead. */
    down?: boolean;
    nose?: boolean;
    box?: boolean;
    bloom?: number;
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
  /** Where single leaves land, in order: x, y, turn. */
  const LANDED = [
    [104, 68, -35], [138, 67, 30], [121, 58, 8], [61, 42, -40], [181, 43, 35], [88, 77, -70], [152, 76, 65], [110, 51, 40], [131, 49, -25], [120, 40, 15],
  ];
  /** The heap he sleeps in: a scatter of leaves, thick enough to hide everything but his ears. */
  const HEAP = Array.from({ length: 64 }, (_, i) => {
    const row = Math.floor(i / 8);
    return { x: -2 + (i % 8) * 34 + (row % 2) * 17 + ((i * 7) % 9), y: 88 + row * 18 + ((i * 5) % 11), r: (i * 67) % 360, c: LEAF_COLORS[(i * 3) % 5] };
  });
  const heapTop = $derived(222 - 142 * Math.min(1, Math.max(0, pile - 1) / 0.5));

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
{:else if layer === "hat" && hat === "lucky"}
  <path class="lucky" d="M90 76 L94 33 Q120 25 146 33 L150 76 Q120 64 90 76 Z" />
  <path class="lucky-band" d="M91.5 60 Q120 49 148.5 60 L150 75 Q120 63 90 75 Z" />
  <rect class="buckle" x="110" y="50" width="20" height="16" rx="3" />
{:else if layer === "hat" && hat === "witch"}
  <path class="witch" d="M88 78 C96 56 104 38 122 24 C138 18 156 24 166 40 C154 36 146 38 142 42 C146 54 150 66 153 78 Q120 64 88 78 Z" />
  <path class="witch-band" d="M93 66 Q120 53 149.5 66 L153 78 Q120 64 88 78 Z" />
  <rect class="buckle" x="110" y="55" width="19" height="14" rx="3" />
{:else if layer === "hat" && hat === "crown"}
  <path class="gold" d="M87 80 L82 47 L102 60 L120 36 L138 60 L158 47 L153 80 Q120 65 87 80 Z" />
  <circle class="jewel j1" cx="101" cy="69" r="3.6" /><circle class="jewel j2" cx="120" cy="64" r="4.2" /><circle class="jewel j1" cx="139" cy="69" r="3.6" />
{:else if layer === "brim" && hat === "lucky"}
  <path class="brim-line" d="M72 85 Q120 60 168 85" style="stroke:#14613a" /><path class="brim" d="M72 85 Q120 60 168 85" style="stroke:#2fa45c" />
{:else if layer === "brim" && hat === "witch"}
  <path class="brim-line" d="M62 90 Q120 58 178 90" style="stroke:#2c1c4c" /><path class="brim" d="M62 90 Q120 58 178 90" style="stroke:#5c4290" />
{:else if layer === "brim" && hat === "bunny"}
  <path class="bunny" d="M104 76 C89 58 84 30 95 23 C107 19 115 46 114 73 Z" />
  <path class="bunny-in" d="M104 68 C96 54 92 36 97 32 C104 32 108 52 108 67 Z" />
  <path class="bunny" d="M128 73 C130 50 142 30 156 34 C168 40 172 58 163 66 C158 54 150 50 146 54 C143 60 141 68 138 76 Z" />
  <path class="bunny-in" d="M134 68 C137 52 146 41 154 42 C146 46 139 56 137 69 Z" />
  <path class="brim-line" d="M88 82 Q120 62 152 82" style="stroke:#b3437d; stroke-width:11" /><path class="brim" d="M88 82 Q120 62 152 82" style="stroke:#ff9cc4; stroke-width:6" />
{:else if layer === "brim" && hat === "heart"}
  <g transform="translate(66 74) rotate(-28)">
    <path class="bow" d="M0 0 C-14 -14 -24 -8 -21 1 C-24 11 -12 13 0 0 C12 13 24 11 21 1 C24 -8 14 -14 0 0 Z" /><circle class="bow" r="5" />
  </g>
{:else if layer === "brim" && hat === "santa"}
  <path class="fluff-line" d="M80 83 Q120 60 160 83" />
  <path class="fluff" d="M80 83 Q120 60 160 83" />
  <path class="fluff-dots" d="M84 85 Q120 65 156 85" />
{:else if layer === "scarf"}
  <g class="scarf {scarf}">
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
{:else if layer === "sprout" && !hat}
  {@const top = 58 - 9 * Math.min(3, bloom)}
  <g class="plant">
    <path class="stem-line" d="M101 75 Q105 {(75 + top) / 2} 98 {top}" /><path class="stem" d="M101 75 Q105 {(75 + top) / 2} 98 {top}" />
    {#if bloom < 2}
      <path class="leaf" d="M98 {top + 1} C86 {top - 1} 80 {top - 9} 80 {top - 13} C92 {top - 15} 98 {top - 8} 98 {top + 1} Z" />
      <path class="leaf" d="M98 {top + 1} C110 {top} 115 {top - 7} 115 {top - 11} C104 {top - 13} 98 {top - 7} 98 {top + 1} Z" />
    {/if}
    {#if bloom >= 1}
      <path class="leaf" d="M102.5 {(75 + top) / 2 + 3} C112 {(75 + top) / 2 + 3} 118 {(75 + top) / 2 - 3} 119 {(75 + top) / 2 - 8} C109 {(75 + top) / 2 - 9} 103 {(75 + top) / 2 - 4} 102.5 {(75 + top) / 2 + 3} Z" />
    {/if}
    {#if bloom >= 3}
      <g transform="translate(98 {top - 1}) scale(1.05) rotate(-12)"><Flower color="#ff9cc9" /></g>
    {:else if bloom >= 2}
      <path class="bud" d="M98 {top + 2} C87 {top - 3} 90 {top - 14} 98 {top - 19} C106 {top - 14} 109 {top - 3} 98 {top + 2} Z" />
    {/if}
  </g>
{:else if layer === "face"}
  {#if nose}
    <circle class="nose-glow" cx="120" cy="143" r="15" /><circle class="red-nose" cx="120" cy="143" r="8" /><circle cx="117" cy="140" r="2.4" fill="#fff" />
  {/if}
  {#if glasses === "shades"}
    <g class="shades" class:down>
      <path class="lens" d="M76 80 Q98 74 116 80 Q116 101 99 102 Q79 101 76 80 Z" /><path class="lens" d="M124 80 Q142 74 164 80 Q161 101 141 102 Q124 101 124 80 Z" />
      <path class="bridge" d="M115 83 Q120 79 125 83" /><path class="lens-shine" d="M84 84 L92 82 L86 94 Z M132 84 L140 82 L134 94 Z" />
    </g>
  {:else if glasses === "disguise"}
    <circle class="rim" cx="96" cy="128" r="24" /><circle class="rim" cx="144" cy="128" r="24" /><path class="rim" d="M118 122 Q120 119 122 122" />
    <path class="brow" d="M78 99 Q96 90 112 99" /><path class="brow" d="M128 99 Q144 90 162 99" />
    <path class="big-nose" d="M113 130 C108 146 106 156 120 156 C134 156 132 146 127 130 Z" />
    <path class="moustache" d="M120 156 C108 150 96 156 90 168 C104 172 114 168 120 162 C126 168 136 172 150 168 C144 156 132 150 120 156 Z" />
  {/if}
{:else if layer === "front"}
  {#if hat === "helmet"}
    <ellipse class="glass" cx="120" cy="106" rx="99" ry="95" />
    <path class="glass-shine" d="M38 92 C42 62 58 40 80 28" /><path class="glass-shine" d="M196 134 C192 150 186 160 178 168" />
    <path class="collar-line" d="M40 172 Q120 206 200 172" /><path class="collar" d="M40 172 Q120 206 200 172" />
    <circle class="lamp" cx="76" cy="185" r="4" /><circle class="lamp" cx="120" cy="190" r="4" /><circle class="lamp" cx="164" cy="185" r="4" />
  {/if}
  {#if box}
    <path class="card dark" d="M38 176 L22 160 L58 166 Z M202 176 L218 160 L182 166 Z" />
    <path class="card" d="M34 174 Q120 184 206 174 L198 222 Q120 228 42 222 Z" />
    <path class="tape" d="M112 179.5 H130 V203 H112 Z" />
    <path class="card-heart" transform="translate(74 202) scale(0.6)" d="M0 -4 C-6 -14 -20 -8 -14 4 C-11 10 -4 14 0 18 C4 14 11 10 14 4 C20 -8 6 -14 0 -4 Z" />
  {/if}
{:else if layer === "snow" && leaves}
  {#each LANDED as [x, y, r], i (i)}
    {#if pile > (i + 1) / 10 && !(hat && i !== 3 && i !== 4)}
      <path class="fallen" d={LEAF} transform="translate({x} {y}) rotate({r}) scale(1.15)" style="fill:{LEAF_COLORS[i % 5]}" />
    {/if}
  {/each}
{:else if layer === "snow" && !hat && pile > 0.08}
  <path class="snow" d={heap} />
{:else if layer === "ear-l" && pile > 0.15}
  <path class="snow" d="M{54 - 3 * pile} {49 + 3 * pile} C{52 - 5 * pile} {38 - 9 * pile} {66 + pile} {24 - 9 * pile} {74 + 4 * pile} {43 + 4 * pile} Q69 49 64 43 Q59 52 {54 - 3 * pile} {49 + 3 * pile} Z" />
{:else if layer === "ear-r" && pile > 0.15}
  <path class="snow" d="M{186 + 3 * pile} {49 + 3 * pile} C{188 + 5 * pile} {38 - 9 * pile} {174 - pile} {24 - 9 * pile} {166 - 4 * pile} {43 + 4 * pile} Q171 49 176 43 Q181 52 {186 + 3 * pile} {49 + 3 * pile} Z" />
{:else if layer === "drift" && leaves && drift > 0}
  {#each HEAP as l, i (i)}
    {@const edge = heapTop + ((l.x - 120) / 135) ** 2 * (222 - heapTop) * 0.75}
    {#if l.y > edge}
      <path class="fallen" d={LEAF} transform="translate({l.x} {l.y}) rotate({l.r}) scale(2.3)" style="fill:{l.c}" />
    {/if}
  {/each}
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
  .lucky { fill: #2fa45c; stroke: #14613a; stroke-width: 4; stroke-linejoin: round; }
  .lucky-band { fill: #1b3d2b; }
  .witch { fill: #5c4290; stroke: #2c1c4c; stroke-width: 4; stroke-linejoin: round; }
  .witch-band { fill: #ff9a3d; }
  .buckle { fill: none; stroke: #ffd34f; stroke-width: 4; }
  .gold { fill: #ffd34f; stroke: #b97f16; stroke-width: 4; stroke-linejoin: round; }
  .jewel { stroke: #fff; stroke-width: 1.5; }
  .j1 { fill: #ff6f9f; }
  .j2 { fill: #6cbcff; }
  .brim, .brim-line { fill: none; stroke-linecap: round; }
  .brim { stroke-width: 9; }
  .brim-line { stroke-width: 16; }
  .bunny { fill: #fff; stroke: #c9a3b8; stroke-width: 3.5; stroke-linejoin: round; }
  .bunny-in { fill: #ffbcd8; }
  .bow { fill: #ff4f8b; stroke: #a8265a; stroke-width: 2.5; }
  .stem-line, .stem { fill: none; stroke-linecap: round; }
  .stem-line { stroke: #2a7f3c; stroke-width: 7; }
  .stem { stroke: #6fd05a; stroke-width: 3; }
  .leaf { fill: #6fd05a; stroke: #2a7f3c; stroke-width: 2.4; stroke-linejoin: round; }
  .bud { fill: #ff9cc9; stroke: #b3437d; stroke-width: 2.4; stroke-linejoin: round; }
  .red-nose { fill: #ff3f55; stroke: #a32640; stroke-width: 2; }
  .nose-glow { fill: #ff6a6a; opacity: 0.35; }
  .shades { transition: transform 0.4s cubic-bezier(0.3, 1.5, 0.5, 1); }
  .shades.down { transform: translateY(38px); }
  .lens { fill: #22304f; stroke: #ff7d6b; stroke-width: 4; stroke-linejoin: round; }
  .bridge { fill: none; stroke: #ff7d6b; stroke-width: 4; stroke-linecap: round; }
  .lens-shine { fill: #8fd8ff; opacity: 0.7; }
  .rim { fill: rgb(255 255 255 / 0.12); stroke: #2a2433; stroke-width: 5; }
  .brow { fill: none; stroke: #2a2433; stroke-width: 7; stroke-linecap: round; }
  .big-nose { fill: #ffc2a1; stroke: #b9765a; stroke-width: 3; stroke-linejoin: round; }
  .moustache { fill: #2a2433; }
  .glass { fill: rgb(214 242 255 / 0.2); stroke: #bfe6ff; stroke-width: 4; }
  .glass-shine { fill: none; stroke: #fff; stroke-width: 7; stroke-linecap: round; opacity: 0.85; }
  .collar-line, .collar { fill: none; stroke-linecap: round; }
  .collar-line { stroke: #6a7390; stroke-width: 22; }
  .collar { stroke: #dfe5f2; stroke-width: 15; }
  .lamp { fill: #ff7eb6; }
  .card { fill: #dba36b; stroke: #94622f; stroke-width: 3.5; stroke-linejoin: round; }
  .card.dark { fill: #c48a52; }
  .tape { fill: #f3dcb4; }
  .card-heart { fill: #ff6f9f; }
  .fallen { stroke: #8f3f1f; stroke-width: 1.4; stroke-linejoin: round; }
  .mustard .wool, .mustard .wool-end, .mustard .knot { --wool: #f3b53c; }
  .mustard .wool-line, .mustard .wool-end, .mustard .knot, .mustard .fringe { --wool-edge: #96601a; }
  .mustard .wool-stripes, .mustard .stripe { --wool-stripe: #c9502f; }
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
    stroke: var(--wool-edge, #a32640);
    stroke-width: 22;
  }
  .wool {
    stroke: var(--wool, #f0596a);
    stroke-width: 15;
  }
  .wool-stripes {
    stroke: var(--wool-stripe, #fff3ea);
    stroke-width: 15;
    stroke-linecap: butt;
    stroke-dasharray: 7 19;
    stroke-dashoffset: -9;
  }
  .wool-end,
  .knot {
    fill: var(--wool, #f0596a);
    stroke: var(--wool-edge, #a32640);
    stroke-width: 3.5;
    stroke-linejoin: round;
  }
  .stripe {
    stroke: var(--wool-stripe, #fff3ea);
    stroke-width: 4.5;
  }
  .fringe {
    stroke: var(--wool-edge, #a32640);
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
