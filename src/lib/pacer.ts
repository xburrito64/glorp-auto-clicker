// Slows endless animations down when nobody is really looking.
//
// Natively the webview redraws at the monitor's full rate (143 times a second on a gaming
// monitor), and every redraw costs CPU, however small the movement. While paced, we hold the
// endless CSS animations and move them along ourselves at a lower rate: same speed, fewer
// frames. Short one-off reactions are left alone, so pokes and hops always stay smooth.

/** The html class that keeps moving parts on their own layers, so paced steps stay cheap. */
const CALM_CLASS = "calm";

export class Pacer {
  private fps = 0;
  /** Animations we're moving by hand, and where each one is (ms). */
  private held = new Map<Animation, number>();
  private last = 0;
  private timer: ReturnType<typeof setTimeout> | undefined;
  private frame = 0;

  /** 0 = native, full smoothness. */
  setRate(fps: number) {
    if (fps === this.fps) return;
    this.fps = fps;
    this.stopLoop();
    document.documentElement.classList.toggle(CALM_CLASS, fps > 0);
    if (fps > 0) {
      this.last = performance.now();
      this.step();
    } else {
      for (const a of this.held.keys()) if (a.playState === "paused") a.play();
      this.held.clear();
    }
  }

  destroy() {
    this.setRate(0);
  }

  private stopLoop() {
    clearTimeout(this.timer);
    cancelAnimationFrame(this.frame);
  }

  private step = () => {
    const now = performance.now();
    // After a pause (e.g. the window was minimized) continue where we were, don't jump.
    const dt = Math.min(now - this.last, 200);
    this.last = now;

    // Ask for the list once, then only write: reading playState per animation would make the
    // browser recalculate all styles every time.
    const next = new Map<Animation, number>();
    for (const a of document.getAnimations()) {
      let at = this.held.get(a);
      if (at === undefined) {
        const endless = a instanceof CSSAnimation && a.effect?.getTiming().iterations === Infinity;
        if (!endless) continue;
        at = Number(a.currentTime ?? 0);
        a.pause();
      }
      at += dt;
      a.currentTime = at;
      next.set(a, at);
    }
    this.held = next;

    // Wait most of the gap, then line up with the next real frame.
    this.timer = setTimeout(() => (this.frame = requestAnimationFrame(this.step)), Math.max(0, 1000 / this.fps - 5));
  };
}
