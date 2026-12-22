import type { SpecialDay } from "$lib/seasons/calendar";
import type { Phase } from "$lib/seasons/sky";
import type { Season } from "$lib/seasons/calendar";
import type { Gift } from "$lib/seasons/winter";
import type { Reaction } from "$lib/expression";

export type Say = (r: Reaction) => void;

export interface SceneProps {
  phase: Phase;
  day: SpecialDay["id"] | null;
  say: Say;
}

export interface DayProps {
  phase: Phase;
  season: Season | undefined;
  say: Say;
  /** Goes up with the clicks. */
  lit: number;
  clicking: boolean;
  /** This year, for birthdays. */
  year: number;
  /** Christmas: what has been unpacked so far, and how many presents are still closed. */
  gifts: Gift[];
  giftsWaiting: number;
  onunpack: (gift: Gift | null) => void;
  /** Things that happen to Glorp himself. */
  stunt: (what: "beam" | "flip") => void;
}
