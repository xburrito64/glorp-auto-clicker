export type MouseButton = "left" | "right" | "middle";
export type ClickKind = "single" | "double";
export type RepeatMode = "forever" | "count" | "time";
export type PositionMode = "cursor" | "fixed";
export type IntervalUnit = "ms" | "s" | "cps";
export type DurationUnit = "s" | "min" | "h";

/** Mirrors `Settings` in src-tauri/src/settings.rs. */
export interface Settings {
  intervalMs: number;
  intervalUnit: IntervalUnit;
  jitterPct: number;
  button: MouseButton;
  clickKind: ClickKind;
  repeatMode: RepeatMode;
  repeatCount: number;
  durationSecs: number;
  durationUnit: DurationUnit;
  positionMode: PositionMode;
  fixedX: number;
  fixedY: number;
  hotkey: string;
  /** The theme picked by hand; the seasons take over while followSeasons is on. */
  theme: string;
  followSeasons: boolean;
  /** Dress up at Christmas and so on. */
  specialDays: boolean;
  /** False for people updating from before there were seasons: he asks them once. */
  seasonsAsked: boolean;
  /** The last season he showed arriving, like "2026-winter". */
  seasonSeen: string;
  /** Christmas: the day the last present was opened, and what was in each one so far ("hug" once he has it all). */
  giftDay: string;
  gifts: string[];
  autostart: boolean;
  startMinimized: boolean;
  /** Look for new versions by himself. */
  autoUpdate: boolean;
  /** The version he was the last time he was started. */
  versionSeen: string;
}

export const DEFAULT_SETTINGS: Settings = {
  intervalMs: 100,
  intervalUnit: "ms",
  jitterPct: 0,
  button: "left",
  clickKind: "single",
  repeatMode: "forever",
  repeatCount: 100,
  durationSecs: 60,
  durationUnit: "min",
  positionMode: "cursor",
  fixedX: 0,
  fixedY: 0,
  hotkey: "F6",
  theme: "glorp",
  followSeasons: true,
  specialDays: true,
  seasonsAsked: true,
  seasonSeen: "",
  giftDay: "",
  gifts: [],
  autostart: false,
  startMinimized: false,
  autoUpdate: true,
  versionSeen: "",
};

export interface ClickerStats {
  clicks: number;
  /** Clicks/sec over the last moment. */
  cps: number;
  /** Average clicks/sec since the run started. */
  avgCps: number;
  elapsedSecs: number;
}

/** Mirrors `LifetimeStats` in src-tauri/src/stats.rs. */
export interface LifetimeStats {
  totalClicks: number;
  totalSecs: number;
  sessions: number;
  longestSessionSecs: number;
  biggestSessionClicks: number;
  bestCps: number;
  leftClicks: number;
  rightClicks: number;
  middleClicks: number;
  doubleClicks: number;
  cpuSecs: number;
  cpuCores: number;
  accuracyWeighted: number;
  accuracySecs: number;
  pokes: number;
  firstSessionAt: number | null;
  daily: Record<string, number>;
}

export const EMPTY_STATS: LifetimeStats = {
  totalClicks: 0,
  totalSecs: 0,
  sessions: 0,
  longestSessionSecs: 0,
  biggestSessionClicks: 0,
  bestCps: 0,
  leftClicks: 0,
  rightClicks: 0,
  middleClicks: 0,
  doubleClicks: 0,
  cpuSecs: 0,
  cpuCores: 1,
  accuracyWeighted: 0,
  accuracySecs: 0,
  pokes: 0,
  firstSessionAt: null,
  daily: {},
};

/** Mirrors `RunReport` in src-tauri/src/lib.rs. */
export interface RunReport {
  /** Different every time Glorp is started. */
  life: string;
  running: boolean;
  /** The run that's going on, or else the last one. */
  last: ClickerStats;
  /** The shortcut that works right now, if any: another app may have the chosen one. */
  hotkey: string | null;
  /** Windows won't let him click where the mouse is. */
  barred: boolean;
  version: string;
  /** He's just been updated. */
  brandNew: boolean;
  /** A newer version that's waiting. */
  update: string | null;
}

/** Mirrors `Opening` in src-tauri/src/menu.rs: what the tray menu needs to know each time it opens. */
export interface MenuOpening {
  settings: Settings;
  /** The shortcut that works right now, if any. */
  hotkey: string | null;
  /** All he's met in this run is an app that Windows won't let him click in. */
  barred: boolean;
  /** A newer version is waiting. */
  update: boolean;
  running: boolean;
  /** In the run that's going on. */
  clicks: number;
  today: number;
  /** Counting down to the first click: the number he's at, or 0. */
  count: number;
  /** How long nothing has happened. */
  quietSecs: number;
  /** Where the middle of the tray icon is, from the window's left edge. */
  iconX: number;
  /** The menu hangs below the icon, not above it. */
  below: boolean;
}

export interface ClickerState {
  running: boolean;
  reason: "started" | "stopped" | "done";
}

export type Mood = "idle" | "countdown" | "clicking" | "celebrate" | "sleepy" | "poked" | "sad";
