# Glorp Clicker

A cute auto clicker for Windows, starring Glorp, a green slime alien cat.
How it's built and how to run it: see [README.md](README.md).

## Status

**0.2.1** (22.12.2026, released): Glorp costs practically nothing while he's in the tray or minimized.

**0.3.0, finished but not released: the seasons.** All four seasons and nine special days are in.
Aaron "really really" likes them. He has one more thing he wants in before 0.3.0 is released.

Ideas still open: hold-down mode, click sequences over several saved spots, more themes and mascots.

## What matters

- Glorp is the heart of it: cute, playful, alive. Savings must never take that away while someone's with him.
- Closing the window tucks him into the tray; he keeps working from there.
- Clicks are exactly on time, whether the window is open or not.
- In the background he's a guest: nobody should ever find him near the top of Task Manager.

## Decisions

### Seasons (Aaron, 22.12.2026)

- The season happens *to* Glorp, it's not just other colors: he's slime, so each one does something
  different to him. He stays green. His ufo is in every season's scene.
- Seasons start on March 1, June 1, September 1 and December 1, and are swapped in the southern half
  of the world.
- **"Follow the seasons" is on from the start** for new people. Whoever updates keeps their look, and
  Glorp asks once ("can i dress up for the seasons?").
- Picking a theme by hand turns following off, so he never overrules anyone.
- **It gets dark when it's dark outside**, early in winter and late in summer (Aaron's wish). Worked out
  from the sun's real position; the place comes from the PC's time zone, so no internet or location
  permission. Three looks: day, sunset/sunrise, night.
- A new season arrives in front of you: he starts in the old look and a gust brings the new one.
- Special days sit on top of any theme, have their own switch, and can be tried on early in his tab.
- What each season does to him: in **winter** snow piles up on him, in **spring** a sprout on his head
  grows with clicks and rain until an "achoo!" blows the petals off, in **summer** he melts into a
  puddle, in **autumn** leaves bury him.
- **Only a click gets it off him** (or a squeeze, or starting to click), with a burst. Hovering wakes him
  but must never make it vanish (Aaron noticed, 22.12.2026); woken while buried, he asks to be freed.
- Each season has something to discover in the scene: snowman, garden, beach ball, rustling leaf heap.
- **Nothing just vanishes** (Aaron, 22.12.2026: "looks kinda buggy almost"). Whatever appears also leaves
  in its own way: the snow-glorp swells, bursts and hits Glorp with a snowball, the hedgehog peeks once
  more, the spoon flies back to Glorp, rain fades, found eggs fly to the basket. New things need an
  exit too, not just an entrance.
- **His face stays his** (went through all parts with Aaron, 22.12.2026). The basic face is the best one
  because of the big, dark, shiny eyes and the little cat mouth, so every other face keeps them: stars and
  spirals sit inside his eyes, and mouths have the cat shape. The kiss stays a "3" (his choice).
  Mouths follow the feeling: `scream` is a huge happy mouth, only for joy; `yell` (corners down) is for
  scared, angry, crying and sneezing; `yawn` is for yawning. Check both with the winter scarf on.
- Falling things are a few big sheets, not single flakes: every moving part costs CPU.

| Special day | When | He wears | To discover |
|---|---|---|---|
| Christmas | Dec 18-26 | Santa hat | a present for every day |
| New Year | Dec 31, Jan 1 | party hat | fireworks, countdown |
| Valentine's Day | Feb 14 | bow, heart antenna | a letter |
| St. Patrick's Day | Mar 17 | green hat | pot of chocolate gold |
| Easter | Good Friday to Easter Monday | bunny ears | five hidden eggs |
| April Fools' | Apr 1 (Easter wins if both) | nose and moustache | "do not press" |
| World UFO Day | Jul 2 | glass helmet | cousin Blorp beams him up |
| Glorp's birthday | Oct 3 (0.1.0 came out) | crown | cake, a candle per year |
| Halloween | Oct 25-31 | witch hat | a ghost in the pumpkin |

- **Presents really have something in them** (Aaron missed that in the first version). Seven things,
  each stays until December 26: in the scene, or worn (red nose, cardboard box). Days he wasn't opened
  aren't lost: their presents wait. Once he has it all, they're full of hugs. Trying Christmas on
  early gives pretend presents that aren't saved.
- The moon wears a little hat on special days (Aaron's idea).

Where: `src/lib/seasons` (dates, sun, lines), `src/lib/scenes` (backgrounds, decorations),
`src/lib/themes/glorp/Wardrobe.svelte` (clothes, snow on him), colors in `src/lib/themes/index.ts`.
`npm test` checks dates and sunsets. In the browser preview, `?now=2026-12-24T22:00` travels in time,
`&zone=Australia/Sydney` in space, `&old` is someone updating, `&seen=2026-autumn` shows the arrival.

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
