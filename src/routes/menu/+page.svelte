<!--
  The menu on Glorp's tray icon. It stretches up out of the icon like slime, and he hangs over its
  top edge and reacts to whatever you point at. src-tauri/src/menu.rs opens, places and closes it.
-->
<script lang="ts">
  import { onMount } from "svelte";
  import { api, on } from "$lib/api";
  import { getTheme, seasonTheme, type Outfit, type Theme, type Weather } from "$lib/themes";
  import { today } from "$lib/seasons/clock";
  import { here, phaseAt, type Phase } from "$lib/seasons/sky";
  import { seasonAt, specialDayAt, type SpecialDay } from "$lib/seasons/calendar";
  import { Brain, lineDuration } from "$lib/brain";
  import { F, type Expression, type Reaction } from "$lib/expression";
  import { lineText, withExtras } from "$lib/themes/glorp/lines";
  import { hotkeyParts, prettyHotkey } from "$lib/hotkeys";
  import { DEFAULT_SETTINGS, type Mood, type Settings } from "$lib/types";
  import { isSpeed, SPEEDS } from "$lib/speeds";
  import { Gaze } from "$lib/gaze";
  import Icon from "$lib/components/Icon.svelte";
  import Edge from "$lib/menu/Edge.svelte";
  import { menuVars } from "$lib/menu/looks";
  import Paw, { type Hold } from "$lib/menu/Paw.svelte";
  import { FACES, nothingYet, pawLines, phewLines, quitLines, speedLines } from "$lib/menu/lines";

  /** Nothing going on for this long, and he's asleep when the menu opens. */
  const DOZES_AFTER_SECS = 300;
  /** And this long without a move while it's open. */
  const DOZES_OPEN_MS = 25_000;
  /** The mouse passes Quit on its way up from the tray: he only gets sad when it stays there. */
  const MEANT_IT_MS = 170;
  /** Waving goodbye, and then the panel melting away. */
  const BYE_MS = 1000;
  const OOZE_MS = 230;
  const OWN_SPEED = "glorp-own-speed";

  /** In the panel at night: x, y, and when each one twinkles. */
  const STARS = [[168, 121, 0], [214, 131, -1.7], [193, 142, -0.9], [152, 208, -2.4], [186, 220, -3.1], [227, 211, -1.3]];

  type Item = "start" | "open" | "speed" | "quit";

  let settings = $state<Settings>({ ...DEFAULT_SETTINGS });
  /** The shortcut that works right now, if any. */
  let hotkey = $state<string | null>(null);
  let barred = $state(false);
  let update = $state(false);
  let shown = $state(false);
  /** Goes up with each opening, so everything starts fresh. */
  let visit = $state(0);
  let running = $state(false);
  let clicks = $state(0);
  let clicksToday = $state(0);
  let pokes = $state(0);
  let count = $state(0);
  let iconX = $state(152);
  let below = $state(false);
  let over = $state<Item | null>(null);
  let asleep = $state(false);
  let leaving = $state(false);
  let held = $state(false);

  // ---------------------------------------------------------------- his looks

  const place = here();
  let theme = $state.raw<Theme>(getTheme("glorp"));
  let phase = $state.raw<Phase>("day");
  let special = $state.raw<SpecialDay | null>(null);
  let pile = $state(0);
  let shaken = $state(0);
  let chunk = $state(0);

  function dress(quietSecs: number) {
    const now = today();
    phase = phaseAt(now, place);
    theme = (settings.followSeasons && seasonTheme(seasonAt(now, place.lat))) || getTheme(settings.theme);
    special = settings.specialDays ? specialDayAt(now) : null;
    for (const [name, value] of Object.entries(menuVars(theme, phase))) document.documentElement.style.setProperty(`--${name}`, value);
    // It snowed on him (or he melted a bit) while nobody was looking.
    pile = theme.season === "spring" ? 0 : Math.min(theme.season === "summer" ? 0.35 : 0.9, quietSecs / 100);
    shaken = 0;
  }

  const outfit = $derived<Outfit>({
    ...theme.outfit,
    ...special?.outfit,
    ...(special?.id === "christmas" ? { nose: settings.gifts.includes("nose"), box: settings.gifts.includes("box") } : {}),
  });
  const weather = $derived<Weather | null>(theme.season ? { season: theme.season, pile, shaken, chunk, turbo: false, bloom: 3 } : null);
  const Mascot = $derived(theme.mascot);
  const look = new Gaze();

  // ---------------------------------------------------------------- what he says and does

  const brain = new Brain(getTheme("glorp").lines);
  let flash = $state<{ text: string; face: Expression } | null>(null);
  let flashTimer: ReturnType<typeof setTimeout> | undefined;
  let faceId = 0;
  let quitLine = $state(quitLines[0]);

  function react(r: Reaction) {
    const text = lineText(r, { hotkey: prettyHotkey(hotkey ?? settings.hotkey), cps: 0, clicks, total: 0, pokes, milestone: 0, away: 0 });
    clearTimeout(flashTimer);
    flash = { text, face: { ...r.face, id: ++faceId } };
    flashTimer = setTimeout(() => (flash = null), lineDuration(r, text));
  }

  const mood = $derived<Mood>(leaving ? "idle" : count > 0 ? "countdown" : asleep && !flash ? "sleepy" : "idle");

  const expression = $derived.by<Expression | null>(() => {
    if (leaving) return FACES.bye;
    if (count > 0) return null;
    if (over === "quit") return FACES.quit;
    if (flash) return flash.face;
    if (asleep) return null;
    if (over === "start") return running ? FACES.stop : FACES.start;
    if (over === "open") return FACES.open;
    if (running) return FACES.held;
    return null;
  });

  const says = $derived.by(() => {
    if (leaving) return "bye bye…";
    if (count === 3) return "3… point me at the spot!";
    if (count > 0) return count === 2 ? "2… get ready!" : "1… here we go!";
    if (over === "quit") return quitLine;
    if (flash) return flash.text;
    if (asleep) return "zzz… napping…";
    if (running && barred && clicks === 0) return "that app won't let me click it";
    if (running) return `on a break for you · ${clicks.toLocaleString()} so far`;
    if (update) return "psst… open me, there's a new me!";
    return clicksToday > 0 ? `just chilling · ${clicksToday.toLocaleString()} clicks today` : "just chilling · no clicks yet today";
  });

  const holds = $derived.by<{ l: Hold; r: Hold }>(() => {
    if (!shown || leaving) return { l: leaving ? "tips" : "gone", r: leaving ? "wave" : "gone" };
    if (over === "quit") return { l: "tips", r: "tips" };
    if (count > 0 || flash || asleep) return { l: "rest", r: "rest" };
    if (over === "start" && !running) return { l: "rest", r: "up" };
    if (over === "open") return { l: "rest", r: "wave" };
    return running ? { l: "tap", r: "tap" } : { l: "rest", r: "rest" };
  });

  // ---------------------------------------------------------------- pointing at things

  let overTimer: ReturnType<typeof setTimeout> | undefined;
  let sadSince = 0;

  function point(item: Item | null) {
    clearTimeout(overTimer);
    if (item === over || leaving) return;
    if (item !== "quit") return arrive(item);
    // Until it's clear that he's meant, he doesn't react at all.
    if (over) arrive(null);
    overTimer = setTimeout(() => arrive("quit"), MEANT_IT_MS);
  }

  function arrive(item: Item | null) {
    if (over === "quit" && shown && Date.now() - sadSince > 700) react(brain.pick("phew", phewLines));
    if (item === "quit") {
      sadSince = Date.now();
      quitLine = quitLines[Math.floor(Math.random() * quitLines.length)];
    }
    if (item) wake();
    over = item;
  }

  let dozeTimer: ReturnType<typeof setTimeout> | undefined;
  function wake() {
    clearTimeout(dozeTimer);
    dozeTimer = setTimeout(() => (asleep = !running && count === 0), DOZES_OPEN_MS);
    if (!asleep) return;
    asleep = false;
    react({ text: "huh? oh, hi!", face: { ...FACES.waking, anim: "hop", fx: ["exclaim"] }, ms: 1100 });
  }

  let head = $state<HTMLButtonElement>();
  function track(e: PointerEvent) {
    const box = head?.getBoundingClientRect();
    if (!box) return;
    look.aim((e.clientX - (box.left + box.width / 2)) / 110, (e.clientY - (box.top + box.height * 0.6)) / 130);
  }

  // ---------------------------------------------------------------- choosing

  let leaveTimer: ReturnType<typeof setTimeout> | undefined;

  /** Just stopped and about to close: a double-click mustn't start him again. */
  let stopped = false;

  async function startStop() {
    if (stopped) return;
    if (!running) {
      flash = null;
      api.menuStart();
      return;
    }
    stopped = true;
    await api.stop();
    react(clicks > 0 ? brain.pick("stopped", brain.lines.stopped) : nothingYet);
    leaveTimer = setTimeout(() => api.menuClose(), 1000);
  }

  /** A speed of your own, kept so there's a way back to it. */
  let own = $state(0);
  const speeds = $derived([
    ...SPEEDS.map((s) => ({ label: s.label as string, rate: `${s.cps}/s`, ms: 1000 / s.cps })),
    ...(own ? [{ label: "Yours", rate: own <= 1000 ? `${Number((1000 / own).toFixed(1))}/s` : `${Number((own / 1000).toFixed(1))} s`, ms: own }] : []),
  ]);
  const isOn = (ms: number) => isSpeed(settings.intervalMs, 1000 / ms);

  function pickSpeed(ms: number, i: number) {
    settings.intervalMs = ms;
    react(speedLines[i]);
    api.menuSpeed(ms);
  }

  function rememberOwn() {
    if (!SPEEDS.some((s) => isSpeed(settings.intervalMs, s.cps))) localStorage.setItem(OWN_SPEED, String(settings.intervalMs));
    own = Number(localStorage.getItem(OWN_SPEED)) || 0;
  }

  function quit() {
    if (leaving) return;
    leaving = true;
    setTimeout(() => (shown = false), BYE_MS);
    setTimeout(() => api.quit(), BYE_MS + OOZE_MS);
  }

  let pokedBefore = false;
  function poke() {
    const covered = pile > 0.4;
    wake();
    if (!pokedBefore && !covered) react(brain.pick("paws", pawLines));
    else {
      const reaction = brain.poke(Date.now(), false);
      react(covered && theme.shakeOff && !brain.isGrumpy(Date.now()) ? brain.pick("shakeOff", theme.shakeOff) : reaction);
    }
    pokedBefore = true;
    if (pile > 0.12) {
      chunk = pile;
      shaken += 1;
    }
    pile = 0;
    api.recordPoke().then((n) => (pokes = n));
  }

  // ---------------------------------------------------------------- coming and going

  onMount(() => {
    document.documentElement.classList.add("tray-menu");
    const unlisten = [
      on("menu-open", (now) => {
        clearTimeout(leaveTimer);
        clearTimeout(overTimer);
        clearTimeout(flashTimer);
        settings = now.settings;
        hotkey = now.hotkey;
        barred = now.barred;
        update = now.update;
        running = now.running;
        clicks = now.clicks;
        clicksToday = now.today;
        count = now.count;
        iconX = now.iconX;
        below = now.below;
        flash = null;
        over = null;
        leaving = held = stopped = false;
        dress(now.quietSecs);
        brain.lines = withExtras(theme.lines, [theme.extras, special?.lines]);
        rememberOwn();
        asleep = !running && !count && now.quietSecs > DOZES_AFTER_SECS;
        look.aim(0, 0.6);
        (document.activeElement as HTMLElement | null)?.blur();
        visit += 1;
        shown = true;
        clearTimeout(dozeTimer);
        if (asleep) leaveTimer = setTimeout(wake, 1300);
        else wake();
      }),
      on("menu-close", () => {
        shown = false;
        clearTimeout(leaveTimer);
        clearTimeout(overTimer);
        clearTimeout(dozeTimer);
      }),
      on("menu-count", (n) => (count = n)),
      on("menu-step", walk),
      on("hotkey", (now) => (hotkey = now)),
      on("clicker-state", (s) => {
        running = s.running;
        if (running) clicks = 0;
      }),
      on("clicker-stats", (s) => s.clicks > clicks && (clicks = s.clicks)),
    ];
    Promise.all(unlisten).then(() => requestAnimationFrame(() => api.menuReady()));
    return () => unlisten.forEach((u) => u.then((off) => off()));
  });

  function keys(e: KeyboardEvent) {
    if (e.key === "Escape") return void api.menuClose();
    const step = { ArrowDown: 1, ArrowRight: 1, ArrowUp: -1, ArrowLeft: -1 }[e.key];
    if (!step) return;
    e.preventDefault();
    walk(step);
  }

  function walk(step: number) {
    const all = [...document.querySelectorAll<HTMLElement>(".panel button")];
    const at = all.indexOf(document.activeElement as HTMLElement);
    all[at < 0 ? (step > 0 ? 0 : all.length - 1) : (at + step + all.length) % all.length]?.focus();
  }

  /** Clicked next to the menu, on the see-through part of its window. */
  function beside(e: PointerEvent) {
    if (!(e.target as Element).closest(".panel, .head")) api.menuClose();
  }

  const row = (item: Item) => ({
    onpointerenter: () => point(item),
    onpointerleave: () => point(null),
    onfocus: () => point(item),
    onblur: () => point(null),
  });
</script>

<svelte:window onkeydown={keys} onpointerdown={beside} onpointermove={track} onpointerup={() => (held = false)} />
<svelte:document oncontextmenu={(e) => e.preventDefault()} />

{#key visit}
  <div class="menu" class:shown class:below class:gone={visit === 0} style="--icon:{iconX - 24}px">
    <div class="behind">
      <div class="glorp" class:sunk={over === "quit"} class:leaving class:up={(over === "open" || over === "start") && !asleep}>
        <Mascot {mood} cps={0} {look} {expression} {held} {outfit} {weather} hanging />
      </div>
      <Paw side="l" part="arm" hold={holds.l} />
      <Paw side="r" part="arm" hold={holds.r} />
    </div>
    <button type="button" class="head" bind:this={head} tabindex="-1" aria-label="Poke Glorp" onpointerdown={(e) => e.button === 0 && (held = true)} onclick={poke}></button>

    <div class="tail"></div>
    <div class="panel" role="menu">
      {#if phase === "night"}
        {#each STARS as [x, y, wait], i (i)}<i class="star" style="left:{x}px; top:{y}px; animation-delay:{wait}s"></i>{/each}
      {/if}
      <Edge season={theme.season} />
      <p class="says">{#key says}<span>{says}</span>{/key}</p>

      <button type="button" role="menuitem" class="go" class:stop={running} class:counting={count > 0} onclick={startStop} {...row("start")}>
        <span class="icon">
          {#if count > 0}{#key count}<b>{count}</b>{/key}{:else}<Icon name={running ? "stop" : "play"} size={15} filled />{/if}
        </span>
        <span class="label">{count > 0 ? "Never mind" : running ? "Stop clicking" : "Start clicking"}</span>
        <span class="keys" class:many={hotkey && hotkey.split("+").length > 2}>{#each hotkey ? hotkeyParts(hotkey) : [] as k, i (i)}<kbd>{k}</kbd>{/each}</span>
      </button>

      <button type="button" role="menuitem" class="item" onclick={() => api.menuOpenGlorp()} {...row("open")}>
        <span class="icon"><Icon name="sparkle" size={17} /></span><span class="label">Open Glorp</span>
      </button>

      <div class="speeds" role="group" aria-label="Speed">
        {#each speeds as s, i (i)}
          <button type="button" role="menuitemradio" aria-checked={isOn(s.ms)} class:on={isOn(s.ms)} onclick={() => pickSpeed(s.ms, i)} {...row("speed")}>
            {s.label}<small>{s.rate}</small>
          </button>
        {/each}
      </div>

      <button type="button" role="menuitem" class="item quit" onclick={quit} {...row("quit")}>
        <span class="icon"><Icon name="power" size={16} /></span><span class="label">Quit</span>
      </button>
    </div>

    <div class="paws">
      <Paw side="l" part="paw" hold={holds.l} />
      <Paw side="r" part="paw" hold={holds.r} />
    </div>
  </div>
{/key}

<style>
  :global(html.tray-menu),
  :global(html.tray-menu body) {
    background: none;
    overflow: hidden;
  }

  /* The window is 304 x 420: 24 at the sides and 22 below are for the shadow and the tail. */
  .menu {
    position: fixed;
    left: 24px;
    bottom: 22px;
    width: 256px;
    transform-origin: var(--icon) calc(100% + 12px);
    animation: ooze-in 0.4s linear both;
  }
  .menu.below {
    bottom: auto;
    top: 132px;
    transform-origin: var(--icon) -110px;
  }
  .menu:not(.shown) {
    animation: ooze-out 0.24s cubic-bezier(0.5, 0, 0.9, 0.5) both;
    pointer-events: none;
  }
  .menu.gone {
    visibility: hidden;
  }

  /* --- Glorp, behind the panel --- */
  .behind {
    position: absolute;
    left: 0;
    right: 0;
    bottom: 100%;
    height: 130px;
  }
  .glorp {
    position: absolute;
    left: 50%;
    top: 8px;
    width: 156px;
    height: 156px;
    margin-left: -78px;
    transition: transform 0.35s cubic-bezier(0.3, 1.5, 0.5, 1);
    animation: pop-up 0.5s cubic-bezier(0.25, 1.35, 0.5, 1) 0.1s backwards;
  }
  .glorp.up {
    transform: translateY(-7px);
  }
  .glorp.sunk {
    transform: translateY(20px);
    transition: transform 1.5s cubic-bezier(0.35, 0, 0.3, 1);
  }
  .glorp.leaving {
    transform: translateY(138px);
    transition: transform 0.6s cubic-bezier(0.5, 0, 0.8, 0.5) 0.3s;
  }
  .menu:not(.shown) .glorp {
    transform: translateY(134px);
    transition: transform 0.13s ease-in;
  }
  .head {
    position: absolute;
    left: 50%;
    bottom: 100%;
    width: 108px;
    height: 104px;
    margin-left: -54px;
    padding: 0;
    border: 0;
    border-radius: 50% 50% 0 0;
    background: none;
    cursor: pointer;
  }

  /* --- the panel --- */
  .tail {
    position: absolute;
    left: calc(var(--icon) - 11px);
    bottom: -11px;
    width: 22px;
    height: 24px;
    background: var(--bg-2);
    border: 2px solid var(--border);
    clip-path: polygon(-10% 50%, 110% 50%, 110% 110%, -10% 110%);
    border-radius: 4px 4px 50% 50% / 4px 4px 90% 90%;
  }
  .below .tail {
    display: none;
  }
  .panel {
    position: relative;
    display: flex;
    flex-direction: column;
    gap: 5px;
    padding: 21px 9px 9px;
    border-radius: 24px;
    background: linear-gradient(180deg, var(--surface), var(--bg-2));
    border: 2px solid var(--border);
    box-shadow: 0 7px 16px -4px rgb(0 0 0 / 0.5);
  }
  .paws {
    position: absolute;
    left: 0;
    right: 0;
    top: 0;
    animation: slap 0.22s cubic-bezier(0.3, 1.7, 0.5, 1) 0.27s backwards;
  }

  .star {
    position: absolute;
    width: 2.5px;
    height: 2.5px;
    border-radius: 50%;
    background: #fff;
    animation: twinkle 3.6s ease-in-out infinite;
  }

  .says {
    display: grid;
    place-items: center;
    height: 38px;
    margin: 0;
    padding: 0 6px;
    text-align: center;
    line-height: 1.2;
    font-family: var(--font-display);
    font-weight: 500;
    font-size: 13px;
    color: var(--text-soft);
    text-wrap: balance;
    font-variant-numeric: tabular-nums;
  }
  .says span {
    animation: said 0.24s cubic-bezier(0.34, 1.5, 0.5, 1);
  }

  .panel button {
    font: inherit;
    font-family: var(--font-display);
    font-weight: 600;
    color: var(--text);
    border: 0;
    cursor: pointer;
    transition: transform 0.12s, background-color 0.12s;
  }
  .panel button:active {
    transform: scale(0.97);
  }
  .go,
  .item {
    display: flex;
    align-items: center;
    gap: 9px;
    width: 100%;
    padding: 0 9px 0 7px;
    border-radius: 15px;
    font-size: 14.5px;
    text-align: left;
  }
  .label {
    flex: 1;
    white-space: nowrap;
  }
  .icon {
    display: grid;
    place-items: center;
    flex: none;
    width: 28px;
    height: 28px;
    border-radius: 50%;
  }
  .panel .go {
    height: 44px;
    color: var(--primary-text);
    background: linear-gradient(180deg, var(--primary), var(--primary-2));
  }
  .panel .go.stop {
    color: #fff;
    background: linear-gradient(180deg, var(--stop), var(--stop-2));
  }
  .panel .go.counting {
    color: #fff;
    background: linear-gradient(180deg, var(--accent-2), color-mix(in srgb, var(--accent-2) 70%, #000));
  }
  .go:hover {
    filter: brightness(1.07);
  }
  .go .icon {
    background: rgb(255 255 255 / 0.28);
  }
  .go b {
    font-size: 16px;
    animation: tick 0.3s ease-out;
  }
  .keys {
    display: flex;
    gap: 3px;
  }
  .keys kbd {
    min-width: 22px;
    padding: 2px 6px;
    font-size: 11.5px;
    color: inherit;
    background: rgb(255 255 255 / 0.25);
    border-color: rgb(255 255 255 / 0.3);
    box-shadow: none;
  }
  .keys.many {
    gap: 2px;
    margin-right: -3px;
  }
  .keys.many kbd {
    min-width: 0;
    padding: 2px 4px;
    font-size: 10px;
  }
  .panel .item {
    height: 36px;
    background: transparent;
  }
  .item .icon {
    color: var(--primary);
  }
  .panel .item:hover,
  .panel .item:focus-visible {
    background: var(--surface-3);
  }
  .panel .quit:hover,
  .panel .quit:focus-visible {
    background: color-mix(in srgb, var(--stop) 24%, transparent);
  }
  .quit .icon {
    color: var(--stop);
  }
  .quit {
    margin-top: 1px;
  }

  .speeds {
    display: flex;
    gap: 3px;
    padding: 3px;
    border-radius: 15px;
    background: color-mix(in srgb, var(--surface-3) 60%, transparent);
  }
  .panel .speeds button {
    flex: 1 1 auto;
    display: flex;
    flex-direction: column;
    align-items: center;
    padding: 4px 3px 3px;
    border-radius: 12px;
    font-size: 11.5px;
    line-height: 1.15;
    color: var(--text-soft);
    background: transparent;
  }
  .speeds small {
    font-size: 10px;
    font-weight: 500;
    opacity: 0.75;
  }
  .panel .speeds button:hover {
    background: var(--surface-3);
    color: var(--text);
  }
  .panel .speeds button.on {
    background: var(--primary);
    color: var(--primary-text);
  }
  .panel button:focus-visible {
    outline: 2px solid var(--primary);
    outline-offset: 1px;
  }

  /* --- keyframes --- */
  @keyframes twinkle {
    0%, 100% { opacity: 0.12; }
    50% { opacity: 0.9; }
  }
  @keyframes ooze-in {
    0% { transform: scale(0.14, 0.02); opacity: 0; }
    12% { opacity: 1; }
    38% { transform: scale(0.88, 1.07); animation-timing-function: ease-in-out; }
    60% { transform: scale(1.045, 0.965); animation-timing-function: ease-in-out; }
    80% { transform: scale(0.988, 1.012); animation-timing-function: ease-in-out; }
    100% { transform: scale(1, 1); opacity: 1; }
  }
  @keyframes ooze-out {
    0% { transform: scale(1, 1); opacity: 1; }
    25% { transform: scale(1.03, 0.94); }
    85% { opacity: 1; }
    100% { transform: scale(0.1, 0.02); opacity: 0; }
  }
  @keyframes pop-up {
    0% { transform: translateY(136px); }
  }
  @keyframes slap {
    0% { transform: translateY(-14px) scaleY(0.4); opacity: 0; }
    30% { opacity: 1; }
  }
  @keyframes said {
    0% { transform: scale(0.85); opacity: 0; }
  }
  @keyframes tick {
    0% { transform: scale(1.7); }
  }
</style>
