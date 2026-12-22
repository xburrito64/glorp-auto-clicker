# Glorp Clicker

A cute auto clicker for Windows, starring Glorp, a green slime alien cat.
How it's built and how to run it: see [README.md](README.md).

## Status

**0.2.1** (22.12.2026): Glorp costs practically nothing while he's in the tray or minimized.

Ideas still open: hold-down mode, click sequences over several saved spots, more themes and mascots.

## What matters

- Glorp is the heart of it: cute, playful, alive. Savings must never take that away while someone's with him.
- Closing the window tucks him into the tray; he keeps working from there.
- Clicks are exactly on time, whether the window is open or not.
- In the background he's a guest: nobody should ever find him near the top of Task Manager.

## Decisions

### When Glorp moves (0.2.1)

Hiding a window doesn't stop its webview. He kept drawing about 20 animations at the monitor's
143 frames per second into an invisible window: 26% of a CPU core, up to 68% on Aaron's PC.

| Glorp is… | Drawing | CPU (one core) |
|---|---|---|
| in the tray or minimized | nothing at all | about 0-1% (was 26%) |
| open, window active or mouse over him | full smoothness | about 23% |
| open, another app active | 30 fps | about 13% |
| asleep (left alone for a minute) | 15 fps | about 8% |

- `set_ui_awake` / `sync_ui_awake` in `src-tauri/src/lib.rs` put the webview to sleep and wake it.
  Every way of showing or hiding the window has to go through `show_main` / `hide_main`.
- `src/lib/pacer.ts` lowers the frame rate. A 60 fps cap was tested and saves nothing.
- The Glorps in the theme picker only move while hovered; three extra nonstop ones cost 9% more.
- What he'd have said to an empty room waits: the hello on first open, milestone parties, and how
  many clicks he did while hidden.

### Measuring CPU use

Don't trust Windows' normal CPU time (Task Manager, `TotalProcessorTime`) for this: it's sampled at
fixed ticks, and work in step with the monitor showed anything from 1% to 57% for the same thing.
Use `QueryProcessCycleTime`, over all of Glorp's processes including `msedgewebview2.exe`.
For tests, build with another `identifier`, so real settings and stats stay untouched.
