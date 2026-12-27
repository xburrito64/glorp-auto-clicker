// The tray menu is always dark, like the taskbar it stands on: it wears the night colors of
// whatever look Glorp has. He and the things around him (snow, sand…) keep the light of the day.
import { getTheme, themeVars, type Theme } from "$lib/themes";
import type { Phase } from "$lib/seasons/sky";

const BUBBLEGUM_NIGHT = {
  "bg-2": "#33142f",
  surface: "#4a2145",
  "surface-3": "#663060",
  text: "#ffeef7",
  "text-soft": "#e8bcd7",
  border: "#6f3668",
  primary: "#ff86bf",
  "primary-2": "#e8559c",
  "primary-text": "#ffffff",
  stop: "#a98bff",
  "stop-2": "#7f5cf2",
  "accent-2": "#8f8bff",
};

export function menuVars(theme: Theme, phase: Phase): Record<string, string> {
  const own = themeVars(theme, phase);
  const night = theme.night ?? (theme.dark ? theme.vars : theme.id === "bubblegum" ? BUBBLEGUM_NIGHT : getTheme("glorp-night").vars);
  const panel = Object.entries(night).filter(([name]) => !name.startsWith("scene-") && !name.startsWith("glorp-"));
  return { ...own, ...Object.fromEntries(panel) };
}
