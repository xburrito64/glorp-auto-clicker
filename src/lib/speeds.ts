// The four speeds to pick from with one click, in his window and in the tray menu.
export const SPEEDS = [
  { label: "Chill", cps: 1 },
  { label: "Quick", cps: 10 },
  { label: "Turbo", cps: 30 },
  { label: "Glorpspeed", cps: 100 },
] as const;

export const isSpeed = (intervalMs: number, cps: number) => Math.abs(1000 / intervalMs - cps) < 0.001;
