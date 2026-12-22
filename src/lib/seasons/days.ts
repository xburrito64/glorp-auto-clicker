// What Glorp says on the other special days (Christmas and New Year are in winter.ts).
import { F, type Reaction } from "$lib/expression";
import { L, n, type Extras } from "$lib/themes/glorp/lines";

export const valentineLines: Extras = {
  poke: [
    L("my heart went boop", F("heart", "cat", { anim: "poke", fx: ["hearts"], blush: 1 })),
    L("*blushes in green*", F("closed", "cat", { anim: "jiggle", fx: ["blushlines"], blush: 1 })),
  ],
  idle: [
    L("roses are red, slime is green…", F("closed", "smirk", { anim: "sway", fx: ["notes"] }), 3400),
    L("will you be my clickentine?", F("shiny", "cat", { fx: ["hearts"], blush: 1 }), 3400),
    L("there's a letter for you! from me!", F("happy", "open", { anim: "hop", blush: 1 }), 3400),
  ],
  clicking: [L("one click, one kiss", F("closed", "kiss")), L("click click thump thump", F("heart", "open"))],
  greeting: [L("happy valentine's day, my human!", F("heart", "open", { anim: "hop", fx: ["hearts"], blush: 1 }), 3600)],
  onlyThisGreeting: true,
};
export const letterLines = [
  L((c) => (c.total > 0 ? `"${n(c.total)} clicks, and i liked every one"` : `"you're my favorite human"`), F("shiny", "cat", { fx: ["hearts"], blush: 1 }), 4200),
  L(`"dear human: glorp. love, glorp"`, F("closed", "cat", { fx: ["hearts"], blush: 1 }), 4000),
  L(`"you click with me"`, F("wink", "cat", { fx: ["hearts"], blush: 1 }), 4000),
];

export const patrickLines: Extras = {
  poke: [
    L("no pinching! i'm wearing green!", F("wide", "open", { anim: "shake", fx: ["exclaim"] })),
    L("i AM the green", F("closed", "smirk", { anim: "nod", fx: ["sparkles"] })),
  ],
  idle: [
    L("finally everyone dresses like me", F("star", "grin", { fx: ["sparkles"] }), 3400),
    L("*dances a tiny jig*", F("happy", "open", { anim: "jiggle", fx: ["notes"] }), 3200),
    L("i found a four-leaf clover. ate it", F("dots", "tongue"), 3400),
  ],
  clicking: [L("lucky click! lucky click!", F("star", "open"))],
  greeting: [L("happy st. patrick's day! go green!", F("happy", "open", { anim: "hop", fx: ["sparkles"] }), 3600)],
  onlyThisGreeting: true,
};
export const goldLines = [
  L("gold! we're rich! in chocolate!", F("star", "scream", { anim: "hop", fx: ["sparkles"] }), 3400),
  L((c) => `your lucky number is ${(c.total % 97) + 3}`, F("closed", "smirk", { anim: "nod", fx: ["sparkles"] }), 3600),
  L("hey, one for me too!", F("shiny", "open", { anim: "hop" }), 3000),
];

export const foolsLines: Extras = {
  poke: [
    L("glorp? never heard of him", F("dots", "flat", { anim: "tilt" })),
    L("i am a regular human. hello", F("dots", "flat", { anim: "nod" })),
    L("woof!", F("happy", "tongue", { anim: "hop" })),
  ],
  idle: [
    L("nobody knows it's me", F("normal", "smirk"), 3000),
    L("whatever you do, don't press that", F("wide", "small", { fx: ["sweat"] }), 3400),
    L("i ate the letter e. glorp th nd", F("dots", "flat"), 3400),
    L("your cursor is upside down. made you look", F("wink", "tongue"), 3800),
  ],
  clicking: [L("i'm not clicking. you are", F("dots", "smirk"))],
  greeting: [L("good day. i am new here", F("dots", "flat", { anim: "nod" }), 3400)],
  onlyThisGreeting: true,
};
export const flipLines = [
  L("I SAID DON'T PRESS IT", F("wide", "scream", { fx: ["exclaim"] }), 2800),
  L("again?!", F("squint", "scream"), 2600),
  L("whyyy", F("teary", "scream"), 2600),
];
export const flippedBackLines = [L("…april fools?", F("spiral", "wavy", { anim: "sway", fx: ["dizzy"] }), 3000)];

export const easterLines: Extras = {
  poke: [
    L("i have four ears now. i hear EVERYTHING", F("wide", "o", { anim: "shiver" }), 3200),
    L("hop!", F("happy", "open", { anim: "hop" })),
  ],
  idle: [
    L("i hid five eggs. i forgot where", F("wide", "wavy", { fx: ["sweat"] }), 3400),
    L("*wiggles nose*", F("closed", "cat", { anim: "jiggle" })),
    L("bunnies are just dry slimes", F("normal", "smirk", { anim: "nod" }), 3200),
  ],
  clicking: [L("hop hop click", F("happy", "open"))],
  greeting: [L("happy easter! find my five eggs!", F("star", "open", { anim: "hop", fx: ["sparkles"] }), 3800)],
  onlyThisGreeting: true,
};
export const eggLines: Reaction[] = [
  L("you found one! four to go!", F("happy", "open", { anim: "hop" })),
  L("two! you're good at this", F("star", "grin", { anim: "nod" })),
  L("three! getting warmer!", F("shiny", "open", { anim: "hop" })),
  L("four! one left…", F("wide", "grin", { anim: "nod", brows: "raised" })),
  L("ALL FIVE! egg champion!", F("star", "scream", { anim: "spin", fx: ["sparkles", "hearts"] }), 4000),
];

export const ufoLines: Extras = {
  poke: [
    L("take me to your clicker", F("dots", "flat", { anim: "nod" })),
    L("*foggy helmet noises*", F("squint", "wavy", { anim: "jiggle" })),
  ],
  idle: [
    L("that's my cousin blorp up there!", F("star", "open", { anim: "hop", fx: ["hearts"] }), 3400),
    L("unidentified? we have name tags", F("annoyed", "smirk"), 3400),
    L("glorp to mothership. send snacks", F("closed", "smirk", { anim: "nod" }), 3400),
    L("wave at the ufo! or click it…", F("wink", "cat"), 3400),
  ],
  clicking: [L("sending clicks into space", F("star", "open"))],
  greeting: [L("happy world ufo day! that's MY day!", F("star", "scream", { anim: "spin", fx: ["sparkles"] }), 3800)],
  onlyThisGreeting: true,
};
export const beamedLines = [
  L("blorp says hi! he smells like cheese", F("spiral", "grin", { anim: "sway", fx: ["dizzy"] }), 3600),
  L("again! again! again!", F("star", "open", { anim: "hop", fx: ["sparkles"] }), 3000),
  L("i left my stomach up there", F("spiral", "wavy", { anim: "sway", fx: ["dizzy"] }), 3400),
];

/** He came into the world with version 0.1.0, on 3 October 2026. */
export const GLORP_BORN = 2026;
export const ageIn = (year: number) => Math.max(1, year - GLORP_BORN);

export const birthdayLines: Extras = {
  poke: [
    L("birthday boop!", F("star", "open", { anim: "hop", fx: ["sparkles"] })),
    L("bow to the birthday slime", F("closed", "smirk", { anim: "nod" })),
  ],
  idle: [
    L("is that cake? is that MY cake?", F("star", "tongue", { anim: "jiggle", fx: ["question"] }), 3400),
    L("do i look older?", F("shiny", "wavy", { anim: "tilt", fx: ["question"] }), 3200),
    L("best birthday since the last one", F("happy", "open", { fx: ["hearts"] }), 3400),
  ],
  clicking: [L("birthday clicks for everyone!", F("star", "open"))],
  greeting: [L("it's my birthday! MY BIRTHDAY!", F("star", "scream", { anim: "spin", fx: ["sparkles", "hearts"] }), 3800)],
  onlyThisGreeting: true,
};
export const candleLines = [
  L("*pffft* i wished for more clicks", F("closed", "cat", { anim: "nod", fx: ["sparkles"] }), 3400),
  L("*pffft* i wished for you to stay", F("shiny", "cat", { anim: "nod", fx: ["hearts"], blush: 1 }), 3600),
  L("*pffft* can't tell you my wish. cake", F("wink", "tongue", { anim: "nod" }), 3400),
];
export const relitLines = [L("ooh! one more wish!", F("star", "open", { anim: "hop" }))];

export const halloweenLines: Extras = {
  poke: [
    L("BOO! did it work?", F("wide", "scream", { anim: "hop", fx: ["exclaim"] })),
    L("hocus pocus glorpus!", F("star", "grin", { anim: "spin", fx: ["sparkles"] })),
    L("i scared myself", F("teary", "wavy", { anim: "shiver" })),
  ],
  idle: [
    L("trick or treat? treat. always treat", F("shiny", "tongue"), 3400),
    L("mwahaha… *cough*", F("closed", "open", { anim: "shake" }), 3000),
    L("did that pumpkin just look at me?", F("wide", "wavy", { anim: "shiver", fx: ["sweat"] }), 3400),
    L("i'm dressed as a scary… me", F("normal", "smirk", { brows: "raised" }), 3200),
  ],
  clicking: [L("double, double, click and trouble", F("closed", "grin"))],
  greeting: [L("happy halloween! boooo-lorp!", F("star", "scream", { anim: "hop", fx: ["exclaim"] }), 3600)],
  onlyThisGreeting: true,
};
export const ghostLines = [
  L("AAAH! a ghost!!", F("wide", "scream", { anim: "shiver", fx: ["exclaim", "sweat"] }), 3000),
  L("oh, it's just gary", F("dots", "smirk", { anim: "nod" }), 3000),
  L("hi gary!", F("happy", "open", { anim: "hop" }), 2800),
];
