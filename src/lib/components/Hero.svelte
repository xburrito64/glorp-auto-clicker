<script lang="ts">
  import { untrack } from "svelte";
  import { scale } from "svelte/transition";
  import type { Expression, Reaction } from "$lib/expression";
  import { isDark, type Outfit, type Theme, type Weather } from "$lib/themes";
  import type { Phase } from "$lib/seasons/sky";
  import type { SpecialDay } from "$lib/seasons/calendar";
  import { growLines, rainbowLines, rainLines } from "$lib/seasons/spring";
  import type { Gift } from "$lib/seasons/winter";
  import AutumnScene from "$lib/scenes/AutumnScene.svelte";
  import SpringScene from "$lib/scenes/SpringScene.svelte";
  import SummerScene from "$lib/scenes/SummerScene.svelte";
  import WinterScene from "$lib/scenes/WinterScene.svelte";
  import Upgrade from "$lib/scenes/Upgrade.svelte";
  import Festive from "$lib/scenes/Festive.svelte";
  import type { Mood } from "$lib/types";
  import { Gaze } from "$lib/gaze";
  import { keep, recall } from "$lib/keep";

  let {
    theme,
    phase,
    special,
    asking,
    answers,
    travel,
    mood,
    cps,
    speech,
    expression,
    pulse,
    onpoke,
    onpet,
    onsqueeze,
    year,
    gifts,
    giftsWaiting,
    onunpack,
    onsay,
    onanswer,
  }: {
    theme: Theme;
    phase: Phase;
    /** The special day he's dressed up for. */
    special: SpecialDay | null;
    /** He's waiting for a yes or no. */
    asking: boolean;
    answers: [yes: string, no: string];
    /** During an update: beamed up, not here yet, the new one coming down, or the old one coming back. */
    travel: "up" | "gone" | "down" | "back" | null;
    mood: Mood;
    cps: number;
    speech: string;
    expression: Expression | null;
    /** Increments whenever new clicks happened, to spawn little click rings. */
    pulse: number;
    /** Covered: snow or leaves lay on him, or he had melted, and it all came off. */
    onpoke: (covered: boolean) => void;
    /** Mouse rubbed back and forth over the mascot. */
    onpet: () => void;
    /** "long" fires while still held; "release" when a long squeeze is let go. */
    onsqueeze: (phase: "long" | "release") => void;
    /** This year, for birthdays. */
    year: number;
    /** Christmas: what's been unpacked, and how many presents are still closed. */
    gifts: Gift[];
    giftsWaiting: number;
    onunpack: (gift: Gift | null) => void;
    /** Something in the scene gives him something to say. */
    onsay: (r: Reaction) => void;
    onanswer: (yes: boolean) => void;
  } = $props();

  // ---- squeezing: hold the mouse down on the mascot
  const LONG_PRESS_MS = 650;
  let held = $state(false);
  let longPress = false;
  let skipNextClick = false;
  let holdTimer: ReturnType<typeof setTimeout> | undefined;

  function pressDown(e: PointerEvent) {
    if (e.button !== 0) return;
    held = true;
    longPress = false;
    clearTimeout(holdTimer);
    holdTimer = setTimeout(() => {
      longPress = true;
      onsqueeze("long");
    }, LONG_PRESS_MS);
  }

  function pressUp() {
    if (!held) return;
    held = false;
    clearTimeout(holdTimer);
    if (longPress) {
      skipNextClick = true;
      onsqueeze("release");
      shakeOff();
    }
  }

  function clicked() {
    if (skipNextClick) {
      skipNextClick = false;
      return;
    }
    onpoke(pile > 0.45);
    shakeOff();
  }

  // ---- petting: rub the mouse left and right over the mascot
  const PET_FLIPS = 4;
  let petX = 0;
  let petDir = 0;
  let petFlips: number[] = [];
  let petCooldownUntil = 0;

  function rub(e: PointerEvent) {
    if (held || e.buttons) return;
    const dx = e.clientX - petX;
    if (Math.abs(dx) < 10) return;
    const dir = Math.sign(dx);
    const now = performance.now();
    if (petDir !== 0 && dir !== petDir) {
      petFlips = petFlips.filter((t) => now - t < 1400);
      petFlips.push(now);
      if (petFlips.length >= PET_FLIPS && now > petCooldownUntil) {
        petFlips = [];
        petCooldownUntil = now + 3500;
        onpet();
      }
    }
    petDir = dir;
    petX = e.clientX;
  }

  let stage: HTMLDivElement;
  /** Where he looks. */
  const look = new Gaze();
  let rings = $state<{ id: number; x: number }[]>([]);
  let ringId = 0;

  $effect(() => {
    if (pulse === 0) return;
    untrack(() => {
      const id = ++ringId;
      rings.push({ id, x: 30 + Math.random() * 40 });
      setTimeout(() => (rings = rings.filter((r) => r.id !== id)), 800);
    });
  });

  // The window can't be resized, so where he stands only needs measuring once.
  let box: DOMRect | undefined;
  function track(e: MouseEvent) {
    box ??= stage?.getBoundingClientRect();
    if (!box) return;
    look.aim((e.clientX - (box.left + box.width / 2)) / (box.width * 0.9), (e.clientY - (box.top + box.height * 0.55)) / (box.height * 1.2));
  }

  // ---- snow and leaves settle on him while he sits still. In summer he slowly melts instead.
  // Only you get it off him (a click, a squeeze, or starting to click): moving the mouse over him
  // wakes him up, but must never make it vanish.
  const SNOW_FULL_SECS = 70;
  const TURBO_CPS = 50;
  const season = $derived(theme.season);
  const snowing = $derived(season === "winter");
  const piles = $derived(snowing || season === "autumn" || season === "summer");
  /** Awake he only gets a little soft in the sun; the rest happens in his sleep. */
  const mostAwake = $derived(season === "summer" ? 0.5 : 1);
  const turbo = $derived(mood === "clicking" && cps >= TURBO_CPS);
  // He was out there the whole time, also while his window was gone.
  const hiddenFor = recall("left", { at: Date.now() }).at;
  let pile = $state(Math.max(recall("pile", 0), Math.min(1, (Date.now() - hiddenFor) / 1000 / SNOW_FULL_SECS)));
  $effect(() => keep("pile", pile));
  let shaken = $state(0);
  let chunk = $state(0);

  function shakeOff() {
    if (pile > 0.12) {
      chunk = pile;
      shaken += 1;
    }
    pile = 0;
  }

  $effect(() => {
    if (!piles) {
      pile = 0;
      return;
    }
    const timer = setInterval(() => {
      if (document.hidden) return;
      if (mood === "clicking") return;
      // Fast asleep, he slowly gets snowed in.
      pile = Math.max(pile, Math.min(mood === "sleepy" ? 1.6 : mostAwake, pile + 1 / SNOW_FULL_SECS));
    }, 1000);
    // He was out there the whole time you were gone.
    let hiddenAt = Date.now();
    const visibility = () => {
      if (document.hidden) hiddenAt = Date.now();
      else pile = Math.max(pile, Math.min(mostAwake, (Date.now() - hiddenAt) / 1000 / SNOW_FULL_SECS));
    };
    document.addEventListener("visibilitychange", visibility);
    return () => {
      clearInterval(timer);
      document.removeEventListener("visibilitychange", visibility);
    };
  });

  $effect(() => {
    const anim = expression?.id !== undefined ? expression.anim : undefined;
    if (anim && expression?.fx?.includes("droplets")) untrack(() => season === "spring" && sneeze());
  });

  // Woken up while buried: he'd like some help.
  let slept = false;
  $effect(() => {
    if (slept && mood === "idle") untrack(() => pile > 1.05 && theme.stuck && onsay(theme.stuck));
    slept = mood === "sleepy";
  });

  // Clicking shakes it off too, but at turbo speed he gets so hot that snow melts instead.
  $effect(() => {
    if (mood !== "clicking") return;
    const timer = setTimeout(() => {
      if (!(turbo && snowing)) shakeOff();
    }, 450);
    return () => clearTimeout(timer);
  });
  $effect(() => {
    if (!turbo || !snowing) return;
    let last = performance.now();
    let frame = requestAnimationFrame(function melt(now) {
      pile = Math.max(0, pile - Math.max(0, now - last) * 0.0004);
      last = now;
      if (pile > 0) frame = requestAnimationFrame(melt);
    });
    return () => cancelAnimationFrame(frame);
  });

  const outfit = $derived<Outfit>({
    ...theme.outfit,
    ...special?.outfit,
    ...(special?.id === "christmas" ? { nose: gifts.includes("nose"), box: gifts.includes("box") } : {}),
  });

  // ---- spring: the sprout on his head grows with the clicks and the rain, until a sneeze blows the petals off
  const GROWS_AT = [20, 60, 130];
  let growth = $state(recall("growth", 0));
  $effect(() => keep("growth", growth));
  const bloom = $derived(GROWS_AT.filter((at) => growth >= at).length);
  const flowerShows = $derived(!!outfit.sprout && !outfit.hat);

  function grow(by: number) {
    const before = bloom;
    growth = Math.min(GROWS_AT[2], growth + by);
    if (bloom > before && growLines[bloom] && flowerShows) onsay(growLines[bloom]);
  }
  $effect(() => {
    if (pulse > 0 && season === "spring") untrack(() => mood === "clicking" && grow(1));
  });
  function sneeze() {
    if (bloom < 3 || !flowerShows) return;
    chunk = 0.7;
    shaken += 1;
    growth = 0;
  }

  // A shower now and then, and a rainbow after it.
  const RAIN_MS = 22_000;
  const RAINBOW_MS = 25_000;
  let raining = $state(false);
  let rainbow = $state(false);
  $effect(() => {
    if (season !== "spring") return;
    let timer: ReturnType<typeof setTimeout>;
    const clearSky = (ms: number) => (timer = setTimeout(rain, ms));
    const rain = () => {
      if (document.hidden) return clearSky(60_000);
      raining = true;
      onsay(rainLines[Math.floor(Math.random() * rainLines.length)]);
      timer = setTimeout(stop, RAIN_MS);
    };
    const stop = () => {
      raining = false;
      grow(45);
      if (phase === "night") return clearSky(300_000);
      rainbow = true;
      if (!document.hidden && bloom < 3) onsay(rainbowLines[0]);
      timer = setTimeout(() => {
        rainbow = false;
        clearSky(240_000 + Math.random() * 180_000);
      }, RAINBOW_MS);
    };
    untrack(() => clearSky(80_000 + Math.random() * 60_000));
    return () => {
      clearTimeout(timer);
      raining = rainbow = false;
    };
  });

  // ---- special days can do things with him
  const STUNT_MS = 3000;
  let doing = $state<"beam" | "flip" | null>(null);
  function stunt(what: "beam" | "flip") {
    doing = what;
    setTimeout(() => (doing = null), STUNT_MS);
  }

  const weather = $derived<Weather | null>(season ? { season, pile, shaken, chunk, turbo, bloom } : null);

  const bubbles = [
    { l: 8, s: 14, d: 9, delay: 0 },
    { l: 22, s: 8, d: 7, delay: -3 },
    { l: 78, s: 18, d: 11, delay: -5 },
    { l: 90, s: 10, d: 8, delay: -1 },
    { l: 62, s: 7, d: 6.5, delay: -4 },
    { l: 36, s: 11, d: 10, delay: -7 },
  ];
  const stars = [
    { l: 12, t: 20 },
    { l: 84, t: 14 },
    { l: 70, t: 40 },
    { l: 26, t: 56 },
    { l: 93, t: 62 },
    { l: 5, t: 72 },
    { l: 50, t: 10 },
  ];

  const Mascot = $derived(theme.mascot);
</script>

<svelte:window onmousemove={track} />
<svelte:document onmouseleave={() => look.aim(0, 0)} />

<div class="hero" class:beaming={doing === "beam"} class:flipped={doing === "flip"} class:going={travel === "up"} class:gone={travel === "gone"} class:coming={travel === "down" || travel === "back"}>
  <div class="world">
  {#if isDark(theme, phase)}
    <!-- They twinkle in three groups, but each on its own small layer: one the size of the sky costs far more to draw. -->
    {#each stars as s, i (s.l)}
      <span class="star" style="left:{s.l}%; top:{s.t}%; animation-duration:{[2.4, 3.1, 2.8][i % 3]}s; animation-delay:{(i % 3) * -0.9}s"></span>
    {/each}
  {/if}
  {#if snowing}
    <WinterScene {phase} day={special?.id ?? null} say={onsay} onsplat={() => (pile = Math.max(pile, 0.75))} />
  {:else if season === "spring"}
    <SpringScene {phase} day={special?.id ?? null} say={onsay} {raining} {rainbow} />
  {:else if season === "summer"}
    <SummerScene {phase} day={special?.id ?? null} say={onsay} />
  {:else if season === "autumn"}
    <AutumnScene {phase} day={special?.id ?? null} say={onsay} />
  {:else}
    {#each bubbles as b, i (i)}
      <span class="bubble" style="left:{b.l}%; width:{b.s}px; height:{b.s}px; animation-duration:{b.d}s; animation-delay:{b.delay}s"></span>
    {/each}
  {/if}
  {#if special}
    {#key special.id}<Festive day={special.id} {phase} {season} say={onsay} lit={pulse} clicking={mood === "clicking"} {year} {gifts} {giftsWaiting} {onunpack} {stunt} />{/key}
  {/if}

  {#if travel && travel !== "gone"}<Upgrade way={travel} />{/if}

  <div class="stage" bind:this={stage}>
    {#each rings as r (r.id)}
      <span class="ring" style="left:{r.x}%"></span>
    {/each}
    <button
      type="button"
      class="poke"
      onclick={clicked}
      onpointerdown={pressDown}
      onpointerup={pressUp}
      onpointerleave={pressUp}
      onpointercancel={pressUp}
      onpointermove={rub}
      aria-label="Poke Glorp (hold to squish, rub to pet)"
    >
      <Mascot {mood} {cps} {look} {expression} {held} {outfit} {weather} />
    </button>
  </div>
  </div>

  <div class="speech" class:shout={mood === "clicking" || mood === "celebrate"}>
    {#key speech}
      <span class="speech-text">{speech}</span>
    {/key}
  </div>

  {#if asking}
    <div class="answers" out:scale={{ start: 0.6, duration: 180 }}>
      <button type="button" class="yes" onclick={() => onanswer(true)}>{answers[0]}</button>
      <button type="button" onclick={() => onanswer(false)}>{answers[1]}</button>
    </div>
  {/if}
</div>

<style>
  .hero {
    position: relative;
    height: 196px;
    margin: 0 12px;
    border-radius: 28px;
    background:
      radial-gradient(120% 90% at 50% 110%, color-mix(in srgb, var(--primary) 22%, transparent), transparent 60%),
      linear-gradient(160deg, var(--hero-1), var(--hero-2));
    overflow: hidden;
    display: flex;
    align-items: flex-end;
    justify-content: center;
    box-shadow: inset 0 0 0 1px var(--border);
  }
  /* Everything but what he says, so the lot can be turned upside down. */
  .world {
    position: absolute;
    inset: 0;
    display: flex;
    align-items: flex-end;
    justify-content: center;
  }
  .flipped .world {
    animation: flip 3s ease-in-out;
  }
  .flipped .speech {
    top: auto;
    bottom: 14px;
  }
  .flipped .speech::after {
    display: none;
  }
  .beaming .stage {
    animation: beamed 3s ease-in-out;
  }
  .beaming .speech {
    opacity: 0;
  }
  .going .stage {
    animation: beamed-up 2.3s ease-in-out both;
  }
  .coming .stage {
    animation: beamed-down 2.3s ease-in-out both;
  }
  .gone .stage {
    visibility: hidden;
  }
  /* Up there is the ufo, and nobody's below to be speaking. */
  .going .speech {
    top: auto;
    bottom: 26px;
    animation: appear 0.4s 1.9s both;
  }
  .going .speech::after {
    display: none;
  }
  .gone .speech, .coming .speech {
    visibility: hidden;
  }
  .stage {
    position: relative;
    width: 168px;
    height: 168px;
    margin-bottom: -4px;
  }
  .poke {
    all: unset;
    display: block;
    width: 100%;
    height: 100%;
    cursor: pointer;
    -webkit-tap-highlight-color: transparent;
  }
  .poke:focus-visible {
    outline: 3px dashed var(--primary);
    outline-offset: -6px;
    border-radius: 30px;
  }

  .answers {
    position: absolute;
    bottom: 10px;
    display: flex;
    gap: 8px;
    z-index: 3;
    animation: pop 0.35s cubic-bezier(0.34, 1.6, 0.5, 1);
  }
  .answers button {
    font: inherit;
    font-family: var(--font-display);
    font-weight: 600;
    font-size: 14px;
    padding: 7px 16px;
    border: 0;
    border-radius: 999px;
    cursor: pointer;
    background: var(--surface);
    color: var(--text);
    box-shadow: 0 4px 12px -3px rgb(var(--shadow) / 0.45);
    transition: transform 0.12s;
  }
  .answers .yes {
    background: linear-gradient(180deg, var(--primary), var(--primary-2));
    color: var(--primary-text);
  }
  .answers button:active {
    transform: scale(0.94);
  }

  .speech {
    position: absolute;
    top: 14px;
    left: 50%;
    transform: translateX(-50%);
    width: max-content;
    max-width: 300px;
    text-align: center;
    line-height: 1.25;
    background: var(--bubble);
    color: var(--text);
    font-family: var(--font-display);
    font-weight: 600;
    font-size: 14px;
    padding: 7px 14px;
    border-radius: 18px;
    box-shadow: 0 4px 14px -4px rgb(var(--shadow) / 0.25);
    z-index: 2;
    transition: transform 0.2s, opacity 0.2s;
  }
  .speech::after {
    content: "";
    position: absolute;
    bottom: -7px;
    left: 50%;
    margin-left: 18px;
    border: 8px solid transparent;
    border-top-color: var(--bubble);
    border-bottom: 0;
  }
  .speech-text {
    display: inline-block;
    animation: pop 0.35s cubic-bezier(0.34, 1.6, 0.5, 1);
  }
  .shout {
    transform: translateX(-50%) rotate(-2deg);
  }

  .bubble {
    position: absolute;
    bottom: -20px;
    border-radius: 50%;
    background: radial-gradient(circle at 35% 30%, #fff, color-mix(in srgb, var(--particle) 70%, transparent));
    opacity: 0.55;
    animation: float linear infinite;
  }
  .star {
    position: absolute;
    pointer-events: none;
    animation: twinkle ease-in-out infinite;
    width: 3px;
    height: 3px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 0 6px 1px rgb(255 255 255 / 0.6);
  }
  .ring {
    position: absolute;
    bottom: 8px;
    width: 26px;
    height: 10px;
    margin-left: -13px;
    border-radius: 50%;
    border: 3px solid var(--particle);
    animation: ring 0.8s ease-out forwards;
    pointer-events: none;
  }

  @keyframes flip {
    0% { transform: rotate(0); }
    16% { transform: rotate(190deg); }
    22%, 80% { transform: rotate(180deg); }
    100% { transform: rotate(360deg); }
  }
  @keyframes beamed {
    0%, 20% { transform: translateY(0) scale(1); opacity: 1; }
    28% { transform: translateY(-8px) scale(0.98) rotate(-5deg); opacity: 1; }
    46% { transform: translateY(-80px) scale(0.3) rotate(16deg); opacity: 1; }
    50%, 60% { transform: translateY(-104px) scale(0.05); opacity: 0; }
    64% { transform: translateY(-80px) scale(0.3) rotate(-16deg); opacity: 1; }
    82% { transform: translateY(0) scale(1.04, 0.94); }
    100% { transform: translateY(0) scale(1); opacity: 1; }
  }
  @keyframes beamed-up {
    0%, 32% { transform: none; opacity: 1; }
    42% { transform: translateY(-8px) scale(0.98) rotate(-5deg); opacity: 1; }
    74% { transform: translateY(-80px) scale(0.3) rotate(16deg); opacity: 1; }
    80%, 100% { transform: translateY(-104px) scale(0.05); opacity: 0; }
  }
  @keyframes beamed-down {
    0%, 32% { transform: translateY(-104px) scale(0.05); opacity: 0; }
    38% { transform: translateY(-80px) scale(0.3) rotate(-16deg); opacity: 1; }
    72% { transform: translateY(0) scale(1.05, 0.93); opacity: 1; }
    84% { transform: translateY(-5px) scale(0.98, 1.03); }
    100% { transform: none; opacity: 1; }
  }
  @keyframes appear {
    from { opacity: 0; }
  }
  @keyframes pop {
    0% { transform: scale(0.6); opacity: 0; }
    100% { transform: scale(1); opacity: 1; }
  }
  @keyframes float {
    0% { transform: translateY(0) translateX(0); }
    50% { transform: translateY(-110px) translateX(8px); }
    100% { transform: translateY(-230px) translateX(-4px); }
  }
  @keyframes twinkle {
    0%, 100% { opacity: 0.2; }
    50% { opacity: 1; }
  }
  @keyframes ring {
    0% { transform: scale(0.4); opacity: 1; }
    100% { transform: scale(3); opacity: 0; }
  }
</style>
