// Which season it is, and which days are special.
import type { Outfit } from "$lib/themes";
import type { Extras } from "$lib/themes/glorp/lines";
import { birthdayLines, easterLines, foolsLines, halloweenLines, patrickLines, ufoLines, valentineLines } from "./days";
import { christmasLines, newYearLines } from "./winter";

export type Season = "spring" | "summer" | "autumn" | "winter";
const ORDER: Season[] = ["winter", "spring", "summer", "autumn"];

/** Seasons start on the 1st of March, June, September and December, and swap places down south. */
export function seasonAt(at: Date, lat: number): Season {
  const quarter = Math.floor(((at.getMonth() + 1) % 12) / 3);
  return ORDER[(quarter + (lat < 0 ? 2 : 0)) % 4];
}

export const seasonBefore = (s: Season) => ORDER[(ORDER.indexOf(s) + 3) % 4];

/** Names one particular season, like "2026-winter" (still that one in January 2027). */
export function seasonKey(at: Date, lat: number): string {
  const year = at.getMonth() < 2 ? at.getFullYear() - 1 : at.getFullYear();
  return `${year}-${seasonAt(at, lat)}`;
}

export function nextSeason(at: Date, lat: number): { season: Season; from: Date } {
  const from = new Date(at.getFullYear(), Math.floor((at.getMonth() + 1) / 3) * 3 + 2, 1);
  return { season: seasonAt(from, lat), from };
}

export interface SpecialDay {
  id: "christmas" | "newyear" | "valentine" | "patrick" | "easter" | "fools" | "ufo" | "birthday" | "halloween";
  name: string;
  outfit: Outfit;
  lines: Extras;
  /** First and last day, for the one that starts in this year. */
  dates: (year: number) => [Date, Date];
}

/** Easter Sunday (the usual formula for the western churches). */
export function easterSunday(y: number): Date {
  const a = y % 19;
  const b = Math.floor(y / 100);
  const c = y % 100;
  const h = (19 * a + b - Math.floor(b / 4) - Math.floor((b - Math.floor((b + 8) / 25) + 1) / 3) + 15) % 30;
  const l = (32 + 2 * (b % 4) + 2 * Math.floor(c / 4) - h - (c % 4)) % 7;
  const m = Math.floor((a + 11 * h + 22 * l) / 451);
  const n = h + l - 7 * m + 114;
  return new Date(y, Math.floor(n / 31) - 1, (n % 31) + 1);
}
const easter = (y: number, plus: number) => {
  const d = easterSunday(y);
  return new Date(y, d.getMonth(), d.getDate() + plus);
};

/** Where two meet (Easter can fall on April 1), the first one in this list wins. */
export const SPECIAL_DAYS: SpecialDay[] = [
  { id: "christmas", name: "Christmas", outfit: { hat: "santa" }, lines: christmasLines, dates: (y) => [new Date(y, 11, 18), new Date(y, 11, 26)] },
  { id: "newyear", name: "New Year", outfit: { hat: "party" }, lines: newYearLines, dates: (y) => [new Date(y, 11, 31), new Date(y + 1, 0, 1)] },
  { id: "valentine", name: "Valentine's", outfit: { hat: "heart" }, lines: valentineLines, dates: (y) => [new Date(y, 1, 14), new Date(y, 1, 14)] },
  { id: "patrick", name: "St. Patrick's", outfit: { hat: "lucky" }, lines: patrickLines, dates: (y) => [new Date(y, 2, 17), new Date(y, 2, 17)] },
  // Good Friday to Easter Monday
  { id: "easter", name: "Easter", outfit: { hat: "bunny" }, lines: easterLines, dates: (y) => [easter(y, -2), easter(y, 1)] },
  { id: "fools", name: "April Fools'", outfit: { glasses: "disguise" }, lines: foolsLines, dates: (y) => [new Date(y, 3, 1), new Date(y, 3, 1)] },
  { id: "ufo", name: "UFO Day", outfit: { hat: "helmet" }, lines: ufoLines, dates: (y) => [new Date(y, 6, 2), new Date(y, 6, 2)] },
  // Glorp's birthday: the day version 0.1.0 came out
  { id: "birthday", name: "Glorp's birthday", outfit: { hat: "crown" }, lines: birthdayLines, dates: (y) => [new Date(y, 9, 3), new Date(y, 9, 3)] },
  { id: "halloween", name: "Halloween", outfit: { hat: "witch" }, lines: halloweenLines, dates: (y) => [new Date(y, 9, 25), new Date(y, 9, 31)] },
];

const startOfDay = (d: Date) => new Date(d.getFullYear(), d.getMonth(), d.getDate());

/** The current or next time this day comes around. */
export function nextDates(day: SpecialDay, at: Date): [Date, Date] {
  const t = startOfDay(at);
  for (let y = t.getFullYear() - 1; ; y++) {
    const dates = day.dates(y);
    if (dates[1] >= t) return dates;
  }
}

export function specialDayAt(at: Date): SpecialDay | null {
  return SPECIAL_DAYS.find((d) => nextDates(d, at)[0] <= startOfDay(at)) ?? null;
}

/** Whole days until a date (0 = today or already started). */
export const daysUntil = (d: Date, at: Date) => Math.max(0, Math.round((startOfDay(d).getTime() - startOfDay(at).getTime()) / 86_400_000));
