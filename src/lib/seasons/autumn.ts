// What Glorp says in autumn.
import { F, type Reaction } from "$lib/expression";
import { L, type Extras } from "$lib/themes/glorp/lines";

export const autumnLines: Extras = {
  poke: [
    L("crunch!", F("wide", "grin", { anim: "poke" })),
    L("i'm 97% slime, 3% pumpkin spice", F("closed", "smirk", { anim: "nod", fx: ["sparkles"] })),
    L("i'm not changing color. nope", F("dots", "smirk", { anim: "tilt" })),
  ],
  pet: [L("cozy… so cozy…", F("closed", "cat", { anim: "sway", fx: ["hearts"], blush: 1 }))],
  idle: [
    L("leaves are tree confetti", F("star", "cat", { fx: ["sparkles"] }), 3200),
    L("a leaf stuck to me. he's family now", F("happy", "cat", { blush: 1 }), 3600),
    L("something's rustling over there…", F("wide", "small", { anim: "tilt", fx: ["question"] }), 3400),
    L("soup is hot slime. think about it", F("normal", "smirk", { anim: "nod" }), 3400),
    L("i raked the leaves. then i jumped in", F("wink", "grin"), 3400),
    L("the trees are getting naked!", F("wide", "o", { blush: 1 }), 3200),
    L("who's storing nuts in my ufo?", F("annoyed", "wavy", { fx: ["question"] }), 3400),
  ],
  clicking: [L("rustle rustle click", F("happy", "open")), L("falling for clicks", F("closed", "grin"))],
  turbo: [L("LEAF TORNADO!", F("star", "scream", { fx: ["sparkles"] })), L("whirl whirl whirl!", F("squint", "open"))],
  welcomeBack: [L("you're back! i kept the leaves warm", F("shiny", "open", { anim: "jiggle", fx: ["hearts"] }), 3200)],
  greeting: [L("sweater weather! i own one scarf", F("happy", "grin", { anim: "hop" }), 3400)],
};

export const autumnArrives = [
  L("whoosh! it's autumn!", F("star", "open", { anim: "spin", fx: ["sparkles"] }), 3400),
  L("leaves! so many leaves!", F("star", "scream", { anim: "hop", fx: ["sparkles"] }), 3400),
];

/** Poked while leaves have piled up on him. */
export const leavesOffLines = [
  L("fwoosh! my leaves!", F("wide", "o", { anim: "jiggle", fx: ["exclaim"] })),
  L("*shakes like a wet dog*", F("squint", "cat", { anim: "shake" })),
  L("i was being a bush", F("wide", "grin", { anim: "jiggle" })),
];

/** What hides in the leaf pile, in order. */
export const rustleLines: Reaction[] = [
  L("a hedgehog! can we keep him?", F("heart", "open", { anim: "hop", fx: ["hearts"] }), 3200),
  L("a mushroom! …don't eat it", F("shiny", "wavy", { anim: "tilt" }), 3000),
  L("so THAT's where my spoon went", F("wide", "grin", { anim: "nod", fx: ["exclaim"] }), 3200),
];

/** Woken up without being freed. */
export const buriedLine = L("mmf! i'm under here! dig me out!", F("wide", "wavy", { fx: ["exclaim"] }), 5000);
