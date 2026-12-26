// The conductor: every animation in the app moves at a pace we choose, not the monitor's.
//
// Left alone, the webview redraws at the monitor's full rate (143 times a second on a gaming
// monitor) as long as anything at all is moving, and every redraw has a fixed price that is the
// same for a drifting snowflake as for the whole window. So the number of redraws is what counts.
//
// All CSS animations are therefore held, and moved along together, in one redraw per step. The
// slow ones (snow, breathing) move less than a pixel per step, so few steps look the same as many.
// Quick ones (hops, confetti, clicking) get more steps for as long as they last.

/** Steps per second for each kind of movement. */
export interface Pace {
  /** Slow drifting and breathing, eyes following the mouse, and a button lighting up. */
  calm: number;
  /** Loops that go round within a second. */
  lively: number;
  /** Short one-off reactions. */
  quick: number;
}

/** Someone's here: the window is in use. */
const PACE_HERE: Pace = { calm: 20, lively: 30, quick: 60 };
/** Loops shorter than this are lively. */
const LIVELY_MS = 1000;
/** Transitions shorter than this are only small fades. */
const FADE_MS = 210;
const LAYER = "transform, opacity";
/** From this rate on we follow the monitor's own frames, for even spacing. */
const SYNC_FROM = 50;

interface Held {
  anim: CSSAnimation | CSSTransition;
  el: HTMLElement | SVGElement;
  /** Where it is, in ms. */
  at: number;
  kind: keyof Pace;
  delay: number;
  /** One round. */
  round: number;
  /** For one-offs: when it's over. */
  end: number;
  /** Parts of a round (0..1) in which nothing changes, like the time between two blinks. */
  rests: [number, number][];
}

/** Something else that moves in (calm) step. Returns true while it's still moving. */
export type Mover = (dt: number) => boolean;

/** The parts of a round in which none of the animated values change. */
function restsOf(effect: KeyframeEffect): [number, number][] {
  const tracks = new Map<string, { at: number; value: string }[]>();
  const stops = new Set<number>();
  for (const frame of effect.getKeyframes()) {
    const at = frame.computedOffset;
    stops.add(at);
    for (const [prop, value] of Object.entries(frame)) {
      if (prop === "offset" || prop === "computedOffset" || prop === "easing" || prop === "composite") continue;
      let track = tracks.get(prop);
      if (!track) tracks.set(prop, (track = []));
      track.push({ at, value: String(value) });
    }
  }
  const still = (from: number, to: number) =>
    [...tracks.values()].every((track) => {
      const before = track.findLast((k) => k.at <= from);
      const after = track.find((k) => k.at >= to);
      return before && after && before.value === after.value;
    });
  const order = [...stops].sort((a, b) => a - b);
  const rests: [number, number][] = [];
  for (let i = 1; i < order.length; i++) {
    if (!still(order[i - 1], order[i])) continue;
    const last = rests.at(-1);
    if (last && last[1] === order[i - 1]) last[1] = order[i];
    else rests.push([order[i - 1], order[i]]);
  }
  return rests;
}

class Pacer {
  private pace = PACE_HERE;
  private held = new Map<Animation, Held>();
  private movers = new Set<Mover>();
  private moving = false;
  private last = 0;
  private due = 0;
  private timer: ReturnType<typeof setTimeout> | undefined;
  private frame = 0;
  private started = false;
  private looking = false;
  /** Time since each kind last moved: slow ones sit out some of the steps the quick ones need. */
  private waited: Pace = { calm: 0, lively: 0, quick: 0 };

  start() {
    if (this.started) return;
    this.started = true;
    document.addEventListener("animationstart", this.look, true);
    document.addEventListener("animationcancel", this.drop, true);
    document.addEventListener("transitionrun", this.look, true);
    document.addEventListener("transitioncancel", this.drop, true);
    document.addEventListener("visibilitychange", this.visibility);
    this.take();
    this.plan();
  }

  stop() {
    if (!this.started) return;
    this.started = false;
    document.removeEventListener("animationstart", this.look, true);
    document.removeEventListener("animationcancel", this.drop, true);
    document.removeEventListener("transitionrun", this.look, true);
    document.removeEventListener("transitioncancel", this.drop, true);
    document.removeEventListener("visibilitychange", this.visibility);
    this.halt();
    for (const h of this.held.values()) {
      this.release(h);
      h.anim.play();
    }
  }

  setPace(pace: Pace) {
    this.pace = pace;
    this.replan();
  }

  /** Adds something that moves in step with everything else; returns how to remove it. */
  add(mover: Mover): () => void {
    this.movers.add(mover);
    return () => this.movers.delete(mover);
  }

  /** A mover has something to do again. */
  nudge() {
    if (this.moving) return;
    this.moving = true;
    this.replan();
  }

  private visibility = () => {
    this.halt();
    if (!document.hidden) this.plan();
  };

  /** New animations have started: take them over, all those of this moment at once. */
  private look = () => {
    if (this.looking) return;
    this.looking = true;
    queueMicrotask(() => {
      this.looking = false;
      if (this.started && this.take()) this.replan();
    });
  };

  private take(): boolean {
    let found = false;
    for (const anim of document.getAnimations()) {
      if (!(anim instanceof CSSAnimation || anim instanceof CSSTransition) || this.held.has(anim) || anim.playState !== "running") continue;
      const effect = anim.effect;
      if (!(effect instanceof KeyframeEffect) || !effect.target) continue;
      const { delay = 0, duration, iterations = 1, direction } = effect.getTiming();
      const round = Number(duration);
      const endless = iterations === Infinity;
      const at = Number(anim.currentTime ?? 0);
      anim.pause();
      // Its own layer: a step then only shifts it, and never repaints it.
      const el = effect.target as HTMLElement | SVGElement;
      if (anim instanceof CSSAnimation && !effect.pseudoElement) el.style.willChange = LAYER;
      this.held.set(anim, {
        anim,
        el,
        at,
        kind: endless ? (round < LIVELY_MS ? "lively" : "calm") : anim instanceof CSSTransition && round < FADE_MS ? "calm" : "quick",
        delay,
        round,
        end: endless ? Infinity : delay + round * iterations,
        rests: endless && round >= LIVELY_MS && direction === "normal" ? restsOf(effect) : [],
      });
      found = true;
    }
    return found;
  }

  private drop = (e: Event) => {
    const name = e instanceof TransitionEvent ? e.propertyName : (e as AnimationEvent).animationName;
    for (const h of this.held.values()) {
      const own = h.anim instanceof CSSTransition ? h.anim.transitionProperty : h.anim.animationName;
      // A new round of the same transition may already have taken its place: that one stays.
      if (h.el === e.target && own === name && h.anim.playState === "idle") this.release(h);
    }
  };

  private release(h: Held) {
    this.held.delete(h.anim);
    if (h.el.style.willChange !== LAYER) return;
    for (const other of this.held.values()) if (other.el === h.el) return;
    h.el.style.willChange = "";
  }

  private rate(): number {
    let rate = this.moving ? this.pace.calm : 0;
    for (const h of this.held.values()) rate = Math.max(rate, this.pace[h.kind]);
    return rate;
  }

  private halt() {
    clearTimeout(this.timer);
    cancelAnimationFrame(this.frame);
    this.timer = undefined;
    this.frame = 0;
    this.last = 0;
  }

  /** Something changed that may need a faster or slower rate. */
  private replan() {
    clearTimeout(this.timer);
    cancelAnimationFrame(this.frame);
    this.plan();
  }

  private plan() {
    if (!this.started || document.hidden) return;
    const rate = this.rate();
    const now = performance.now();
    if (rate === 0) {
      this.halt();
      return;
    }
    if (!this.last) this.last = this.due = now;
    const gap = 1000 / rate;
    if (rate >= SYNC_FROM) {
      this.frame = requestAnimationFrame(this.sync);
      return;
    }
    // Aim for even spacing: a step that came late doesn't push back all the ones after it.
    this.due = Math.min(Math.max(this.due + gap, now + 1), now + gap);
    this.timer = setTimeout(this.step, this.due - now);
  }

  /** Quick steps ride on the monitor's frames, skipping those that come too soon. */
  private sync = () => {
    if (performance.now() - this.last < 1000 / this.pace.quick - 3) this.frame = requestAnimationFrame(this.sync);
    else this.step();
  };

  private step = () => {
    const now = performance.now();
    // After a pause (e.g. the window was minimized) continue where we were, don't jump.
    const dt = Math.min(now - this.last, 200);
    this.last = now;

    // Half a step early is closer than half a step late.
    const turn = { calm: false, lively: false, quick: true };
    for (const kind of ["calm", "lively"] as const) {
      this.waited[kind] += dt;
      if (this.waited[kind] < 1000 / this.pace[kind] - dt / 2) continue;
      turn[kind] = true;
    }

    for (const h of this.held.values()) {
      if (!h.el.isConnected) {
        this.held.delete(h.anim);
        continue;
      }
      if (h.el.dataset.still !== undefined) continue;
      if (!turn[h.kind]) continue;
      const before = h.at;
      h.at += h.kind === "quick" ? dt : this.waited[h.kind];
      if (h.at >= h.end) {
        this.release(h);
        h.anim.finish();
      } else if (!resting(h, before, h.at)) {
        h.anim.currentTime = h.at;
      }
    }

    if (turn.calm) {
      let moving = false;
      for (const mover of this.movers) moving = mover(this.waited.calm) || moving;
      this.moving = moving;
    }
    for (const kind of ["calm", "lively"] as const) if (turn[kind]) this.waited[kind] = 0;
    this.plan();
  };
}

/** Nothing to see between these two moments, so nothing to redraw. */
function resting(h: Held, before: number, after: number): boolean {
  if (after < h.delay) return true;
  if (!h.rests.length || before < h.delay) return false;
  const from = (before - h.delay) / h.round;
  const to = (after - h.delay) / h.round;
  const turn = Math.floor(from);
  if (Math.floor(to) !== turn) return false;
  return h.rests.some(([a, b]) => from - turn >= a && to - turn <= b);
}

export const pacer = new Pacer();
