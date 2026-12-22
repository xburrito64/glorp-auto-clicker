// What Glorp says in winter, at Christmas and on New Year's.
import { F, type Reaction } from "$lib/expression";
import { L, n, type Extras } from "$lib/themes/glorp/lines";

export const winterLines: Extras = {
  poke: [
    L("brrr-lorp!", F("squint", "wavy", { anim: "shiver", blush: 1 })),
    L("your finger is cold!", F("wide", "scream", { anim: "shiver", fx: ["exclaim"] })),
    L("i'm 97% slime, 3% snowflake", F("closed", "smirk", { anim: "nod", fx: ["sparkles"] })),
    L("careful, i'm slightly frozen", F("dots", "wavy", { anim: "jiggle" })),
  ],
  pet: [
    L("so warm… don't stop", F("closed", "cat", { anim: "sway", fx: ["hearts"], blush: 1 })),
    L("you're better than a scarf", F("heart", "cat", { anim: "sway", fx: ["hearts"], blush: 1 })),
  ],
  idle: [
    L("*catches a snowflake*", F("closed", "tongue", { anim: "tilt", fx: ["sparkles"] }), 3000),
    L("snow is just crunchy slime", F("normal", "smirk", { anim: "nod" }), 3200),
    L("brrr… do you have cocoa?", F("shiny", "wavy", { anim: "shiver", fx: ["question"] }), 3200),
    L("slime freezes at… oh no.", F("wide", "wavy", { anim: "shiver", fx: ["sweat"] }), 3200),
    L("i knitted this scarf. no hands!", F("star", "grin", { blush: 1 }), 3400),
    L("i parked my ufo somewhere here…", F("normal", "small", { anim: "tilt", fx: ["question"] }), 3400),
    L("that snow pile looks lonely", F("shiny", "cat", { anim: "tilt" }), 3400),
    L("no two snowflakes are alike. or glorps", F("closed", "cat", { fx: ["sparkles"] }), 3400),
    L("it's so quiet when it snows", F("closed", "small"), 3200),
  ],
  clicking: [
    L("clicking keeps me warm!", F("happy", "open")),
    L("click by click by snowflake", F("closed", "grin")),
  ],
  turbo: [
    L("i'm melting the snow!", F("star", "scream", { fx: ["sweat"] })),
    L("who needs a heater?!", F("squint", "grin", { fx: ["sweat"] })),
  ],
  welcomeBack: [
    L("quick, close the door! brrr", F("squint", "open", { anim: "shiver" }), 3000),
    L("you're back! i got snowed on", F("shiny", "open", { anim: "jiggle", fx: ["hearts"] }), 3000),
  ],
  greeting: [L("hi! it's snowing in here!", F("star", "open", { anim: "hop", fx: ["sparkles"] }), 3000)],
};

/** The moment winter arrives. */
export const winterArrives = [
  L("woooah, it's winter!", F("star", "open", { anim: "spin", fx: ["sparkles"] }), 3400),
  L("snow! snow! SNOW!", F("star", "scream", { anim: "hop", fx: ["sparkles"] }), 3400),
];

/** Poked while there's a good pile of snow on his head. */
export const snowOffLines = [
  L("hey, i was collecting that!", F("wide", "o", { anim: "jiggle", fx: ["exclaim"] })),
  L("*shakes off the snow*", F("squint", "cat", { anim: "shake" })),
  L("oh! i can see again", F("wide", "grin", { anim: "jiggle" })),
  L("phew, that was getting heavy", F("closed", "o", { anim: "boing" })),
];

/** Building the snow-glorp, click by click. The last one is for knocking it over. */
export const snowmanLines = [
  L("ooh, what are you building?", F("shiny", "open", { anim: "tilt", fx: ["question"] })),
  L("wait… are those ears?", F("wide", "cat", { anim: "nod", brows: "raised" })),
  L("it's ME! i love him!", F("heart", "open", { anim: "hop", fx: ["hearts"] }), 3200),
  L("noooo! snow-glorp!", F("teary", "scream", { anim: "shake", brows: "worried" }), 3000),
];

export const christmasLines: Extras = {
  poke: [
    L("ho ho glorp!", F("happy", "open", { anim: "hop", fx: ["sparkles"] })),
    L("my antenna is the pompom!", F("star", "grin", { anim: "nod", fx: ["sparkles"] })),
    L("jingle!", F("wink", "open", { anim: "jiggle", fx: ["notes"] })),
  ],
  idle: [
    L("*hums jingle blorps*", F("closed", "o", { anim: "sway", fx: ["notes"] }), 3200),
    L("was i on the nice list?", F("shiny", "wavy", { brows: "worried", fx: ["question"] }), 3200),
    L("i left cookies out. then i ate them", F("dots", "smirk", { fx: ["sweat"] }), 3400),
    L("is that present for me??", F("star", "open", { anim: "jiggle", fx: ["question"] }), 3200),
  ],
  clicking: [L("each click lights a light!", F("star", "open")), L("dashing through the clicks", F("happy", "open"))],
  greeting: [
    L("merry glorpmas!", F("happy", "open", { anim: "hop", fx: ["sparkles"] }), 3400),
    L("ho ho ho! i mean… glorp!", F("star", "grin", { anim: "hop", fx: ["sparkles"] }), 3400),
  ],
  onlyThisGreeting: true,
};

/** What can be in the presents: one for every day of Christmas, and everything found stays until it's over. */
export const GIFTS = ["slime", "nose", "mouse", "box", "star", "socks", "cane"] as const;
export type Gift = (typeof GIFTS)[number];

export const giftLines: Record<Gift | "hug" | "tomorrow" | "all", Reaction> = {
  slime: L("a baby slime! i'll call him blip!", F("heart", "scream", { anim: "hop", fx: ["hearts"] }), 3800),
  nose: L("a red nose! it GLOWS!", F("star", "open", { anim: "spin", fx: ["sparkles"] }), 3600),
  mouse: L("a tiny mouse! to click with me!", F("star", "scream", { anim: "hop", fx: ["sparkles"] }), 3600),
  box: L("a box!! if i fits, i sits", F("heart", "cat", { anim: "jiggle", fx: ["hearts"] }), 3800),
  star: L("a star! right to the top with it!", F("star", "open", { anim: "hop", fx: ["sparkles"] }), 3600),
  socks: L("socks! i have no feet. i love them!", F("heart", "open", { anim: "hop", fx: ["hearts"] }), 3800),
  cane: L("a candy cane! as big as me!", F("star", "tongue", { anim: "hop", fx: ["sparkles"] }), 3600),
  hug: L("it's full of hugs!", F("heart", "open", { anim: "sway", fx: ["hearts"], blush: 1 }), 3800),
  all: L("i got everything i wanted. and you!", F("heart", "cat", { anim: "sway", fx: ["hearts"], blush: 1 }), 3600),
  tomorrow: L("tomorrow there's a new one!", F("shiny", "cat", { anim: "nod" }), 3000),
};

export const newYearLines: Extras = {
  poke: [
    L("party glorp!", F("happy", "open", { anim: "spin", fx: ["sparkles"] })),
    L("careful, my hat is pointy", F("wink", "smirk", { anim: "tilt" })),
  ],
  idle: [
    L("ooooh! aaaah!", F("star", "o", { anim: "nod", fx: ["sparkles"] }), 3000),
    L("my resolution: more clicks", F("closed", "smirk", { anim: "nod" }), 3200),
    L((c) => (c.total > 0 ? `${n(c.total)} clicks. what a year!` : "new year, new clicks!"), F("happy", "grin", { fx: ["sparkles"] }), 3400),
  ],
  greeting: [
    L("happy new year!", F("star", "open", { anim: "spin", fx: ["sparkles"] }), 3400),
    L("it's party time!", F("happy", "open", { anim: "hop", fx: ["sparkles", "notes"] }), 3400),
  ],
  onlyThisGreeting: true,
};

/** Woken up without being freed. */
export const snowedInLine = L("mmf! i'm snowed in! click me free!", F("wide", "wavy", { fx: ["exclaim"] }), 5000);
