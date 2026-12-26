// Things that should still be there when you open him again.
//
// A while after the window is closed, the whole page is let go to save memory. What's in here
// comes back with the next one, but only within the same life: quitting Glorp starts afresh.

const KEY = "glorp-keep";

let life = "";
let things: Record<string, unknown> = {};

/** Call this once, before anything asks for something back. */
export function openKept(currentLife: string) {
  life = currentLife;
  try {
    const kept = JSON.parse(localStorage.getItem(KEY) ?? "null");
    if (life && kept?.life === life) things = kept.things;
  } catch {
    /* nothing kept, then */
  }
  // The page is always hidden for a while before it goes.
  document.addEventListener("visibilitychange", () => {
    if (document.hidden && life) localStorage.setItem(KEY, JSON.stringify({ life, things }));
  });
}

export const recall = <T>(name: string, otherwise: T): T => (name in things ? (things[name] as T) : otherwise);

export function keep(name: string, value: unknown) {
  things[name] = value;
}
