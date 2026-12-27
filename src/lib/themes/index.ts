// Theme registry. A theme is a set of CSS variables plus a mascot component.
// To add a new theme: copy one below, change the colors, and (optionally) point
// `mascot` at a different character component in its own folder.
import type { Gaze } from "$lib/gaze";
import type { Component } from "svelte";
import Glorp from "./glorp/Glorp.svelte";
import { glorpLines, type Extras, type Lines } from "./glorp/lines";
import type { Expression, Reaction } from "$lib/expression";
import type { Phase } from "$lib/seasons/sky";
import type { Season } from "$lib/seasons/calendar";
import { autumnArrives, autumnLines, buriedLine, leavesOffLines } from "$lib/seasons/autumn";
import { springArrives, springLines } from "$lib/seasons/spring";
import { puddleLine, summerArrives, summerLines, unmeltLines } from "$lib/seasons/summer";
import { snowedInLine, snowOffLines, winterArrives, winterLines } from "$lib/seasons/winter";
import type { Mood } from "$lib/types";

/** What the mascot has on. */
export interface Outfit {
  hat?: "santa" | "party" | "heart" | "lucky" | "bunny" | "helmet" | "crown" | "witch";
  /** Shades sit on his forehead and come down for work. */
  glasses?: "shades" | "disguise";
  scarf?: "red" | "mustard";
  /** Something's growing on his head. */
  sprout?: boolean;
  /** Christmas presents he wears. */
  nose?: boolean;
  box?: boolean;
}

/** What the weather is doing to the mascot. */
export interface Weather {
  season: Season;
  /** Snow or leaves on him, or how melted he is: 0 = none, 1 = properly, up to 1.6 = buried or a puddle. */
  pile: number;
  /** Goes up each time it all flies off. */
  shaken: number;
  /** How much flew off that time. */
  chunk: number;
  /** Clicking really fast: steam in winter, a whirl of leaves in autumn. */
  turbo: boolean;
  /** The flower on his head, 0..3: sprout, leaves, bud, bloom. */
  bloom: number;
}

export interface MascotProps {
  mood: Mood;
  /** Current clicks per second, used to speed up animations. */
  cps: number;
  /** Where he looks. Without one, straight ahead. */
  look?: Gaze;
  /** A reaction's face, overriding the mood's default face. */
  expression?: Expression | null;
  /** True while the mascot is being squeezed (mouse held down on it). */
  held?: boolean;
  outfit?: Outfit;
  weather?: Weather | null;
  /** He hangs over an edge that hides his lower half: his body goes on below it, without any feet. */
  hanging?: boolean;
}

export interface Theme {
  id: string;
  name: string;
  blurb: string;
  dark: boolean;
  mascot: Component<MascotProps>;
  /** What the mascot says (and the faces it makes). */
  lines: Lines;
  /** CSS custom properties (without the leading `--`). */
  vars: Record<string, string>;
  /** Seasonal themes follow the sun: changes to `vars` around sunset, and at night. */
  glow?: Record<string, string>;
  night?: Record<string, string>;
  season?: Season;
  outfit?: Outfit;
  /** Seasonal lines, mixed in with `lines`. */
  extras?: Extras;
  /** Said when this season blows in. */
  arrives?: Reaction[];
  /** Said when he's poked and all the snow (or leaves, or melting) comes off. */
  shakeOff?: Reaction[];
  /** Said when he wakes up buried (or as a puddle) and needs a click to get out. */
  stuck?: Reaction;
}

const glorpGreen = {
  "glorp-light": "#d4ff9c",
  "glorp-mid": "#8fe866",
  "glorp-dark": "#45b84f",
  "glorp-outline": "#2a7f3c",
  "glorp-ear": "#c4f59a",
  "glorp-eye": "#1d2433",
  "glorp-blush": "#ff8fb1",
  "glorp-orb": "#e9ff7a",
};

export const themes: Theme[] = [
  {
    id: "glorp",
    name: "Slime Meadow",
    blurb: "fresh, minty, very glorp",
    dark: false,
    mascot: Glorp,
    lines: glorpLines,
    vars: {
      ...glorpGreen,
      "bg-1": "#f3fbe6",
      "bg-2": "#e6f6ff",
      "hero-1": "#e3f8cf",
      "hero-2": "#d8f0ff",
      surface: "#ffffff",
      "surface-2": "#f2f8ec",
      "surface-3": "#e6f2dc",
      text: "#24402c",
      "text-soft": "#5b7563",
      muted: "#93a898",
      primary: "#6fd65a",
      "primary-2": "#3fae4a",
      "primary-text": "#ffffff",
      accent: "#ff8fb1",
      "accent-2": "#b9a4ff",
      stop: "#ff6f91",
      "stop-2": "#f0487a",
      border: "#dcebd2",
      shadow: "36 90 44",
      bubble: "#ffffff",
      particle: "#9be58a",
    },
  },
  {
    id: "glorp-night",
    name: "Space Goo",
    blurb: "glorp's home planet, after dark",
    dark: true,
    mascot: Glorp,
    lines: glorpLines,
    vars: {
      ...glorpGreen,
      "glorp-light": "#e2ffae",
      "glorp-mid": "#96f06a",
      "glorp-dark": "#3dae57",
      "glorp-outline": "#1d5a36",
      "glorp-orb": "#fff27a",
      "bg-1": "#1a1535",
      "bg-2": "#241c4a",
      "hero-1": "#2b2160",
      "hero-2": "#1d2a55",
      surface: "#2a2352",
      "surface-2": "#332b61",
      "surface-3": "#3d3470",
      text: "#f1efff",
      "text-soft": "#bdb6e6",
      muted: "#8b83b8",
      primary: "#86e45e",
      "primary-2": "#48b851",
      "primary-text": "#12240f",
      accent: "#ff7eb6",
      "accent-2": "#a996ff",
      stop: "#ff6f9f",
      "stop-2": "#e84584",
      border: "#3e3677",
      shadow: "5 3 20",
      bubble: "#3a3170",
      particle: "#fff27a",
    },
  },
  {
    id: "bubblegum",
    name: "Bubblegum",
    blurb: "glorp's pink cousin, glorpina",
    dark: false,
    mascot: Glorp,
    lines: glorpLines,
    vars: {
      "glorp-light": "#ffe0f0",
      "glorp-mid": "#ffa6d2",
      "glorp-dark": "#ec6fae",
      "glorp-outline": "#b3437d",
      "glorp-ear": "#ffd0e7",
      "glorp-eye": "#3a1d33",
      "glorp-blush": "#ff5f9a",
      "glorp-orb": "#b9f3ff",
      "bg-1": "#fff4f9",
      "bg-2": "#f3efff",
      "hero-1": "#ffe3f1",
      "hero-2": "#ebe4ff",
      surface: "#ffffff",
      "surface-2": "#fdf1f7",
      "surface-3": "#f8e2ee",
      text: "#4a2340",
      "text-soft": "#86607b",
      muted: "#b99bb0",
      primary: "#ff86bf",
      "primary-2": "#e8559c",
      "primary-text": "#ffffff",
      accent: "#8fd8ff",
      "accent-2": "#c3a8ff",
      stop: "#9b7bff",
      "stop-2": "#7a57f0",
      border: "#f5dbe8",
      shadow: "120 40 90",
      bubble: "#ffffff",
      particle: "#ffb3d7",
    },
  },
  {
    id: "spring",
    name: "Spring",
    blurb: "flowers, and one on his head",
    dark: false,
    mascot: Glorp,
    lines: glorpLines,
    season: "spring",
    outfit: { sprout: true },
    extras: springLines,
    arrives: springArrives,
    vars: {
      ...glorpGreen,
      "bg-1": "#fff8fb",
      "bg-2": "#eef9e6",
      "hero-1": "#a8dcff",
      "hero-2": "#fdeaf4",
      surface: "#ffffff",
      "surface-2": "#fbf4f6",
      "surface-3": "#f3e6ec",
      text: "#3f3a2f",
      "text-soft": "#776f66",
      muted: "#a79d95",
      primary: "#8ed04c",
      "primary-2": "#5da52b",
      "primary-text": "#ffffff",
      accent: "#ff9cc4",
      "accent-2": "#b9a4ff",
      stop: "#ff7a9c",
      "stop-2": "#ea4b7a",
      border: "#f2dfe7",
      shadow: "104 74 84",
      bubble: "#ffffff",
      particle: "#ffb8d6",
      "scene-far": "#cdeac0",
      "scene-mid": "#b4e29a",
      "scene-ground": "#94d674",
      "scene-line": "#74bd58",
      "scene-tree": "#ffb3d1",
      "scene-window": "#d8f4ff",
    },
    glow: {
      "hero-1": "#b7a0e6",
      "hero-2": "#ffd0b8",
      "scene-far": "#d8bfe0",
      "scene-mid": "#c5cfa0",
      "scene-ground": "#a5cc7c",
      "scene-line": "#84ad62",
      "scene-tree": "#ff9ec2",
      "scene-window": "#ffe9a0",
    },
    night: {
      "bg-1": "#1d1a33",
      "bg-2": "#2b2145",
      "hero-1": "#1f2150",
      "hero-2": "#654a8c",
      surface: "#2f284f",
      "surface-2": "#39315d",
      "surface-3": "#453b6c",
      text: "#fbf0f8",
      "text-soft": "#d3bfdc",
      muted: "#9a88ad",
      primary: "#a9e46c",
      "primary-2": "#6dba3c",
      "primary-text": "#17260c",
      accent: "#ff9cc4",
      "accent-2": "#b9a4ff",
      stop: "#ff7a9f",
      "stop-2": "#e64c82",
      border: "#4a3f70",
      shadow: "8 4 24",
      bubble: "#443a6b",
      particle: "#ffb8d6",
      "scene-far": "#3d3f70",
      "scene-mid": "#3f6a68",
      "scene-ground": "#4f8a62",
      "scene-line": "#3c7050",
      "scene-tree": "#b9729f",
      "scene-window": "#ffe27a",
    },
  },
  {
    id: "summer",
    name: "Summer",
    blurb: "beach, shades, slightly melted",
    dark: false,
    mascot: Glorp,
    lines: glorpLines,
    season: "summer",
    outfit: { glasses: "shades" },
    extras: summerLines,
    arrives: summerArrives,
    shakeOff: unmeltLines,
    stuck: puddleLine,
    vars: {
      ...glorpGreen,
      "bg-1": "#fffdf3",
      "bg-2": "#dff5fb",
      "hero-1": "#55c0f3",
      "hero-2": "#d6f5ff",
      surface: "#ffffff",
      "surface-2": "#f2fafb",
      "surface-3": "#dff0f3",
      text: "#17414d",
      "text-soft": "#4d7580",
      muted: "#86a5ad",
      primary: "#2cc5d2",
      "primary-2": "#0f93a8",
      "primary-text": "#ffffff",
      accent: "#ff9d7a",
      "accent-2": "#8fa4ff",
      stop: "#ff7568",
      "stop-2": "#e84a48",
      border: "#cfe8ed",
      shadow: "14 78 96",
      bubble: "#ffffff",
      particle: "#8fe3ee",
      "scene-far": "#2bb0d6",
      "scene-mid": "#5cd0e2",
      "scene-ground": "#ffe5ab",
      "scene-line": "#efc77e",
      "scene-tree": "#3fa66a",
      "scene-window": "#e6fbff",
    },
    glow: {
      "hero-1": "#ff9a7c",
      "hero-2": "#ffe0a0",
      "scene-far": "#c56f94",
      "scene-mid": "#f0a08c",
      "scene-ground": "#ffd6a0",
      "scene-line": "#e6ac74",
      "scene-tree": "#5f7a5c",
      "scene-window": "#ffe9a0",
    },
    night: {
      "bg-1": "#0c1d33",
      "bg-2": "#123248",
      "hero-1": "#121f55",
      "hero-2": "#3a6ea8",
      surface: "#173450",
      "surface-2": "#1e4060",
      "surface-3": "#285072",
      text: "#eafaff",
      "text-soft": "#a9cddb",
      muted: "#7396a8",
      primary: "#52dbe6",
      "primary-2": "#22a6bd",
      "primary-text": "#07252d",
      accent: "#ffa588",
      "accent-2": "#9fb0ff",
      stop: "#ff7a7f",
      "stop-2": "#e34d5c",
      border: "#28506f",
      shadow: "2 10 24",
      bubble: "#234a6b",
      particle: "#8fe3ee",
      "scene-far": "#1c4a86",
      "scene-mid": "#2f6da6",
      "scene-ground": "#8d86ae",
      "scene-line": "#6f6a96",
      "scene-tree": "#1f4a50",
      "scene-window": "#ffe27a",
    },
  },
  {
    id: "autumn",
    name: "Autumn",
    blurb: "leaves, leaves, and a cozy scarf",
    dark: false,
    mascot: Glorp,
    lines: glorpLines,
    season: "autumn",
    outfit: { scarf: "mustard" },
    extras: autumnLines,
    arrives: autumnArrives,
    shakeOff: leavesOffLines,
    stuck: buriedLine,
    vars: {
      ...glorpGreen,
      "bg-1": "#fffaf1",
      "bg-2": "#fdecd7",
      "hero-1": "#ffd08c",
      "hero-2": "#fff1d8",
      surface: "#ffffff",
      "surface-2": "#fdf5ea",
      "surface-3": "#f6e6d1",
      text: "#4d2f1d",
      "text-soft": "#836450",
      muted: "#b0957f",
      primary: "#f59a43",
      "primary-2": "#db6a20",
      "primary-text": "#ffffff",
      accent: "#ff9b8a",
      "accent-2": "#b79ae8",
      stop: "#ec5f6a",
      "stop-2": "#cc3b50",
      border: "#f1ddc4",
      shadow: "110 62 24",
      bubble: "#ffffff",
      particle: "#f7b867",
      "scene-far": "#f3b877",
      "scene-mid": "#eda055",
      "scene-ground": "#e2934a",
      "scene-line": "#bf6d30",
      "scene-tree": "#d9602f",
      "scene-window": "#e4f6ff",
    },
    glow: {
      "hero-1": "#c77b9c",
      "hero-2": "#ffc48a",
      "scene-far": "#cf8079",
      "scene-mid": "#d07b50",
      "scene-ground": "#c9773f",
      "scene-line": "#9f5529",
      "scene-tree": "#a94434",
      "scene-window": "#ffe9a0",
    },
    night: {
      "bg-1": "#21152a",
      "bg-2": "#33202d",
      "hero-1": "#27184a",
      "hero-2": "#93505a",
      surface: "#38253a",
      "surface-2": "#442e45",
      "surface-3": "#533a52",
      text: "#fff2e6",
      "text-soft": "#dcbfb8",
      muted: "#a58792",
      primary: "#ffb365",
      "primary-2": "#ea8233",
      "primary-text": "#331505",
      accent: "#ff9b8a",
      "accent-2": "#b79ae8",
      stop: "#ff6f82",
      "stop-2": "#dd4560",
      border: "#573d55",
      shadow: "12 4 16",
      bubble: "#4e374f",
      particle: "#ffc27a",
      "scene-far": "#573357",
      "scene-mid": "#6e3f4d",
      "scene-ground": "#8a5144",
      "scene-line": "#6b3b38",
      "scene-tree": "#8c3f3c",
      "scene-window": "#ffe27a",
    },
  },
  {
    id: "winter",
    name: "Winter",
    blurb: "snow, a scarf, and a very cold slime",
    dark: false,
    mascot: Glorp,
    lines: glorpLines,
    season: "winter",
    outfit: { scarf: "red" },
    extras: winterLines,
    arrives: winterArrives,
    shakeOff: snowOffLines,
    stuck: snowedInLine,
    vars: {
      ...glorpGreen,
      "glorp-blush": "#ff7f9f",
      "bg-1": "#f4f9ff",
      "bg-2": "#e2edfb",
      "hero-1": "#a9cff5",
      "hero-2": "#e4f1ff",
      surface: "#ffffff",
      "surface-2": "#eff5fd",
      "surface-3": "#dde9f7",
      text: "#1f3654",
      "text-soft": "#53708f",
      muted: "#8aa2bb",
      primary: "#55b3f3",
      "primary-2": "#2b86d3",
      "primary-text": "#ffffff",
      accent: "#ff8fb1",
      "accent-2": "#939cf5",
      stop: "#ff6f91",
      "stop-2": "#e8406f",
      border: "#d2e2f3",
      shadow: "28 66 116",
      bubble: "#ffffff",
      particle: "#8cc8f7",
      "scene-far": "#c9e0f7",
      "scene-mid": "#dcebfa",
      "scene-ground": "#ffffff",
      "scene-line": "#b4d0ec",
      "scene-tree": "#5e93a8",
      "scene-window": "#d8f4ff",
      flake: "#ffffff",
    },
    glow: {
      "hero-1": "#8f9be0",
      "hero-2": "#ffc7b0",
      "scene-far": "#c3b2e0",
      "scene-mid": "#e3cfe6",
      "scene-ground": "#fff1f0",
      "scene-line": "#d5b6d3",
      "scene-tree": "#5f6f9c",
      "scene-window": "#ffe9a0",
    },
    night: {
      "bg-1": "#0f1932",
      "bg-2": "#182748",
      "hero-1": "#111c44",
      "hero-2": "#34508c",
      surface: "#1c2b50",
      "surface-2": "#24355f",
      "surface-3": "#2d4170",
      text: "#eef5ff",
      "text-soft": "#b2c6e6",
      muted: "#7f97bf",
      primary: "#7cccff",
      "primary-2": "#459fe6",
      "primary-text": "#0d1c33",
      stop: "#ff6f9f",
      "stop-2": "#e84584",
      border: "#304574",
      shadow: "3 8 24",
      bubble: "#2a3d6c",
      particle: "#a5dcff",
      "scene-far": "#2b4279",
      "scene-mid": "#4a659f",
      "scene-ground": "#a9c1ea",
      "scene-line": "#7f9bd0",
      "scene-tree": "#1d3560",
      "scene-window": "#ffe27a",
    },
  },
];

export const seasonTheme = (s: Season): Theme | undefined => themes.find((t) => t.season === s);

export function themeVars(theme: Theme, phase: Phase): Record<string, string> {
  return phase === "day" ? theme.vars : { ...theme.vars, ...theme[phase] };
}

export const isDark = (theme: Theme, phase: Phase) => theme.dark || (phase === "night" && !!theme.night);

export function getTheme(id: string): Theme {
  return themes.find((t) => t.id === id) ?? themes[0];
}

export function applyTheme(theme: Theme, phase: Phase = "day") {
  const root = document.documentElement;
  for (const [k, v] of Object.entries(themeVars(theme, phase))) root.style.setProperty(`--${k}`, v);
  root.dataset.theme = theme.id;
  root.style.colorScheme = isDark(theme, phase) ? "dark" : "light";
}
