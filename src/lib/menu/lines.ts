// What Glorp says in the tray menu, besides his usual reactions to being poked.
import { F, type Reaction } from "$lib/expression";
import { L } from "$lib/themes/glorp/lines";

/** How he looks at what you're pointing at. */
export const FACES = {
  start: F("star", "open", { fx: ["sparkles"], blush: 1 }),
  stop: F("shiny", "cat"),
  open: F("happy", "open", { blush: 1 }),
  quit: F("teary", "frown", { brows: "worried" }),
  bye: F("teary", "small", { brows: "worried" }),
  held: F("annoyed", "smirk", { brows: "raised" }),
  waking: F("wide", "o"),
};

export const quitLines = ["you're leaving me?", "wait, really?", "but… who will glorp?", "don't gooo"];
export const phewLines: Reaction[] = [
  L("phew.", F("closed", "open", { anim: "melt" }), 1500),
  L("i knew you'd stay!", F("shiny", "open", { anim: "hop", fx: ["hearts"], blush: 1 }), 1700),
  L("don't scare me like that", F("teary", "cat", { anim: "nod" }), 1900),
];

/** Slime has no hands. For the menu he makes some. */
export const pawLines: Reaction[] = [
  L("look, i grew paws!", F("star", "open", { anim: "hop", fx: ["sparkles"] })),
  L("i'm just hanging out here", F("wink", "grin", { anim: "nod" })),
  L("cozy up here in the tray", F("closed", "cat", { blush: 1 })),
];

/** Stopped before he got to a single click. */
export const nothingYet = L("okay, back to chilling", F("happy", "cat", { anim: "nod" }));

/** For each of the four speeds, slowest first, and for his own person's speed. */
export const speedLines: Reaction[] = [
  L("niiice and slow", F("closed", "cat", { anim: "sway" })),
  L("quick it is!", F("happy", "grin", { anim: "hop" })),
  L("turbo paws, ready!", F("star", "grin", { anim: "jiggle", fx: ["sparkles"] })),
  L("GLORPSPEED!!!", F("star", "scream", { anim: "boing", fx: ["sparkles"] })),
  L("your very own speed", F("wink", "cat", { anim: "nod" })),
];
