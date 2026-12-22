// What Glorp says in summer.
import { F } from "$lib/expression";
import { L, type Extras } from "$lib/themes/glorp/lines";

export const summerLines: Extras = {
  poke: [
    L("splat!", F("squint", "tongue", { anim: "poke", fx: ["droplets"] })),
    L("i'm 97% slime, 3% sunscreen", F("closed", "smirk", { anim: "nod", fx: ["sparkles"] })),
    L("careful, i'm runny today", F("normal", "wavy", { anim: "jiggle", fx: ["sweat"] })),
  ],
  pet: [L("your hand is stuck now. sorry", F("happy", "tongue", { anim: "sway", fx: ["hearts"], blush: 1 }), 3000)],
  idle: [
    L("i'm not melting. i'm relaxing", F("closed", "smirk", { fx: ["sweat"] }), 3400),
    L("is there sand in my slime?", F("wide", "wavy", { fx: ["question"] }), 3200),
    L("one ice cream please. just pour it in", F("shiny", "tongue"), 3400),
    L("my ufo floats! i checked. twice", F("wink", "grin"), 3400),
    L("wanna play ball?", F("star", "open", { fx: ["question"] }), 3200),
    L("do fish click?", F("dots", "small", { fx: ["question"] }), 3000),
    L("the sun stole my sunglasses idea", F("annoyed", "smirk"), 3400),
  ],
  clicking: [L("shades down. work mode.", F("normal", "smirk")), L("clicks on the beach", F("happy", "open"))],
  turbo: [L("too cool to be this hot!", F("star", "scream", { fx: ["sweat"] })), L("HOT HOT HOT!", F("squint", "scream", { fx: ["sweat"] }))],
  welcomeBack: [L("you're back! i almost evaporated", F("teary", "open", { anim: "hop", fx: ["sweat"] }), 3200)],
  greeting: [L("beach day! beach day!", F("star", "open", { anim: "hop", fx: ["sparkles"] }), 3000)],
};

export const summerArrives = [
  L("summer! where are my shades?", F("star", "open", { anim: "spin", fx: ["sparkles"] }), 3400),
  L("beeeeach!", F("star", "scream", { anim: "hop", fx: ["sparkles"] }), 3400),
];

/** Poked while he's melted. */
export const unmeltLines = [
  L("SHLOOP! back in shape", F("wide", "grin", { anim: "boing", fx: ["droplets"] })),
  L("huh? i was a puddle?", F("wide", "o", { anim: "boing", fx: ["question"] })),
  L("*pulls himself together*", F("squint", "cat", { anim: "boing" })),
];

/** Beach ball rallies: every hit, five in a row, ten in a row, and a dropped ball. */
export const ballLines = {
  first: L("boop! back to you!", F("happy", "open", { anim: "nod" })),
  five: L("five! we're on fire!", F("star", "open", { anim: "hop", fx: ["sparkles"] })),
  ten: L("TEN! beach champions!", F("star", "scream", { anim: "spin", fx: ["sparkles", "hearts"] }), 3400),
  dropped: L("aww! again?", F("happy", "cat", { anim: "tilt", fx: ["question"] })),
};

/** Woken up without being freed. */
export const puddleLine = L("uh oh. i'm a puddle. poke me?", F("shiny", "wavy", { fx: ["sweat"] }), 5000);
