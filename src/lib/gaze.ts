// Where he looks: his face and eyes follow the mouse, a few pixels at most.
//
// Everything that moves in this app is meant to be a plain `transform` or `opacity` animation: those
// the browser moves by itself, at the monitor's full rate, without this page doing anything. Following
// the mouse can't be written down beforehand, but it can be written down from one glance to the next:
// each time the mouse moves, he gets a new finished curve from where he is (and how fast he's going)
// to where he should look. It's the curve of a soft spring, so one flows into the next.

/** How far he can turn, in his own 240x240 units. */
const REACH = { x: 6, y: 5 };
/** The spring: he lags about twice this behind the mouse, in ms. */
const SOFT_MS = 45;
/** By then he's there. */
const SETTLED_MS = SOFT_MS * 10;
const STEPS = 30;
/** Smaller changes can't be seen. */
const SEEN = 0.02;

interface Axis {
  at: number;
  speed: number;
  goal: number;
}

const still = (): Axis => ({ at: 0, speed: 0, goal: 0 });

function after(a: Axis, ms: number): Axis {
  const w = 1 / SOFT_MS;
  const off = a.at - a.goal;
  const c = a.speed + w * off;
  const fade = Math.exp(-w * ms);
  return { at: a.goal + (off + c * ms) * fade, speed: (a.speed - w * c * ms) * fade, goal: a.goal };
}

const clock = () => Number(document.timeline.currentTime ?? 0);

export class Gaze {
  private x = still();
  private y = still();
  private since = 0;
  private parts = new Map<SVGElement, { depth: number; anim?: Animation }>();

  /** Look there: each axis in -1..1, seen from the middle of his face. */
  aim(x: number, y: number) {
    const gx = Math.max(-1, Math.min(1, x)) * REACH.x;
    const gy = Math.max(-1, Math.min(1, y)) * REACH.y;
    if (Math.abs(gx - this.x.goal) < SEEN && Math.abs(gy - this.y.goal) < SEEN) return;
    const now = clock();
    this.x = { ...after(this.x, now - this.since), goal: gx };
    this.y = { ...after(this.y, now - this.since), goal: gy };
    this.since = now;
    for (const el of this.parts.keys()) this.glide(el);
  }

  /** Svelte action: this part of him follows, by `depth` of the way. */
  follow = (el: SVGElement, depth: number) => {
    this.parts.set(el, { depth });
    this.glide(el);
    return { destroy: () => void this.parts.delete(el) };
  };

  private glide(el: SVGElement) {
    const part = this.parts.get(el)!;
    const frames: Keyframe[] = [];
    for (let i = 0; i <= STEPS; i++) {
      const ms = (SETTLED_MS * i) / STEPS;
      const x = i === STEPS ? this.x.goal : after(this.x, ms).at;
      const y = i === STEPS ? this.y.goal : after(this.y, ms).at;
      frames.push({ transform: `translate(${(x * part.depth).toFixed(3)}px, ${(y * part.depth).toFixed(3)}px)` });
    }
    const before = part.anim;
    part.anim = el.animate(frames, { duration: SETTLED_MS, fill: "forwards" });
    // On the same clock as the curve before it, or he'd stop for a moment at every change.
    part.anim.startTime = this.since;
    before?.cancel();
  }
}
