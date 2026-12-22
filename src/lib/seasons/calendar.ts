// Which season it is, and which days are special.
import type { Outfit } from "$lib/themes";
import type { Extras } from "$lib/themes/glorp/lines";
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
  id: "christmas" | "newyear";
  name: string;
  outfit: Outfit;
  lines: Extras;
  /** First and last day, for the one that starts in this year. */
  dates: (year: number) => [Date, Date];
}

export const SPECIAL_DAYS: SpecialDay[] = [
  {
    id: "christmas",
    name: "Christmas",
    outfit: { hat: "santa" },
    lines: christmasLines,
    dates: (y) => [new Date(y, 11, 18), new Date(y, 11, 26)],
  },
  {
    id: "newyear",
    name: "New Year",
    outfit: { hat: "party" },
    lines: newYearLines,
    dates: (y) => [new Date(y, 11, 31), new Date(y + 1, 0, 1)],
  },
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
export const daysUntil = (d: Date, at: Date) => Math.max(0, Math.round((d.getTime() - startOfDay(at).getTime()) / 86_400_000));
