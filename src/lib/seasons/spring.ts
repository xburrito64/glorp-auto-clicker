// What Glorp says in spring.
import { F, type Reaction } from "$lib/expression";
import { L, type Extras } from "$lib/themes/glorp/lines";

export const springLines: Extras = {
  poke: [
    L("careful! something's growing up there", F("shiny", "small", { anim: "tilt", brows: "worried" })),
    L("i'm 97% slime, 3% pollen", F("closed", "smirk", { anim: "nod", fx: ["sparkles"] })),
    L("boop! like a bee", F("wink", "tongue", { anim: "poke" })),
  ],
  pet: [L("i'm blooming", F("closed", "cat", { anim: "sway", fx: ["hearts"], blush: 1 }))],
  idle: [
    L("achoo! …pollen", F("squint", "scream", { anim: "shake", fx: ["droplets"] })),
    L("ah… ah… ACHOO!", F("squint", "scream", { anim: "shake", fx: ["droplets"] })),
    L("i think i have a leaf on my head", F("normal", "wavy", { anim: "tilt", fx: ["question"] }), 3400),
    L("clicks make flowers grow. it's science", F("closed", "smirk", { anim: "nod" }), 3600),
    L("my ufo is a flower pot now", F("happy", "cat"), 3200),
    L("that patch of dirt needs flowers", F("shiny", "cat", { anim: "tilt" }), 3400),
    L("*sniffs a flower* …can i eat it?", F("star", "tongue", { fx: ["question"] }), 3400),
    L("worms are just very thin slimes", F("normal", "smirk", { anim: "nod" }), 3400),
  ],
  clicking: [L("grow, little flower, grow!", F("happy", "open")), L("click click bloom", F("closed", "grin"))],
  turbo: [L("SPRING CLEANING!", F("star", "scream", { fx: ["sparkles"] }))],
  welcomeBack: [L("look how much i've grown!", F("star", "open", { anim: "hop" }), 3000)],
  greeting: [L("everything's so green! like me!", F("star", "open", { anim: "hop", fx: ["sparkles"] }), 3400)],
};

export const springArrives = [
  L("spring! i can smell flowers!", F("star", "open", { anim: "spin", fx: ["sparkles"] }), 3400),
  L("bye bye scarf! hello sun!", F("happy", "open", { anim: "hop", fx: ["sparkles"] }), 3400),
];

/** His flower: sprout, bud, bloom. */
export const growLines: Record<number, Reaction> = {
  2: L("ooh, it's getting a bud!", F("shiny", "open", { anim: "nod", fx: ["sparkles"] }), 3200),
  3: L("I'M BLOOMING!", F("star", "scream", { anim: "spin", fx: ["sparkles", "hearts"] }), 4000),
};

export const rainLines = [
  L("rain! drink up, little sprout", F("happy", "open", { anim: "sway" }), 3400),
  L("drip drop glorp", F("closed", "cat", { anim: "sway", fx: ["notes"] }), 3200),
];
export const rainbowLines = [L("a rainbow!! make a wish!", F("star", "open", { anim: "hop", fx: ["sparkles"] }), 3400)];

/** Planting flowers in the patch of dirt; the last two are for the finished garden. */
export const gardenLines = [
  L("ooh, you planted something!", F("shiny", "open", { anim: "nod" })),
  L("another one!", F("happy", "open", { anim: "hop" })),
  L("a bee! hello, bee!", F("star", "open", { anim: "tilt", fx: ["hearts"] }), 3000),
  L("our garden is perfect", F("heart", "cat", { anim: "sway", fx: ["hearts"] }), 3200),
];
