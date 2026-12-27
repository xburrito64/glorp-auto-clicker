<script lang="ts">
  import { onMount, tick as settled, untrack } from "svelte";
  import { fly } from "svelte/transition";
  import { cubicOut } from "svelte/easing";
  import { api, on } from "$lib/api";
  import { applyTheme, getTheme, seasonTheme, type Theme } from "$lib/themes";
  import { today } from "$lib/seasons/clock";
  import { here, phaseAt, type Phase } from "$lib/seasons/sky";
  import { daysUntil, seasonAt, seasonBefore, seasonKey, SPECIAL_DAYS, specialDayAt, type SpecialDay } from "$lib/seasons/calendar";
  import { GIFTS, type Gift } from "$lib/seasons/winter";
  import { hotkeyParts, prettyHotkey } from "$lib/hotkeys";
  import { DEFAULT_SETTINGS, EMPTY_STATS, type LifetimeStats, type Mood, type Settings } from "$lib/types";
  import { F, MOOD_FACES, type Expression, type LineContext, type Reaction } from "$lib/expression";
  import { L, lineText, withExtras } from "$lib/themes/glorp/lines";
  import { Brain, lineDuration } from "$lib/brain";
  import { fmtClock, fmtCps } from "$lib/format";
  import { keep, openKept, recall } from "$lib/keep";
  import TitleBar from "$lib/components/TitleBar.svelte";
  import Gust, { GUST_COVERED_MS, GUST_MS } from "$lib/components/Gust.svelte";
  import Hero from "$lib/components/Hero.svelte";
  import Icon from "$lib/components/Icon.svelte";
  import SpeedPanel from "$lib/panels/SpeedPanel.svelte";
  import MousePanel from "$lib/panels/MousePanel.svelte";
  import GlorpPanel from "$lib/panels/GlorpPanel.svelte";
  import StatsPanel from "$lib/panels/StatsPanel.svelte";

  const COUNTDOWN_FROM = 3;
  const SLEEP_AFTER_MS = 60_000;
  /** Random idle chatter happens every IDLE_MIN..IDLE_MAX ms while nothing else is going on. */
  const IDLE_MIN = 14_000;
  const IDLE_MAX = 30_000;
  const CLICK_LINE_EVERY = 3_200;
  const MILESTONES = [100, 1_000, 5_000, 10_000, 50_000, 100_000, 500_000, 1_000_000, 10_000_000];

  let settings = $state<Settings>({ ...DEFAULT_SETTINGS });
  let loaded = $state(false);
  let running = $state(false);
  let countdown = $state(0);
  let clicks = $state(0);
  let pulse = $state(0);
  let picking = $state(false);
  let hovering = $state(false);
  let tab = $state<"speed" | "mouse" | "stats" | "glorp">("speed");
  let lifetime = $state<LifetimeStats>({ ...EMPTY_STATS });
  let avgCps = $state(0);
  let runStartedAt = $state(0);
  let clock = $state(Date.now());
  let clockTimer: ReturnType<typeof setInterval> | undefined;

  let cps = $state(0);
  /** The shortcut that works right now: normally the chosen one, but another app may have that. */
  let listening = $state<string | null>(DEFAULT_SETTINGS.hotkey);
  /** The app under the mouse only takes clicks from an administrator. */
  let barred = $state(false);

  // ---------------------------------------------------------------- what he's wearing

  const place = here();
  /** The time, for the season and the light outside. Only needs to be right to the minute. */
  let calendar = $state(today());
  /** A special day's outfit being tried on in the Glorp tab. */
  let tryingOn = $state<SpecialDay | null>(null);
  $effect(() => {
    if (!loaded) return;
    keep("tab", tab);
    keep("tryingOn", tryingOn?.id);
    keep("pretend", $state.snapshot(pretend));
  });
  /** First open in a new season: still in the old look, until the new season blows in. */
  let arriving = $state(false);

  const wantedSpecial = $derived(tryingOn ?? (settings.specialDays ? specialDayAt(calendar) : null));
  const phase = $derived(phaseAt(calendar, place));
  const wantedTheme = $derived.by<Theme>(() => {
    const picked = getTheme(settings.theme);
    if (!settings.followSeasons) return picked;
    const season = seasonAt(calendar, place.lat);
    return seasonTheme(arriving ? seasonBefore(season) : season) ?? picked;
  });

  interface Look {
    theme: Theme;
    phase: Phase;
    special: SpecialDay | null;
  }
  /** What's on screen now. It follows what's wanted, with a gust of snow or a soft fade. */
  let look = $state.raw<Look>({ theme: getTheme(DEFAULT_SETTINGS.theme), phase: "day", special: null });
  const theme = $derived(look.theme);
  const special = $derived(look.special);
  $effect(() => applyTheme(look.theme, look.phase));

  let gusting = $state(false);
  let gustTimers: ReturnType<typeof setTimeout>[] = [];

  $effect(() => {
    const next: Look = { theme: wantedTheme, phase, special: wantedSpecial };
    if (!loaded || (next.theme === look.theme && next.phase === look.phase && next.special === look.special)) return;
    untrack(() => changeInto(next));
  });

  function changeInto(next: Look) {
    gustTimers.forEach(clearTimeout);
    gusting = false;
    const newTheme = next.theme !== look.theme;
    const change = async () => {
      if (next.special !== look.special) pretend = [];
      look = next;
      await settled();
    };
    if (document.hidden) {
      look = next;
    } else if (newTheme && next.theme.season) {
      gusting = true;
      gustTimers = [
        setTimeout(() => {
          look = next;
          if (next.theme.arrives) react(brain.pick("arrives", next.theme.arrives));
        }, GUST_COVERED_MS),
        setTimeout(() => (gusting = false), GUST_MS),
      ];
    } else {
      if (document.startViewTransition) document.startViewTransition(change);
      else change();
      if (newTheme) react(brain.pick("themeChange", lines.themeChange));
    }
  }

  const lines = $derived(withExtras(theme.lines, [theme.extras, special?.lines]));
  const brain = new Brain(getTheme(DEFAULT_SETTINGS.theme).lines);
  $effect(() => {
    brain.lines = lines;
  });

  /** People updating from before there were seasons get asked, once. */
  let asking = $state(false);
  const QUESTION = L("can i dress up for the seasons?", F("shiny", "open", { blush: 1 })); // no looping effects here: it stays until answered

  // Switched on in his tab: nothing left to ask.
  $effect(() => {
    if (!settings.followSeasons || settings.seasonsAsked) return;
    settings.seasonsAsked = true;
    asking = false;
  });

  function answer(yes: boolean) {
    if (offering) return answerOffer(yes);
    asking = false;
    settings.seasonsAsked = true;
    if (!yes) {
      react({ text: "okay! it's in my tab if you change your mind", face: F("happy", "cat", { anim: "nod" }), ms: 3800 });
      return;
    }
    settings.seasonSeen = seasonKey(calendar, place.lat);
    settings.followSeasons = true;
    settings.specialDays = true;
  }

  // ---- a new version: he asks, and then cousin Blorp beams him up and brings the new one down
  const TRAVEL_MS = 2300;
  const OFFER_AGAIN_MS = 24 * 3_600_000;
  const NEWS = L("psst… there's a new me! wanna see?", F("shiny", "open", { blush: 1 }));
  let version = $state("");
  /** The newer version that's waiting. */
  let update = $state<string | null>(null);
  let offering = $state(false);
  let offerAt = 0;
  let travel = $state<"up" | "gone" | "down" | "back" | null>(null);
  let percent = $state(0);

  function offerLater(ms: number) {
    offering = false;
    offerAt = Date.now() + ms;
    keep("offerAt", offerAt);
  }

  function answerOffer(yes: boolean) {
    offerLater(OFFER_AGAIN_MS);
    if (yes) becomeNew();
    else react({ text: "okay! the new me waits in my tab", face: F("happy", "cat", { anim: "nod" }), ms: 3000 });
  }

  async function becomeNew() {
    if (travel || running || countdown > 0) return;
    offerLater(OFFER_AGAIN_MS);
    flash = null;
    percent = 0;
    travel = "up";
    const beamed = new Promise((done) => setTimeout(done, TRAVEL_MS));
    // If it works, this never comes back: he's started again as the new one.
    const busy = await api.installUpdate().then(() => false, () => running);
    await beamed;
    await comeDown("back");
    if (!running) react({ text: busy ? "you were clicking! i'll change later" : "the new me didn't work out. i'll try again later!", face: F("teary", "wavy", { brows: "worried" }), ms: 4200 });
  }

  function comeDown(way: "down" | "back") {
    travel = way;
    return new Promise<void>((done) =>
      setTimeout(() => {
        travel = null;
        done();
      }, TRAVEL_MS),
    );
  }

  async function lookForUpdate(): Promise<"new" | "newest" | "failed"> {
    try {
      update = await api.checkUpdate();
      return update ? "new" : "newest";
    } catch {
      return "failed";
    }
  }

  // ---- another app has his shortcut
  function tellAboutHotkey() {
    if (listening === settings.hotkey || running) return;
    const taken = prettyHotkey(settings.hotkey);
    react({
      text: listening ? `another app took ${taken}! use ${prettyHotkey(listening)} for now` : `another app took ${taken}! pick me a new one in my tab?`,
      face: F("teary", "wavy", { brows: "worried" }),
      ms: 6000,
    });
  }

  function tryOn(day: SpecialDay | null) {
    tryingOn = day;
    if (day?.lines.greeting) react(brain.pick("greeting", day.lines.greeting));
  }

  // ---- Christmas presents: one for every day since it started, so nobody misses any
  const christmas = $derived(calendar.getMonth() === 11 && settings.giftDay.startsWith(`${calendar.getFullYear()}-`) ? settings.gifts : []);
  const isChristmas = $derived(specialDayAt(calendar)?.id === "christmas");
  /** Trying Christmas on early unpacks pretend ones: those aren't remembered. */
  let pretend = $state<string[]>([]);
  const unpacked = $derived(isChristmas ? christmas : pretend);
  const gifts = $derived(GIFTS.filter((g) => unpacked.includes(g)));
  const giftsWaiting = $derived.by(() => {
    const days = isChristmas ? daysUntil(calendar, SPECIAL_DAYS[0].dates(calendar.getFullYear())[0]) + 1 : GIFTS.length;
    return Math.max(0, days - unpacked.length);
  });
  function unpack(gift: Gift | null) {
    const all = [...unpacked, gift ?? "hug"];
    if (!isChristmas) {
      pretend = all;
      return;
    }
    const pad = (x: number) => String(x).padStart(2, "0");
    settings.giftDay = `${calendar.getFullYear()}-${pad(calendar.getMonth() + 1)}-${pad(calendar.getDate())}`;
    settings.gifts = all;
  }

  /** The last ten seconds of the year. */
  let newYearIn = $state(0);
  function countDownTheYear() {
    if (special?.id !== "newyear") return;
    const t = today();
    const left = Math.ceil((new Date(t.getFullYear() + 1, 0, 1).getTime() - t.getTime()) / 1000);
    if (left <= 10) newYearIn = left;
    else if (newYearIn > 0) {
      newYearIn = 0;
      react({ text: `HAPPY NEW YEAR ${t.getFullYear()}!!!`, face: F("star", "scream", { anim: "spin", fx: ["sparkles", "hearts"] }), ms: 7000 });
    }
  }

  const ctx = (): LineContext => ({
    hotkey: prettyHotkey(listening ?? settings.hotkey),
    cps,
    clicks,
    total: lifetime.totalClicks,
    pokes: lifetime.pokes,
    milestone: 0,
    away: 0,
  });

  // ---------------------------------------------------------------- reactions

  // A short-lived line + face (poke reactions, errors, celebrations) shown over the defaults.
  let flash = $state<{ text: string; face: Expression; mood?: Mood } | null>(null);
  let flashTimer: ReturnType<typeof setTimeout> | undefined;
  let faceId = 0;
  let nextIdleAt = Date.now() + IDLE_MIN;

  function react(r: Reaction, extra: Partial<LineContext> = {}) {
    const text = lineText(r, { ...ctx(), ...extra });
    clearTimeout(flashTimer);
    flash = { text, face: { ...r.face, id: ++faceId } };
    flashTimer = setTimeout(() => (flash = null), lineDuration(r, text));
    nextIdleAt = Date.now() + IDLE_MIN + Math.random() * (IDLE_MAX - IDLE_MIN);
  }

  /** Quick helper for one-off lines that only need a mood's face. */
  function say(text: string, ms = 2600, mood: Mood = "idle") {
    react({ text, face: MOOD_FACES[mood], ms });
  }

  // Rotating lines while clicking.
  let runLine = $state<Reaction | null>(null);
  let lastRunLineAt = 0;
  function nextRunLine() {
    const l = lines;
    const speed = cps || avgCps;
    runLine =
      speed >= 50 ? brain.pick("turbo", l.turbo) : speed > 0 && speed < 1 ? brain.pick("slow", l.slow) : brain.pick("clicking", l.clicking);
  }

  let lastActivity = $state(Date.now());
  let now = $state(Date.now());
  const sleepy = $derived(!running && countdown === 0 && now - lastActivity > SLEEP_AFTER_MS);

  const mood = $derived.by<Mood>(() => {
    if (countdown > 0) return "countdown";
    if (running) return "clicking";
    if (flash?.mood) return flash.mood;
    if (sleepy && !flash) return "sleepy";
    return "idle";
  });

  const expression = $derived.by<Expression | null>(() => {
    if (countdown > 0) return null;
    if (flash) return flash.face;
    if (running && barred) return F("teary", "wavy", { brows: "worried" });
    if (running && hovering) return F("wide", "o", { fx: ["question"] });
    if (running && runLine) return runLine.face;
    if (newYearIn > 0 && !running) return F("star", "open", { fx: ["sparkles"] });
    if (offering && !running) return NEWS.face;
    if (asking && !running) return QUESTION.face;
    return null;
  });

  const hotkeyLabel = $derived(listening && prettyHotkey(listening));

  const speech = $derived.by(() => {
    if (travel) return percent > 0 ? `fetching the new me… ${percent}%` : "fetching the new me…";
    if (countdown > 0) {
      if (countdown === 3) return "3… get ready!";
      if (countdown === 2) return settings.positionMode === "cursor" ? "2… point me at the spot!" : "2…";
      return "1… here we go!";
    }
    if (newYearIn > 0 && !running) return `${newYearIn}…`;
    if (flash) return flash.text;
    if (running && barred) return "windows won't let me click in that app. start me as administrator too?";
    if (running && hovering) return settings.positionMode === "cursor" ? "move off my window to glorp!" : "i'm sitting on your spot! move me away?";
    if (running && runLine) return lineText(runLine, ctx());
    if (running) return "glorp glorp!";
    if (offering) return lineText(NEWS, ctx());
    if (asking) return lineText(QUESTION, ctx());
    if (mood === "sleepy") return "zzz… glorp…";
    return hotkeyLabel ? `press ${hotkeyLabel} and i'll glorp!` : "press the big button and i'll glorp!";
  });

  const remaining = $derived.by(() => {
    if (settings.repeatMode === "count") {
      return { label: "left", value: Math.max(0, settings.repeatCount - clicks).toLocaleString() };
    }
    if (settings.repeatMode === "time") {
      const left = running ? settings.durationSecs - (clock - runStartedAt) / 1000 : settings.durationSecs;
      return { label: "time left", value: fmtClock(left) };
    }
    return { label: "repeat", value: "∞" };
  });

  /** A milestone reached while hidden, still to be celebrated. */
  let missedParty = 0;
  function party(milestone: number) {
    react(brain.pick("milestone", lines.milestone), { milestone });
  }

  function poke(covered: boolean) {
    const reaction = brain.poke(Date.now(), sleepy);
    // Snow or leaves fly off him either way; if he's in a good mood, he has something to say about it.
    react(covered && theme.shakeOff && !brain.isGrumpy(Date.now()) ? brain.pick("shakeOff", theme.shakeOff) : reaction);
    wake();
    api.recordPoke().then((n) => (lifetime.pokes = n)).catch(() => {});
  }

  function pet() {
    if (running || brain.isGrumpy(Date.now())) return;
    react(brain.pick("pet", lines.pet));
  }

  function squeeze(phase: "long" | "release") {
    if (phase === "long") react({ ...brain.pick("holdLong", lines.holdLong), ms: 60_000 });
    else react(brain.pick("holdRelease", lines.holdRelease));
  }

  function wake() {
    lastActivity = Date.now();
    now = lastActivity;
  }

  // ---------------------------------------------------------------- persistence

  let saveTimer: ReturnType<typeof setTimeout> | undefined;
  let lastSaved: Settings = { ...DEFAULT_SETTINGS };
  $effect(() => {
    const snapshot = $state.snapshot(settings) as Settings;
    if (!loaded) return;
    clearTimeout(saveTimer);
    saveTimer = setTimeout(async () => {
      try {
        lastSaved = await api.updateSettings(snapshot);
      } catch (e) {
        // Only system-level settings (like start-with-Windows) can fail; roll them back.
        say(String(e), 3500, "sad");
        settings.autostart = lastSaved.autostart;
      }
    }, 250);
  });

  async function changeHotkey(accel: string): Promise<string | null> {
    try {
      const saved = await api.updateSettings({ ...$state.snapshot(settings), hotkey: accel } as Settings);
      settings.hotkey = saved.hotkey;
      react({ text: `new hotkey: ${prettyHotkey(accel)}!`, face: F("star", "grin", { anim: "hop", fx: ["sparkles"] }) });
      return null;
    } catch (e) {
      react({ text: "that key is taken :(", face: F("teary", "frown", { brows: "worried", anim: "shake" }) });
      return String(e);
    }
  }

  // ---------------------------------------------------------------- start / stop

  /** He says it once each time the page is new; his tab keeps saying it. */
  let toldHotkey = false;
  let recordingHotkey = $state(false);

  let countdownTimer: ReturnType<typeof setInterval> | undefined;

  function cancelCountdown() {
    clearInterval(countdownTimer);
    countdown = 0;
  }

  async function onMainButton() {
    if (travel) return;
    if (running) {
      await api.stop();
      return;
    }
    if (countdown > 0) {
      cancelCountdown();
      react({ text: "okay, never mind!", face: F("happy", "cat", { anim: "nod" }) });
      return;
    }
    // Give the user a moment to move the mouse where the clicks should go.
    flash = null;
    countdown = COUNTDOWN_FROM;
    countdownTimer = setInterval(async () => {
      countdown -= 1;
      if (countdown <= 0) {
        cancelCountdown();
        await api.start();
      }
    }, 1000);
  }

  function pickSpot() {
    if (picking) return;
    picking = true;
    react({ text: "hiding! click the spot you want", face: F("wink", "grin"), ms: 900 });
    setTimeout(() => api.pickLocation(), 700);
  }

  function runBegins(at: number) {
    running = true;
    runStartedAt = at;
    clock = Date.now();
    runLine = null;
    clearInterval(clockTimer);
    clockTimer = setInterval(() => {
      if (document.hidden) return;
      clock = Date.now();
      if (!runLine || clock - lastRunLineAt > CLICK_LINE_EVERY) {
        lastRunLineAt = clock;
        nextRunLine();
      }
    }, 250);
  }

  onMount(() => {
    const unlisten: Promise<() => void>[] = [];

    unlisten.push(on("covered", (covered) => void document.documentElement.classList.toggle("unseen", covered)));

    unlisten.push(
      on("clicker-state", ({ running: r, reason }) => {
        running = r;
        clearInterval(clockTimer);
        if (r) {
          runBegins(Date.now());
          cancelCountdown();
          flash = null;
          clicks = 0;
          avgCps = 0;
          cps = 0;
        } else {
          cps = 0;
          wake();
          const l = lines;
          if (reason === "done") {
            react(settings.repeatMode === "time" ? brain.pick("timeUp", l.timeUp) : brain.pick("done", l.done));
          } else if (clicks > 0) {
            react(brain.pick("stopped", l.stopped));
          }
        }
      }),
      on("clicker-stats", (s) => {
        if (s.clicks !== clicks) pulse += 1;
        clicks = s.clicks;
        cps = s.cps;
        runStartedAt = Date.now() - s.elapsedSecs * 1000;
        if (s.avgCps > 0) avgCps = s.avgCps;
      }),
      on("stats-updated", (s) => {
        const before = lifetime.totalClicks;
        lifetime = s;
        const hit = MILESTONES.filter((m) => before < m && s.totalClicks >= m).pop();
        // Let the "done" line show first, then party.
        // (or, if nobody's looking, save the party for when the window opens).
        if (hit && document.hidden) missedParty = hit;
        else if (hit) setTimeout(() => party(hit), 3000);
      }),
      on("hotkey", (now) => {
        const before = listening;
        listening = now;
        // Still being typed in, or it was him who changed it.
        if (!loaded || recordingHotkey) return;
        if (now !== settings.hotkey) tellAboutHotkey();
        else if (before !== now && !running) react({ text: `i got ${prettyHotkey(now)} back!`, face: F("star", "grin", { anim: "hop", fx: ["sparkles"] }) });
      }),
      on("barred", (now) => (barred = now)),
      on("update-found", (v) => {
        update = v;
        if (!v) offering = false;
      }),
      on("update-progress", (p) => (percent = p.percent)),
      on("speed-changed", (ms) => (settings.intervalMs = ms)),
      on("pokes", (n) => (lifetime.pokes = n)),
      on("pick-result", (p) => {
        picking = false;
        if (p) {
          settings.fixedX = p.x;
          settings.fixedY = p.y;
          react({ text: `got it! (${p.x}, ${p.y})`, face: F("star", "grin", { anim: "hop", fx: ["sparkles"] }) });
        } else {
          react({ text: "never mind then!", face: F("happy", "cat", { anim: "nod" }) });
        }
      }),
    );

    (async () => {
      try {
        settings = await api.getSettings();
        lastSaved = { ...settings };
        const run = await api.getRun();
        openKept(run.life);
        lifetime = await api.getStats();
        clicks = run.running ? 0 : run.last.clicks;
        avgCps = run.running ? 0 : run.last.avgCps;
        if (run.running) runBegins(Date.now());
        listening = run.hotkey;
        barred = run.barred;
        version = run.version;
        update = run.update;
        offerAt = recall("offerAt", 0);
        if (run.brandNew) travel = "gone";
        tab = recall("tab", tab);
        tryingOn = SPECIAL_DAYS.find((d) => d.id === recall<string>("tryingOn", "")) ?? null;
        pretend = recall("pretend", pretend);
      } catch {
        /* keep defaults */
      }
      // A new season since he was last open? Then he starts in the old one and it changes in front of you.
      const season = seasonKey(calendar, place.lat);
      if (settings.followSeasons && settings.seasonSeen !== season) {
        if (settings.seasonSeen) arriving = true;
        else settings.seasonSeen = season;
      }
      look = { theme: wantedTheme, phase, special: wantedSpecial };
      applyTheme(look.theme, look.phase);
      loaded = true;
      // Let the first frame paint before showing the window.
      requestAnimationFrame(() => requestAnimationFrame(() => api.ready()));
      setTimeout(async () => {
        if (travel) {
          await comeDown("down");
          greeted = true;
          react({ text: `tadaa! i'm the new me, ${version}!`, face: F("star", "scream", { anim: "spin", fx: ["sparkles"] }), ms: 4200 });
          welcomeSeason();
          return;
        }
        if (document.hidden) return;
        const before = recall<Left | null>("left", null);
        if (!before) return greet();
        // The page was let go while he was in the tray, so this is another time he's opened.
        greeted = before.greeted;
        missedParty = before.missedParty || (MILESTONES.filter((m) => before.total < m && lifetime.totalClicks >= m).pop() ?? 0);
        comeBack(before);
        welcomeSeason();
      }, 500);
    })();

    // Started in the tray, he saves his hello for when the window first opens.
    let greeted = false;
    interface Left {
      at: number;
      total: number;
      greeted: boolean;
      missedParty: number;
    }
    const greet = () => {
      greeted = true;
      react(brain.pick("greeting", lines.greeting(today().getHours())));
      welcomeSeason();
    };
    // The new season blows in, or he asks whether he may follow them, once you've had a look at him.
    const welcomeSeason = () => {
      if (arriving) {
        setTimeout(() => {
          arriving = false;
          settings.seasonSeen = seasonKey(calendar, place.lat);
        }, 1600);
      } else if (!settings.seasonsAsked && seasonTheme(seasonAt(calendar, place.lat))) {
        setTimeout(() => (asking = true), 3000);
      }
    };

    // Once a second: sleepiness, forgiving after a grumpy spell, and random idle chatter.
    const heartbeat = () => {
      now = Date.now();
      // The season and the light move on while you watch (they catch up when he's opened again).
      if (today().getMinutes() !== calendar.getMinutes()) calendar = today();
      countDownTheYear();
      if (settings.followSeasons && !arriving && settings.seasonSeen !== seasonKey(calendar, place.lat)) {
        settings.seasonSeen = seasonKey(calendar, place.lat);
      }
      const sorry = brain.maybeForgive(now);
      if (sorry) {
        react(sorry);
        return;
      }
      if (listening !== settings.hotkey && !toldHotkey && !flash && !travel && !document.hidden) {
        toldHotkey = true;
        tellAboutHotkey();
      }
      if (update && !offering && now > offerAt && !(running || countdown > 0 || picking || flash || asking || travel || newYearIn > 0)) offering = true;
      const busy = running || countdown > 0 || picking || flash || sleepy || asking || offering || travel || newYearIn > 0 || document.hidden;
      if (!busy && now > nextIdleAt) react(brain.pick("idle", lines.idle));
    };
    let tick = setInterval(heartbeat, 1000);

    const comeBack = (left: Left) => {
      if (running || travel) return;
      const away = lifetime.totalClicks - left.total;
      if (missedParty) party(missedParty);
      else if (away > 0) react(brain.pick("workedAway", lines.workedAway), { away });
      else if (!greeted) greet();
      else if (now - left.at > 20_000) react(brain.pick("welcomeBack", lines.welcomeBack));
      greeted = true;
      missedParty = 0;
    };

    // Off screen (tray or minimized) he does nothing at all; back on screen he says hi again.
    let left: Left = { at: 0, total: 0, greeted: false, missedParty: 0 };
    const visibility = () => {
      clearInterval(tick);
      if (document.hidden) {
        left = { at: Date.now(), total: lifetime.totalClicks, greeted, missedParty };
        keep("left", left);
        return;
      }
      tick = setInterval(heartbeat, 1000);
      wake();
      clock = now;
      const seasonThen = seasonKey(calendar, place.lat);
      if (settings.followSeasons && seasonThen !== seasonKey(today(), place.lat)) arriving = true;
      calendar = today();
      if (greeted && arriving) welcomeSeason();
      comeBack(left);
    };
    document.addEventListener("visibilitychange", visibility);

    const noMenu = (e: MouseEvent) => {
      if (!(e.target instanceof HTMLInputElement)) e.preventDefault();
    };
    // Moving the mouse keeps him awake; noticing once a second is plenty.
    const stirred = () => {
      if (Date.now() - lastActivity > 1000) wake();
    };
    window.addEventListener("pointermove", stirred);
    window.addEventListener("keydown", wake);
    document.addEventListener("contextmenu", noMenu);
    const enter = () => (hovering = true);
    const leave = () => (hovering = false);
    document.documentElement.addEventListener("mouseenter", enter);
    document.documentElement.addEventListener("mouseleave", leave);

    return () => {
      unlisten.forEach((p) => p.then((u) => u()));
      clearInterval(tick);
      clearInterval(clockTimer);
      cancelCountdown();
      document.removeEventListener("visibilitychange", visibility);
      window.removeEventListener("pointermove", stirred);
      window.removeEventListener("keydown", wake);
      document.removeEventListener("contextmenu", noMenu);
      document.documentElement.removeEventListener("mouseenter", enter);
      document.documentElement.removeEventListener("mouseleave", leave);
    };
  });

  const tabs = [
    { id: "speed", label: "Speed", icon: "clock" },
    { id: "mouse", label: "Mouse", icon: "cursor" },
    { id: "stats", label: "Stats", icon: "chart" },
    { id: "glorp", label: "Glorp", icon: "sparkle" },
  ] as const;
  const tabIndex = $derived(tabs.findIndex((t) => t.id === tab));
</script>

<div class="app" class:ready={loaded}>
  <TitleBar {running} />

  {#if loaded}
  <Hero
    {theme}
    phase={look.phase}
    {special}
    asking={(asking || offering) && !flash && !running && countdown === 0 && !travel}
    answers={offering ? ["yes please!", "not now"] : ["yes please!", "no thanks"]}
    {travel}
    {mood}
    {cps}
    {speech}
    {expression}
    {pulse}
    onpoke={poke}
    onpet={pet}
    onsqueeze={squeeze}
    year={calendar.getFullYear()}
    {gifts}
    {giftsWaiting}
    onunpack={unpack}
    onsay={react}
    onanswer={answer}
  />

  <div class="controls">
    <button
      type="button"
      class="go"
      class:running
      class:counting={countdown > 0}
      onclick={onMainButton}
    >
      <span class="go-icon">
        {#if countdown > 0}
          <span class="count">{countdown}</span>
        {:else}
          <Icon name={running ? "stop" : "play"} size={20} filled />
        {/if}
      </span>
      <span class="go-label">
        {#if running}Stop glorping{:else if countdown > 0}Starting… (tap to cancel){:else}Start glorping{/if}
      </span>
      <span class="go-keys">
        {#each listening ? hotkeyParts(listening) : [] as k, i (i)}<kbd>{k}</kbd>{/each}
      </span>
    </button>

    <div class="stats">
      <div class="stat">
        <span class="label">clicks</span>
        <span class="value">{clicks.toLocaleString()}</span>
      </div>
      <div class="stat">
        <span class="label">avg speed</span>
        <span class="value">{fmtCps(avgCps)}<small>/s</small></span>
      </div>
      <div class="stat">
        <span class="label">{remaining.label}</span>
        <span class="value">{remaining.value}</span>
      </div>
    </div>
  </div>

  <nav class="tabs" style="--i:{tabIndex}">
    <span class="tab-pill" aria-hidden="true"></span>
    {#each tabs as t (t.id)}
      <button type="button" class:on={tab === t.id} onclick={() => (tab = t.id)}>
        <Icon name={t.icon} size={16} />{t.label}
      </button>
    {/each}
  </nav>

  <main class="panel">
    {#key tab}
      <div class="panel-inner" in:fly={{ y: 10, duration: 260, easing: cubicOut }}>
        {#if tab === "speed"}
          <SpeedPanel bind:settings />
        {:else if tab === "mouse"}
          <MousePanel bind:settings {picking} onpick={pickSpot} />
        {:else if tab === "stats"}
          <StatsPanel stats={lifetime} onreset={async () => (lifetime = await api.resetStats())} />
        {:else}
          <GlorpPanel bind:settings {theme} {phase} {calendar} lat={place.lat} wearing={special} {tryingOn} ontry={tryOn} onhotkey={changeHotkey} bind:recordingHotkey {listening} {version} {update} canUpdate={!running && countdown === 0 && !travel} onlook={lookForUpdate} onupdate={becomeNew} onquit={() => api.quit()} />
        {/if}
      </div>
    {/key}
  </main>
  {/if}
</div>

{#if gusting}<Gust season={wantedTheme.season ?? "winter"} />{/if}

<style>
  .app {
    height: 100vh;
    display: flex;
    flex-direction: column;
    opacity: 0;
    transition: opacity 0.3s;
  }
  .app.ready {
    opacity: 1;
  }

  .controls {
    padding: 12px 12px 0;
    display: flex;
    flex-direction: column;
    gap: 10px;
  }
  .go {
    position: relative;
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    height: 58px;
    padding: 0 10px 0 8px;
    border: 0;
    border-radius: 999px;
    cursor: pointer;
    font: inherit;
    font-family: var(--font-display);
    font-weight: 600;
    font-size: 18px;
    color: var(--primary-text);
    background: linear-gradient(180deg, var(--primary), var(--primary-2));
    box-shadow:
      0 5px 0 color-mix(in srgb, var(--primary-2) 70%, #000),
      0 12px 22px -8px color-mix(in srgb, var(--primary-2) 70%, transparent);
    transition: transform 0.12s, box-shadow 0.12s, background 0.3s;
  }
  .go:hover {
    filter: brightness(1.04);
  }
  .go:active {
    transform: translateY(4px) scale(0.99);
    box-shadow:
      0 1px 0 color-mix(in srgb, var(--primary-2) 70%, #000),
      0 6px 12px -8px color-mix(in srgb, var(--primary-2) 70%, transparent);
  }
  .go.running {
    background: linear-gradient(180deg, var(--stop), var(--stop-2));
    box-shadow:
      0 5px 0 color-mix(in srgb, var(--stop-2) 70%, #000),
      0 12px 22px -8px color-mix(in srgb, var(--stop-2) 70%, transparent);
    color: #fff;
  }
  .go.running::before {
    content: "";
    position: absolute;
    inset: -4px;
    border-radius: inherit;
    border: 3px solid var(--stop);
    animation: halo 1.3s ease-out infinite;
    pointer-events: none;
  }
  .go.counting {
    background: linear-gradient(180deg, var(--accent-2), color-mix(in srgb, var(--accent-2) 70%, #000));
    box-shadow: 0 5px 0 color-mix(in srgb, var(--accent-2) 55%, #000);
    color: #fff;
  }
  .go-icon {
    width: 42px;
    height: 42px;
    flex: none;
    border-radius: 50%;
    display: grid;
    place-items: center;
    background: rgb(255 255 255 / 0.25);
  }
  .count {
    font-size: 22px;
    animation: tick 1s ease-out infinite;
  }
  .go-label {
    flex: 1;
    text-align: left;
    white-space: nowrap;
    text-shadow: 0 1px 0 rgb(0 0 0 / 0.12);
  }
  .counting .go-label {
    font-size: 15px;
  }
  .go-keys {
    display: flex;
    gap: 3px;
  }
  .go-keys kbd {
    background: rgb(255 255 255 / 0.25);
    border-color: rgb(255 255 255 / 0.35);
    color: inherit;
    box-shadow: none;
  }

  .stats {
    display: grid;
    grid-template-columns: repeat(3, 1fr);
    gap: 8px;
  }
  .stat {
    background: var(--surface);
    border: 1px solid var(--border);
    border-radius: 16px;
    padding: 6px 10px 7px;
    display: flex;
    flex-direction: column;
    align-items: center;
  }
  .stat .label {
    font-size: 11px;
    font-weight: 700;
    letter-spacing: 0.6px;
    text-transform: uppercase;
    color: var(--muted);
  }
  .stat .value {
    font-family: var(--font-display);
    font-weight: 600;
    font-size: 19px;
    color: var(--text);
    font-variant-numeric: tabular-nums;
    line-height: 1.2;
  }
  .stat small {
    font-size: 12px;
    color: var(--muted);
    margin-left: 1px;
  }

  .tabs {
    position: relative;
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    margin: 12px 12px 0;
    padding: 4px;
    background: var(--surface-3);
    border-radius: 18px;
    isolation: isolate;
  }
  .tab-pill {
    position: absolute;
    top: 4px;
    bottom: 4px;
    left: 4px;
    width: calc((100% - 8px) / 4);
    transform: translateX(calc(100% * var(--i)));
    background: var(--surface);
    border-radius: 14px;
    box-shadow: 0 2px 8px rgb(var(--shadow) / 0.14);
    transition: transform 0.4s cubic-bezier(0.34, 1.35, 0.5, 1);
    z-index: -1;
  }
  .tabs button {
    display: flex;
    align-items: center;
    justify-content: center;
    gap: 5px;
    font: inherit;
    font-family: var(--font-display);
    font-weight: 600;
    font-size: 13.5px;
    color: var(--text-soft);
    background: none;
    border: 0;
    padding: 8px 0;
    cursor: pointer;
    transition: color 0.2s, transform 0.12s;
  }
  .tabs button:active {
    transform: scale(0.94);
  }
  .tabs button.on {
    color: var(--text);
  }

  .panel {
    flex: 1;
    min-height: 0;
    overflow-y: auto;
    padding: 12px 12px 14px;
    scrollbar-gutter: stable;
  }
  .panel-inner {
    display: flex;
    flex-direction: column;
    gap: 10px;
  }

  @keyframes halo {
    0% { transform: scale(1); opacity: 0.8; }
    100% { transform: scale(1.06, 1.25); opacity: 0; }
  }
  @keyframes tick {
    0% { transform: scale(1.5); }
    30% { transform: scale(1); }
  }
</style>
