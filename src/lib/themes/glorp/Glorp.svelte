<!--
  Glorp: a green slime alien cat. All colors come from --glorp-* CSS variables,
  so themes can recolor him. The face is assembled from the shared "face kit"
  (src/lib/expression.ts): moods pick a default face, reactions override it.
-->
<script lang="ts">
  import { MOOD_FACES, type Expression } from "$lib/expression";
  import type { MascotProps } from "../index";
  import { LEAF, LEAF_COLORS, PETAL } from "$lib/scenes/shapes";
  import { fade } from "svelte/transition";
  import { pacer } from "$lib/pacer";
  import DugOut from "./DugOut.svelte";
  import Wardrobe, { hidesAntenna, orbSpot } from "./Wardrobe.svelte";

  let { mood, cps, look, expression = null, held = false, outfit = {}, weather = null }: MascotProps = $props();

  const face = $derived<Expression>({ ...MOOD_FACES[mood], ...(expression ?? {}) });
  const fx = $derived(new Set(expression?.fx ?? MOOD_FACES[mood].fx ?? []));
  const anim = $derived(expression?.anim ?? MOOD_FACES[mood].anim);

  // One bounce per click at low speeds, capped so fast clicking stays readable.
  // In a few fixed steps, or he'd have to be restyled for every little change of speed.
  const bounce = $derived(cps > 5.3 ? 0.18 : Math.min(0.6, Math.round(20 / Math.max(cps, 0.1)) / 20));

  // His face and eyes follow the mouse, a few pixels at most. That happens outside of Svelte and
  // CSS transitions: restyling all of him for every twitch of the mouse was most of the CPU use.
  const EASE_MS = 90;
  const SEEN = 0.12; // smaller moves (in his own 240x240 units) can't be seen
  const looking = { x: 0, y: 0 };
  const shown = { x: 0, y: 0 };
  const parts = new Map<SVGElement, number>();
  const turn = (el: SVGElement, depth: number) => (el.style.transform = `translate(${(shown.x * depth).toFixed(2)}px, ${(shown.y * depth).toFixed(2)}px)`);
  function follows(el: SVGElement, depth: number) {
    parts.set(el, depth);
    turn(el, depth);
    return { destroy: () => void parts.delete(el) };
  }
  $effect(() => {
    if (!look) return;
    const at = look;
    return pacer.add((dt) => {
      const tx = Math.max(-1, Math.min(1, at.x)) * 6;
      const ty = Math.max(-1, Math.min(1, at.y)) * 5;
      const k = 1 - Math.exp(-dt / EASE_MS);
      looking.x += (tx - looking.x) * k;
      looking.y += (ty - looking.y) * k;
      if (Math.abs(looking.x - shown.x) >= SEEN || Math.abs(looking.y - shown.y) >= SEEN) {
        shown.x = looking.x;
        shown.y = looking.y;
        for (const [el, depth] of parts) turn(el, depth);
      }
      return Math.abs(tx - looking.x) >= SEEN || Math.abs(ty - looking.y) >= SEEN;
    });
  });

  const uid = Math.random().toString(36).slice(2, 8);
  const BODY =
    "M44 176 C36 130 58 68 120 66 C182 68 204 130 196 176 C194 192 182 198 170 194 C168 208 150 212 148 196 C136 200 104 200 92 197 C90 214 70 214 70 196 C58 198 46 192 44 176 Z";
  const STAR = "M0 -15 L3.8 -5.3 L14.3 -4.6 L6.2 2 L8.8 12.1 L0 6.5 L-8.8 12.1 L-6.2 2 L-14.3 -4.6 L-3.8 -5.3 Z";
  const HEART = "M0 -4 C-6 -14 -20 -8 -14 4 C-11 10 -4 14 0 18 C4 14 11 10 14 4 C20 -8 6 -14 0 -4 Z";
  const SPARK = "M0 -9 Q1.5 -1.5 9 0 Q1.5 1.5 0 9 Q-1.5 1.5 -9 0 Q-1.5 -1.5 0 -9 Z";
  const EYES = [96, 144];

  /** Sunglasses down: the stars would only stick out underneath. */
  const shaded = $derived(outfit.glasses === "shades" && mood === "clicking");
  const hat = $derived(outfit.hat);
  const orb = $derived(orbSpot(hat));
  const covered = $derived(hidesAntenna(hat));
  const season = $derived(weather?.season);
  const leaves = $derived(season === "autumn");
  /** Snow or leaves on him. In summer the same number says how far he has melted. */
  const pile = $derived(season === "winter" || leaves ? (weather?.pile ?? 0) : 0);
  const melt = $derived(season === "summer" && !held ? (weather?.pile ?? 0) : 0);
  /** Where the chunks fly when he shakes the snow off: x, y, size. */
  const CHUNKS = [
    [-92, -20, 8], [-70, -52, 11], [-44, -30, 7], [-22, -68, 9], [6, -46, 6], [30, -70, 10], [52, -34, 8], [78, -50, 11], [98, -14, 7],
  ];
</script>

{#snippet antenna()}
  <!-- With a hat on, the antenna is inside it and the orb is the pompom. -->
  <g class="antenna" class:hatted={covered}>
    {#if covered}
      <Wardrobe layer="hat" {hat} {pile} />
    {:else}
      <path d="M120 70 C117 52 124 40 131 28" class="stroke" stroke-width="4.5" fill="none" stroke-linecap="round" />
    {/if}
    <circle class="orb-glow" style="transform-origin:{orb.x}px {orb.y}px" cx={orb.x} cy={orb.y} r="20" fill="url(#glow-{uid})" />
    {#if hat === "heart"}
      <path class="heart-orb" transform="translate({orb.x} {orb.y - 2}) scale(1.05)" d={HEART} />
    {:else}
      <circle cx={orb.x} cy={orb.y} r="10" fill="url(#orb-{uid})" class="stroke" stroke-width="3" />
    {/if}
  </g>
{/snippet}

<div
  class="glorp mood-{mood} {anim ? `anim-${anim}` : ''}"
  class:held
  style="--bounce:{bounce}s; --blush:{face.blush ?? 0.8}"
>
  <svg viewBox="0 0 240 240" aria-hidden="true">
    <defs>
      <radialGradient id="body-{uid}" cx="40%" cy="30%" r="78%">
        <stop offset="0" style="stop-color: var(--glorp-light)" />
        <stop offset="0.55" style="stop-color: var(--glorp-mid)" />
        <stop offset="1" style="stop-color: var(--glorp-dark)" />
      </radialGradient>
      <radialGradient id="orb-{uid}" cx="40%" cy="35%" r="70%">
        <stop offset="0" stop-color="#ffffff" />
        <stop offset="0.45" style="stop-color: var(--glorp-orb)" />
        <stop offset="1" style="stop-color: var(--glorp-dark)" />
      </radialGradient>
      <radialGradient id="glow-{uid}">
        <stop offset="0" style="stop-color: var(--glorp-orb); stop-opacity: 0.9" />
        <stop offset="1" style="stop-color: var(--glorp-orb); stop-opacity: 0" />
      </radialGradient>
      <!-- lower half only: used for half-closed "annoyed" eyes -->
      <clipPath id="lid-{uid}"><path d="M70 125 Q96 119 122 125 V160 H70 Z M170 125 Q144 119 118 125 V160 H170 Z" /></clipPath>
    </defs>

    <ellipse class="shadow" cx="120" cy="214" rx="66" ry="9" />

    <!-- not part of what starts over with each reaction: the puddle has to flow back into him -->
    {#if season === "summer"}
      <path class="puddle" class:solid={melt === 0} class:spreading={melt > 0 && melt < 0.24} style="transform:{melt > 0.2 ? `scale(${0.7 + 0.35 * melt}, ${0.35 + 0.65 * melt})` : "scale(0)"}" d="M26 214 C30 202 58 203 78 204 C110 198 150 200 172 204 C196 202 216 206 215 215 C212 226 180 222 160 226 C130 231 96 228 74 224 C50 228 24 224 26 214 Z" />
    {/if}
    {#key expression?.id}
      <g class="jump">
        <g class="melt" class:solid={melt === 0} style="transform:scale({1 + 0.17 * melt}, {1 - 0.25 * melt})">
        <g class="squish">
          {#if !covered}{@render antenna()}{/if}

          <!-- ears -->
          <g class="ear ear-l">
            <path d="M58 106 C52 82 50 60 56 42 C58 35 65 34 69 38 C81 51 93 63 101 78 Z" class="fill-mid stroke" stroke-width="4" stroke-linejoin="round" />
            <path d="M65 94 C62 78 62 62 65 52 C75 62 83 70 89 80 Z" class="fill-ear" />
            <Wardrobe layer="ear-l" pile={leaves ? 0 : pile} />
          </g>
          <g class="ear ear-r">
            <path d="M182 106 C188 82 190 60 184 42 C182 35 175 34 171 38 C159 51 147 63 139 78 Z" class="fill-mid stroke" stroke-width="4" stroke-linejoin="round" />
            <path d="M175 94 C178 78 178 62 175 52 C165 62 157 70 151 80 Z" class="fill-ear" />
            <Wardrobe layer="ear-r" pile={leaves ? 0 : pile} />
          </g>

          <!-- body -->
          <path d={BODY} fill="url(#body-{uid})" class="stroke" stroke-width="4" stroke-linejoin="round" />

          <!-- little bubbles floating inside the slime -->
          <g class="inner-bubbles">
            <g><circle cx="156" cy="188" r="5" /><circle cx="74" cy="166" r="3" /></g>
            <g><circle cx="172" cy="172" r="3" /><circle cx="70" cy="186" r="4" /></g>
            <g><circle cx="112" cy="192" r="2.5" /></g>
          </g>

          <!-- gloss -->
          <ellipse cx="82" cy="98" rx="17" ry="9" fill="#fff" opacity="0.6" transform="rotate(-32 82 98)" />
          <circle cx="104" cy="86" r="4.5" fill="#fff" opacity="0.6" />

          {#if outfit.scarf}<Wardrobe layer="scarf" scarf={outfit.scarf} />{/if}
          {#if outfit.sprout}<Wardrobe layer="sprout" {hat} bloom={weather?.bloom ?? 3} />{/if}
          {#if covered}{@render antenna()}{/if}
          {#if hat}<Wardrobe layer="brim" {hat} />{/if}
          <Wardrobe layer="snow" {hat} {pile} {leaves} />

          <g class="face" use:follows={0.5}>
            <!-- whiskers -->
            <g class="whiskers stroke" stroke-width="2.5" stroke-linecap="round" opacity="0.45">
              <path d="M58 146 L38 141" /><path d="M58 154 L37 157" />
              <path d="M182 146 L202 141" /><path d="M182 154 L203 157" />
            </g>

            <!-- brows -->
            {#if face.brows === "angry"}
              <g class="lines thick"><path d="M83 97 Q93 104 107 107" /><path d="M157 97 Q147 104 133 107" /></g>
            {:else if face.brows === "worried"}
              <g class="lines thick"><path d="M83 104 Q95 102 105 95" /><path d="M157 104 Q145 102 135 95" /></g>
            {:else if face.brows === "raised"}
              <g class="lines"><path d="M82 102 Q94 93 106 99" /><path d="M158 102 Q146 93 134 99" /></g>
            {/if}

            <!-- eyes -->
            {#if face.eyes === "normal" || face.eyes === "teary" || face.eyes === "shiny"}
              <g class="eyes" use:follows={0.6}>
                <g class="eye">
                  {#each EYES as x (x)}
                    <ellipse cx={x} cy="128" rx="16" ry="19" class="fill-eye" />
                    <circle cx={x - 5} cy="120" r={face.eyes === "normal" ? 6 : 7.5} fill="#fff" />
                    <circle cx={x + 5} cy="134" r={face.eyes === "normal" ? 2.6 : 3.6} fill="#fff" />
                    {#if face.eyes !== "normal"}<circle cx={x + 6} cy="121" r="2" fill="#fff" />{/if}
                  {/each}
                </g>
                {#if face.eyes === "teary"}
                  {#each EYES as x (x)}
                    <path class="welling" d="M{x - 14} 137 Q{x - 7} 133 {x} 137 Q{x + 7} 141 {x + 14} 137 A16 19 0 0 1 {x - 14} 137 Z" />
                    <circle cx={x + 4} cy="142" r="1.8" fill="#fff" />
                  {/each}
                {/if}
              </g>
            {:else if face.eyes === "wide"}
              <g class="eyes" use:follows={0.6}>
                {#each EYES as x (x)}
                  <ellipse cx={x} cy="126" rx="18.5" ry="23" class="fill-eye" />
                  <circle cx={x - 5} cy="115" r="8" fill="#fff" />
                  <circle cx={x + 6} cy="136" r="4.2" fill="#fff" />
                  <circle cx={x + 8.5} cy="121" r="2.2" fill="#fff" />
                {/each}
              </g>
            {:else if face.eyes === "happy"}
              <g class="lines thick"><path d="M82 132 Q96 114 110 132" /><path d="M130 132 Q144 114 158 132" /></g>
            {:else if face.eyes === "closed"}
              <g class="lines thick"><path d="M83 126 Q96 141 109 126" /><path d="M131 126 Q144 141 157 126" /></g>
            {:else if face.eyes === "wink"}
              <g class="eyes" use:follows={0.6}>
                <ellipse cx="96" cy="128" rx="16" ry="19" class="fill-eye" />
                <circle cx="91" cy="120" r="6" fill="#fff" /><circle cx="101" cy="134" r="2.6" fill="#fff" />
              </g>
              <g class="lines thick"><path d="M130 130 Q144 118 158 130" /></g>
            {:else if face.eyes === "squint"}
              <g class="lines squeezed"><path d="M86 117 Q97 121 107 128 Q97 135 86 139" /><path d="M154 117 Q143 121 133 128 Q143 135 154 139" /></g>
            {:else if face.eyes === "annoyed"}
              <g clip-path="url(#lid-{uid})">
                {#each EYES as x (x)}
                  <ellipse cx={x} cy="128" rx="16" ry="19" class="fill-eye" />
                  <circle cx={x - 5} cy="129" r="4.2" fill="#fff" />
                  <circle cx={x + 5} cy="137" r="2.4" fill="#fff" />
                {/each}
              </g>
              <g class="lines lids"><path d="M79 124 Q96 119 113 124" /><path d="M161 124 Q144 119 127 124" /></g>
            {:else if face.eyes === "dots"}
              <g class="eyes" use:follows={0.6}>
                {#each EYES as x (x)}
                  <ellipse cx={x} cy="130" rx="8" ry="9.5" class="fill-eye" />
                  <circle cx={x - 2.5} cy="126" r="2.8" fill="#fff" />
                {/each}
              </g>
            {:else if face.eyes === "heart"}
              <g class="eyes" use:follows={0.6}>
                {#each EYES as x (x)}
                  <g transform="translate({x} 125) scale(1.18)">
                    <g class="heart-eye">
                      <path d={HEART} />
                      <ellipse cx="-6.5" cy="-2.5" rx="3.4" ry="2.6" transform="rotate(-30 -6.5 -2.5)" />
                    </g>
                  </g>
                {/each}
              </g>
            {:else if face.eyes === "star"}
              <!-- the stars shine inside his own big eyes, so he still looks like himself -->
              <g class="eyes" use:follows={0.6}>
                {#each EYES as x (x)}
                  <ellipse cx={x} cy="128" rx="17" ry="20" class="fill-eye" />
                  {#if !shaded}<g transform="translate({x} 129)"><path class="star-eye" d={STAR} /></g>{/if}
                  <circle cx={x - 7} cy="117" r="3.6" fill="#fff" />
                {/each}
              </g>
            {:else if face.eyes === "spiral"}
              <g class="eyes" use:follows={0.6}>
                {#each EYES as x (x)}
                  <ellipse cx={x} cy="128" rx="17" ry="20" class="fill-eye" />
                  <g transform="translate({x} 128)">
                    <path class="spiral" d="M0 0 a2.5 2.5 0 0 1 5 0 a5 5 0 0 1 -10 0 a7.5 7.5 0 0 1 15 0 a10 10 0 0 1 -19 4" />
                  </g>
                {/each}
              </g>
            {/if}

            <!-- blush -->
            {#each [76, 164] as x (x)}
              <g transform="translate({x} 154)">
                <ellipse class="blush" rx={fx.has("blushlines") ? 13 : 11} ry={fx.has("blushlines") ? 8 : 6.5} />
                {#if fx.has("blushlines")}<path class="blushlines" d="M-4.2 -3.4 L-7.4 3.4 M1.6 -3.4 L-1.6 3.4 M7.4 -3.4 L4.2 3.4" />{/if}
              </g>
            {/each}
            {#if face.eyes === "teary" && !fx.has("tears")}
              <path class="welling rolling" d="M80 139 Q73 149 78 153 Q84 154 84 147 Z M160 139 Q167 149 162 153 Q156 154 156 147 Z" />
            {/if}

            <!-- mouth -->
            {#if face.mouth === "open"}
              <path d="M106 149 Q113 155 120 150 Q127 155 134 149 Q134 168 120 168 Q106 168 106 149 Z" class="maw" />
              <path d="M111 162 Q120 154 129 162 Q125 167.5 120 167.5 Q115 167.5 111 162 Z" class="fill-blush" />
            {:else if face.mouth === "scream"}
              <path d="M103 148 Q111.5 155 120 149.5 Q128.5 155 137 148 Q138 178 120 178 Q102 178 103 148 Z" class="maw" />
              <path d="M108.5 169 Q120 157 131.5 169 Q127 177.5 120 177.5 Q113 177.5 108.5 169 Z" class="fill-blush" />
            {:else if face.mouth === "yell"}
              <path d="M103 162 Q104 150 113 147 Q117 146.5 120 150 Q123 146.5 127 147 Q136 150 137 162 Q137.5 169.5 130 170 Q120 171 110 170 Q102.5 169.5 103 162 Z" class="maw" />
              <path d="M108.5 168.5 Q111 160.5 120 160.5 Q129 160.5 131.5 168.5 Q120 170.5 108.5 168.5 Z" class="fill-blush" />
            {:else if face.mouth === "yawn"}
              <ellipse cx="120" cy="162" rx="11" ry="13.5" class="maw" />
              <path d="M111.5 167 Q120 160 128.5 167 Q126 175 120 175 Q114 175 111.5 167 Z" class="fill-blush" />
            {:else if face.mouth === "o"}
              <ellipse cx="120" cy="158" rx="7.5" ry="9.5" class="fill-eye" />
              <ellipse cx="120" cy="163.5" rx="4.5" ry="3" class="fill-blush" />
            {:else if face.mouth === "small"}
              <path d="M114 151 Q117 155 120 151 Q123 155 126 151" class="mouth" />
            {:else if face.mouth === "wavy"}
              <path d="M106 153 Q111 148 116 153 Q120 158 124 153 Q129 148 134 153" class="mouth" />
            {:else if face.mouth === "frown"}
              <path d="M108 158 Q114 149.5 120 154.5 Q126 149.5 132 158" class="mouth" />
            {:else if face.mouth === "flat"}
              <path d="M112 153 L128 153" class="mouth" />
            {:else if face.mouth === "grin"}
              <path d="M104 148 Q111 161 120 153 Q129 161 136 148" class="mouth" />
            {:else if face.mouth === "tongue"}
              <path d="M115 152 Q115 164 120 164 Q125 164 125 152 Z" class="fill-blush stroke-eye" stroke-width="2" />
              <path d="M110 150 Q115 157 120 151 Q125 157 130 150" class="mouth" />
            {:else if face.mouth === "smirk"}
              <path d="M110 153 Q115 159 120 153 Q128 159 132 147" class="mouth" />
            {:else if face.mouth === "kiss"}
              <path d="M117 144 Q126 147 119 151 Q126 154 117 158" class="mouth" />
            {:else}
              <path d="M110 150 Q115 157 120 151 Q125 157 130 150" class="mouth" />
            {/if}
            {#if outfit.glasses || outfit.nose}<Wardrobe layer="face" glasses={outfit.glasses} nose={outfit.nose} down={mood === "clicking"} />{/if}
          </g>

          {#if hat === "helmet" || outfit.box}<Wardrobe layer="front" {hat} box={outfit.box} />{/if}

          {#if fx.has("sweat")}
            <path class="sweat" d="M180 100 Q188 112 184 118 Q178 122 175 116 Q174 110 180 100 Z" />
          {/if}
          {#if fx.has("tears")}
            <ellipse class="tear t1" cx="84" cy="146" rx="4" ry="5.5" />
            <ellipse class="tear t2" cx="156" cy="146" rx="4" ry="5.5" />
          {/if}
          {#if fx.has("anger")}
            <g transform="translate(176 92)">
              <path class="anger" d="M-9 -3 Q-3 -3 -3 -9 M3 -9 Q3 -3 9 -3 M9 3 Q3 3 3 9 M-3 9 Q-3 3 -9 3" />
            </g>
          {/if}
          {#if fx.has("droplets")}
            <circle class="drop d1" cx="120" cy="158" r="4" />
            <circle class="drop d2" cx="120" cy="158" r="3" />
            <circle class="drop d3" cx="120" cy="158" r="3.5" />
          {/if}
        </g>
        </g>
      </g>
    {/key}

    <Wardrobe layer="drift" {pile} {leaves} />

    <!-- effects around glorp, apart from him so they can fade while he's already doing the next thing -->
    {#key expression?.id}
      <g out:fade={{ duration: 300 }}>
      {#if fx.has("sparkles")}
        <g class="sparkles" out:fade={{ duration: 300 }}>
          <g transform="translate(30 90)"><path class="spark s1" d={SPARK} /></g>
          <g transform="translate(212 110)"><path class="spark s2" d={SPARK} /></g>
          <g transform="translate(196 50) scale(0.7)"><path class="spark s3" d={SPARK} /></g>
          <g transform="translate(44 40) scale(0.7)"><path class="spark s4" d={SPARK} /></g>
        </g>
      {/if}
      {#if fx.has("zzz")}
        <g class="zzz" out:fade={{ duration: 300 }}>
          <text x="178" y="70" class="z z1">z</text>
          <text x="192" y="52" class="z z2">z</text>
          <text x="206" y="34" class="z z3">Z</text>
        </g>
      {/if}
      {#if fx.has("hearts")}
        <g class="hearts" out:fade={{ duration: 300 }}>
          <g transform="translate(40 76) scale(0.55)"><path class="heart h1" d={HEART} /></g>
          <g transform="translate(202 86) scale(0.45)"><path class="heart h2" d={HEART} /></g>
          <g transform="translate(186 40) scale(0.35)"><path class="heart h3" d={HEART} /></g>
        </g>
      {/if}
      {#if fx.has("notes")}
        <g class="notes" out:fade={{ duration: 300 }}>
          <text x="182" y="76" class="note n1">♪</text>
          <text x="40" y="70" class="note n2">♫</text>
          <text x="200" y="44" class="note n3">♪</text>
        </g>
      {/if}
      {#if fx.has("question")}
        <text x="190" y="72" class="mark question" out:fade={{ duration: 200 }}>?</text>
      {/if}
      {#if fx.has("exclaim")}
        <text x="186" y="70" class="mark exclaim" out:fade={{ duration: 200 }}>!</text>
      {/if}
      {#if fx.has("dizzy")}
        <g transform="translate(120 46) scale(1 0.35)" out:fade={{ duration: 300 }}>
          <g class="orbit">
            <g transform="translate(-48 0)"><path class="orbit-star" d={STAR} /></g>
            <g transform="translate(48 0)"><path class="orbit-star" d={STAR} /></g>
            <g transform="translate(0 48)"><path class="orbit-star" d={STAR} /></g>
          </g>
        </g>
      {/if}
      </g>
    {/key}

    {#if weather?.turbo && leaves}
      <g transition:fade={{ duration: 450 }} transform="translate(120 128) scale(1 0.36)">
        <g class="orbit whirl">
          {#each LEAF_COLORS as c, i (c)}
            <path d={LEAF} style="fill:{c}" transform="rotate({i * 72}) translate(0 -112) rotate({i * 50}) scale(1.3 3)" />
          {/each}
        </g>
      </g>
    {/if}
    {#if weather?.turbo && season === "winter"}
      <g class="steam" out:fade={{ duration: 450 }}>
        <path d="M74 62 q-9 -9 0 -18 t0 -18" /><path d="M120 54 q-9 -9 0 -18 t0 -18" /><path d="M166 62 q-9 -9 0 -18 t0 -18" />
      </g>
    {/if}
    {#if weather && weather.shaken > 0}
      {#key weather.shaken}
        {#if weather.chunk > 1.05 && (leaves || season === "winter")}<DugOut pile={weather.chunk} {leaves} />{/if}
        <g class="chunks" style="--chunk:{0.55 + 0.5 * weather.chunk}">
          {#each CHUNKS as [x, y, size], i (i)}
            {#if season === "winter"}
              <circle class="bit" cx={120 + x * 0.35} cy="58" r={size} style="--dx:{x}px; --dy:{y}px" />
            {:else if season === "summer"}
              <circle class="bit goo" cx={120 + x * 0.6} cy="150" r={size * 0.8} style="--dx:{x}px; --dy:{y}px" />
            {:else}
              <g class="bit" style="--dx:{x * 1.2}px; --dy:{y}px">
                <path
                  d={leaves ? LEAF : PETAL}
                  class={leaves ? "leaf-bit" : "petal-bit"}
                  style={leaves ? `fill:${LEAF_COLORS[i % 5]}` : ""}
                  transform="translate({120 + x * 0.35} {leaves ? 62 : 150}) rotate({x * 3}) scale({size / 7})"
                />
              </g>
            {/if}
          {/each}
        </g>
      {/key}
    {/if}
  </svg>
</div>

<style>
  .glorp {
    width: 100%;
    height: 100%;
    /* Without a layer of its own, the browser repaints all his parts whenever one of them moves. */
    will-change: transform;
  }
  svg {
    width: 100%;
    height: 100%;
    overflow: visible;
    pointer-events: none; /* the button around him takes the mouse */
  }
  svg * {
    transform-box: view-box;
  }

  .stroke {
    stroke: var(--glorp-outline);
  }
  .stroke-eye {
    stroke: var(--glorp-eye);
  }
  .fill-mid {
    fill: var(--glorp-mid);
  }
  .fill-ear {
    fill: var(--glorp-ear);
  }
  .fill-eye {
    fill: var(--glorp-eye);
  }
  .fill-blush {
    fill: var(--glorp-blush);
  }
  .mouth {
    fill: none;
    stroke: var(--glorp-eye);
    stroke-width: 3.5;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .lines path {
    fill: none;
    stroke: var(--glorp-eye);
    stroke-width: 4.5;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  .lines.thick path {
    stroke-width: 6;
  }
  .lines.squeezed path {
    stroke-width: 7.5;
  }
  .lines.lids path {
    stroke-width: 5.5;
  }
  .maw {
    fill: var(--glorp-eye);
    stroke: var(--glorp-eye);
    stroke-width: 3;
    stroke-linejoin: round;
  }
  .blushlines {
    fill: none;
    stroke: #e0527c;
    stroke-width: 2.6;
    stroke-linecap: round;
  }
  .blush {
    fill: var(--glorp-blush);
    opacity: var(--blush);
    transition: opacity 0.3s;
  }
  .welling {
    fill: #a8e2ff;
  }
  .welling.rolling {
    stroke: #5aaedb;
    stroke-width: 1.6;
  }
  .heart-eye {
    transform-box: fill-box;
    transform-origin: center;
    animation: heartbeat 0.7s ease-in-out infinite;
  }
  .heart-eye path {
    fill: #ff4f8b;
    stroke: var(--glorp-eye);
    stroke-width: 2;
  }
  .heart-eye ellipse {
    fill: #fff;
  }
  .star-eye {
    fill: #ffe45c;
    stroke: #ffe45c;
    stroke-width: 2.5;
    stroke-linejoin: round;
    transform-box: view-box;
    transform-origin: 0 0;
    animation: twinkle-eye 1.2s ease-in-out infinite;
  }
  .spiral {
    fill: none;
    stroke: var(--glorp-light);
    stroke-width: 3;
    stroke-linecap: round;
    transform-box: view-box;
    transform-origin: 0 0;
    animation: spin360 0.9s linear infinite;
  }
  .shadow {
    fill: rgb(var(--shadow) / 0.16);
    transform-origin: 120px 214px;
  }
  .sweat {
    fill: #9fdcff;
    stroke: #5aa9dc;
    stroke-width: 2;
    animation: drip 1.4s ease-in infinite;
  }
  .tear {
    fill: #9fdcff;
    stroke: #5aa9dc;
    stroke-width: 1.5;
    animation: drip 1.1s ease-in infinite;
  }
  .t2 {
    animation-delay: 0.4s;
  }
  .anger {
    fill: none;
    stroke: #ff4f6d;
    stroke-width: 3.5;
    stroke-linecap: round;
    transform-box: fill-box;
    transform-origin: center;
    animation: pulse 0.6s ease-in-out infinite;
  }
  .drop {
    fill: var(--glorp-light);
    stroke: var(--glorp-outline);
    stroke-width: 1.5;
    opacity: 0;
  }
  .d1 {
    animation: splash-1 0.7s ease-out forwards;
  }
  .d2 {
    animation: splash-2 0.7s ease-out 0.05s forwards;
  }
  .d3 {
    animation: splash-3 0.7s ease-out 0.1s forwards;
  }

  /* --- base layers --- */
  .jump,
  .squish {
    transform-origin: 120px 208px;
    transition: transform 0.18s ease-out;
  }
  .eye {
    transform-origin: 120px 128px;
    animation: blink 5.5s infinite;
  }
  .antenna {
    transform-origin: 120px 70px;
    animation: sway-antenna 3s ease-in-out infinite;
  }
  .orb-glow {
    animation: glow 2.4s ease-in-out infinite;
  }
  .ear-l {
    transform-origin: 70px 100px;
    animation: twitch-l 7s ease-in-out infinite;
  }
  .ear-r {
    transform-origin: 170px 100px;
    animation: twitch-r 9s ease-in-out infinite 1.5s;
  }
  .inner-bubbles g {
    fill: var(--glorp-light);
    opacity: 0.7;
    animation: rise 5s linear infinite;
  }
  .inner-bubbles g:nth-child(2) {
    animation-duration: 6.5s;
    animation-delay: -2s;
  }
  .inner-bubbles g:nth-child(3) {
    animation-duration: 4.4s;
    animation-delay: -1s;
  }

  /* --- moods (ongoing) --- */
  .mood-idle .squish,
  .mood-sad .squish {
    animation: breathe 3.4s ease-in-out infinite;
  }
  .mood-countdown .jump {
    animation: shiver 0.14s linear infinite;
  }
  .mood-countdown .antenna {
    animation-duration: 0.5s;
  }
  .mood-clicking .jump {
    animation: hop-loop var(--bounce) ease-in-out infinite;
  }
  .mood-clicking .squish {
    animation: squash var(--bounce) ease-in-out infinite;
  }
  .mood-clicking .shadow {
    animation: shadow var(--bounce) ease-in-out infinite;
  }
  .mood-clicking .antenna {
    animation: wiggle calc(var(--bounce) * 2) ease-in-out infinite;
  }
  .mood-clicking .orb-glow {
    animation-duration: var(--bounce);
  }
  .mood-celebrate .jump {
    animation: celebrate 0.55s cubic-bezier(0.3, 0, 0.4, 1) infinite;
  }
  .mood-celebrate .squish {
    animation: squash 0.55s ease-in-out infinite;
  }
  .mood-celebrate .shadow {
    animation: shadow 0.55s ease-in-out infinite;
  }
  .mood-sleepy .squish {
    animation: snooze 4.6s ease-in-out infinite;
  }
  .mood-sleepy .antenna {
    animation: droop 4.6s ease-in-out infinite;
  }
  .mood-sleepy .orb-glow {
    opacity: 0.25;
    animation: none;
  }
  .mood-sad .antenna {
    transform: rotate(-18deg);
    animation: none;
  }

  /* --- one-off reaction animations (override the mood's) --- */
  .anim-poke .squish {
    animation: poke 0.7s cubic-bezier(0.2, 0.9, 0.3, 1.4);
  }
  .anim-jiggle .squish {
    animation: jiggle 0.9s ease-in-out;
  }
  .anim-shiver .jump {
    animation: shiver 0.1s linear 10;
  }
  .anim-spin .jump {
    transform-origin: 120px 138px;
    animation: spin-hop 0.85s cubic-bezier(0.3, 0, 0.3, 1);
  }
  .anim-hop .jump {
    animation: hop-once 0.55s cubic-bezier(0.3, 0, 0.4, 1);
  }
  .anim-hop .squish {
    animation: squash 0.55s ease-in-out;
  }
  .anim-tilt .jump {
    animation: tilt 2.4s ease-in-out forwards;
  }
  .anim-nod .jump {
    animation: nod 0.9s ease-in-out;
  }
  .anim-shake .jump {
    animation: shake 0.7s ease-in-out;
  }
  .anim-melt .squish {
    animation: melt 1.8s ease-in-out;
  }
  .anim-sway .jump {
    animation: sway 1.4s ease-in-out infinite;
  }
  .anim-boing .squish {
    animation: boing 0.9s cubic-bezier(0.2, 0.9, 0.3, 1.3);
  }
  .anim-boing .jump {
    animation: hop-once 0.6s cubic-bezier(0.3, 0, 0.4, 1);
  }
  .anim-stretch .squish {
    animation: stretch 1.6s ease-in-out;
  }
  .anim-sway .antenna,
  .anim-jiggle .antenna {
    animation: wiggle 0.6s ease-in-out infinite;
  }

  /* A hat only rocks a little, or it would come off its trim. */
  .glorp .antenna.hatted {
    animation-name: sway-hat;
    transform: none;
  }

  /* --- being squeezed (mouse held down) --- */
  .held .jump,
  .held .squish,
  .held .shadow {
    animation: none;
  }
  .held .squish {
    transform: scale(1.16, 0.8);
  }
  .held .antenna {
    animation: wiggle 0.25s ease-in-out infinite;
  }

  /* --- effects --- */
  .spark {
    fill: var(--glorp-orb);
    stroke: var(--glorp-outline);
    stroke-width: 1.2;
    transform-box: fill-box;
    transform-origin: center;
    animation: twinkle 0.9s ease-in-out infinite;
  }
  .s2 { animation-delay: -0.3s; }
  .s3 { animation-delay: -0.6s; }
  .s4 { animation-delay: -0.45s; }

  .z {
    font-family: var(--font-display);
    font-weight: 700;
    fill: var(--text-soft);
    font-size: 16px;
    animation: zfloat 3s ease-in-out infinite;
    opacity: 0;
  }
  .z2 { animation-delay: 1s; font-size: 20px; }
  .z3 { animation-delay: 2s; font-size: 24px; }

  .heart {
    fill: var(--glorp-blush);
    stroke: #fff;
    stroke-width: 2;
    animation: float-up 1.4s ease-out infinite;
    transform-box: fill-box;
    transform-origin: center;
    opacity: 0;
  }
  .h2 { animation-delay: 0.35s; }
  .h3 { animation-delay: 0.7s; }

  .note {
    font-size: 22px;
    font-weight: 700;
    fill: var(--text-soft);
    animation: float-up 1.6s ease-out infinite;
    transform-box: fill-box;
    transform-origin: center;
    opacity: 0;
  }
  .n2 { animation-delay: 0.5s; }
  .n3 { animation-delay: 1s; }

  .mark {
    font-family: var(--font-display);
    font-weight: 700;
    font-size: 34px;
    transform-box: fill-box;
    transform-origin: center bottom;
    animation: pop-in 0.4s cubic-bezier(0.34, 1.8, 0.5, 1);
  }
  .question {
    fill: var(--accent-2);
    animation: pop-in 0.4s cubic-bezier(0.34, 1.8, 0.5, 1), bob 1.2s ease-in-out 0.4s infinite;
  }
  .exclaim {
    fill: var(--stop);
  }

  .heart-orb {
    fill: #ff4f8b;
    stroke: #a8265a;
    stroke-width: 2.6;
  }
  /* Melting goes in tiny bits, second by second, so only coming back needs a soft change. */
  .melt {
    transform-origin: 120px 212px;
  }
  .melt.solid {
    transition: transform 0.25s ease-in-out;
  }
  .puddle {
    fill: var(--glorp-mid);
    stroke: var(--glorp-outline);
    stroke-width: 4;
    transform-origin: 120px 212px;
  }
  .puddle.spreading {
    transition: transform 1s ease-in-out;
  }
  .puddle.solid {
    transition: transform 0.3s ease-in-out;
  }
  .whirl {
    animation-duration: 0.8s;
  }
  .whirl path,
  .leaf-bit {
    stroke: #8f3f1f;
    stroke-width: 1;
  }
  .petal-bit {
    fill: #ffb3d1;
    stroke: #d9709f;
    stroke-width: 1;
  }
  .chunks .bit.goo {
    fill: var(--glorp-mid);
    stroke: var(--glorp-outline);
  }
  .chunks .bit {
    fill: #fff;
    stroke: #b3cdea;
    stroke-width: 2;
    opacity: 0;
    transform-box: fill-box;
    transform-origin: center;
    animation: fling 0.85s cubic-bezier(0.2, 0.6, 0.6, 1) forwards;
  }
  .steam path {
    fill: none;
    stroke: #fff;
    stroke-width: 6;
    stroke-linecap: round;
    opacity: 0;
    animation: steam 1.1s ease-out infinite;
  }
  .steam path:nth-child(2) { animation-delay: -0.4s; }
  .steam path:nth-child(3) { animation-delay: -0.75s; }

  .orbit {
    animation: spin360 1.1s linear infinite;
    transform-origin: 0 0;
  }
  .orbit-star {
    fill: var(--glorp-orb);
    stroke: var(--glorp-outline);
    stroke-width: 2;
  }

  /* --- keyframes --- */
  @keyframes breathe {
    0%, 100% { transform: scale(1, 1); }
    50% { transform: scale(1.03, 0.97); }
  }
  @keyframes snooze {
    0%, 100% { transform: scale(1.02, 0.95); }
    50% { transform: scale(1.06, 0.91); }
  }
  @keyframes blink {
    0%, 92%, 100% { transform: scaleY(1); }
    94% { transform: scaleY(0.08); }
    96% { transform: scaleY(1); }
  }
  @keyframes sway-antenna {
    0%, 100% { transform: rotate(-5deg); }
    50% { transform: rotate(6deg); }
  }
  @keyframes sway-hat {
    0%, 100% { transform: rotate(-2.5deg); }
    50% { transform: rotate(2.5deg); }
  }
  @keyframes wiggle {
    0%, 100% { transform: rotate(-14deg); }
    50% { transform: rotate(14deg); }
  }
  @keyframes droop {
    0%, 100% { transform: rotate(-24deg); }
    50% { transform: rotate(-28deg); }
  }
  @keyframes glow {
    0%, 100% { opacity: 0.35; transform: scale(0.85); }
    50% { opacity: 0.9; transform: scale(1.15); }
  }
  @keyframes twitch-l {
    0%, 90%, 100% { transform: rotate(0); }
    93% { transform: rotate(-9deg); }
    96% { transform: rotate(3deg); }
  }
  @keyframes twitch-r {
    0%, 88%, 100% { transform: rotate(0); }
    91% { transform: rotate(9deg); }
    94% { transform: rotate(-3deg); }
  }
  @keyframes rise {
    0% { transform: translateY(0); opacity: 0; }
    15% { opacity: 0.7; }
    100% { transform: translateY(-90px); opacity: 0; }
  }
  @keyframes shiver {
    0%, 100% { transform: translateX(-1.4px); }
    50% { transform: translateX(1.4px); }
  }
  @keyframes hop-loop {
    0%, 100% { transform: translateY(0); }
    50% { transform: translateY(-12px); }
  }
  @keyframes hop-once {
    0%, 100% { transform: translateY(0); }
    45% { transform: translateY(-26px); }
  }
  @keyframes squash {
    0%, 100% { transform: scale(1.08, 0.9); }
    35% { transform: scale(0.97, 1.04); }
    50% { transform: scale(0.96, 1.05); }
    80% { transform: scale(1.01, 0.99); }
  }
  @keyframes shadow {
    0%, 100% { transform: scale(1.05); opacity: 1; }
    50% { transform: scale(0.8); opacity: 0.6; }
  }
  @keyframes celebrate {
    0%, 100% { transform: translateY(0) rotate(0); }
    50% { transform: translateY(-24px) rotate(-4deg); }
  }
  @keyframes poke {
    0% { transform: scale(1, 1); }
    25% { transform: scale(1.16, 0.82); }
    60% { transform: scale(0.95, 1.06); }
    100% { transform: scale(1, 1); }
  }
  @keyframes jiggle {
    0%, 100% { transform: scale(1, 1); }
    15% { transform: scale(1.1, 0.9); }
    30% { transform: scale(0.92, 1.08); }
    45% { transform: scale(1.06, 0.95); }
    60% { transform: scale(0.97, 1.03); }
    75% { transform: scale(1.02, 0.98); }
  }
  @keyframes spin-hop {
    0% { transform: translateY(0) rotate(0); }
    40% { transform: translateY(-30px) rotate(180deg); }
    80% { transform: translateY(-4px) rotate(360deg); }
    100% { transform: translateY(0) rotate(360deg); }
  }
  @keyframes tilt {
    0% { transform: rotate(0); }
    15%, 85% { transform: rotate(-9deg); }
    100% { transform: rotate(0); }
  }
  @keyframes nod {
    0%, 100% { transform: translateY(0); }
    25%, 75% { transform: translateY(5px); }
    50% { transform: translateY(0); }
  }
  @keyframes shake {
    0%, 100% { transform: rotate(0); }
    15%, 55% { transform: rotate(-8deg); }
    35%, 75% { transform: rotate(8deg); }
  }
  @keyframes melt {
    0%, 100% { transform: scale(1, 1); }
    35%, 65% { transform: scale(1.22, 0.7); }
  }
  @keyframes sway {
    0%, 100% { transform: rotate(-5deg); }
    50% { transform: rotate(5deg); }
  }
  @keyframes boing {
    0% { transform: scale(1.16, 0.8); }
    30% { transform: scale(0.88, 1.16); }
    55% { transform: scale(1.06, 0.94); }
    80% { transform: scale(0.98, 1.02); }
    100% { transform: scale(1, 1); }
  }
  @keyframes stretch {
    0%, 100% { transform: scale(1, 1); }
    40%, 70% { transform: scale(0.9, 1.14); }
  }
  @keyframes twinkle {
    0%, 100% { transform: scale(0.4) rotate(0deg); opacity: 0.3; }
    50% { transform: scale(1.1) rotate(45deg); opacity: 1; }
  }
  @keyframes twinkle-eye {
    0%, 100% { transform: scale(1) rotate(0deg); }
    50% { transform: scale(1.08) rotate(12deg); }
  }
  @keyframes heartbeat {
    0%, 100% { transform: scale(1); }
    40% { transform: scale(1.18); }
  }
  @keyframes spin360 {
    to { transform: rotate(360deg); }
  }
  @keyframes pulse {
    0%, 100% { transform: scale(0.85); }
    50% { transform: scale(1.15); }
  }
  @keyframes zfloat {
    0% { transform: translate(0, 8px); opacity: 0; }
    30% { opacity: 1; }
    100% { transform: translate(10px, -14px); opacity: 0; }
  }
  @keyframes float-up {
    0% { transform: translateY(0) scale(0.4); opacity: 0; }
    30% { opacity: 1; transform: translateY(-8px) scale(1.1); }
    100% { transform: translateY(-36px) scale(1); opacity: 0; }
  }
  @keyframes drip {
    0% { transform: translateY(0); opacity: 1; }
    100% { transform: translateY(14px); opacity: 0; }
  }
  @keyframes pop-in {
    0% { transform: scale(0); }
    100% { transform: scale(1); }
  }
  @keyframes bob {
    0%, 100% { transform: translateY(0) rotate(-6deg); }
    50% { transform: translateY(-5px) rotate(6deg); }
  }
  @keyframes fling {
    0% { transform: translate(0, 0) scale(var(--chunk)); opacity: 1; }
    45% { transform: translate(calc(var(--dx) * 0.7), var(--dy)) scale(var(--chunk)); opacity: 1; }
    100% { transform: translate(var(--dx), 110px) scale(calc(var(--chunk) * 0.6)); opacity: 0; }
  }
  @keyframes steam {
    0% { transform: translateY(12px); opacity: 0; }
    35% { opacity: 0.85; }
    100% { transform: translateY(-26px); opacity: 0; }
  }
  @keyframes splash-1 {
    0% { transform: translate(0, 0); opacity: 1; }
    100% { transform: translate(-46px, 10px); opacity: 0; }
  }
  @keyframes splash-2 {
    0% { transform: translate(0, 0); opacity: 1; }
    100% { transform: translate(4px, 30px); opacity: 0; }
  }
  @keyframes splash-3 {
    0% { transform: translate(0, 0); opacity: 1; }
    100% { transform: translate(48px, 14px); opacity: 0; }
  }

  @media (prefers-reduced-motion: reduce) {
    .glorp :global(*) {
      animation-duration: 0.01ms !important;
      animation-iteration-count: 1 !important;
    }
  }
</style>
