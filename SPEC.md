# Glorp Clicker

A cute auto clicker for Windows, starring Glorp, a green slime alien cat.
How it's built and how to run it: see [README.md](README.md).

## Status

**0.2.1** (22.12.2026, released): Glorp costs practically nothing while he's in the tray or minimized.

**0.3.0** (22.12.2026, released): the seasons. All four seasons, nine special days, and redrawn faces.
Aaron "really really" likes them.

**0.3.1** (26.12.2026, released): as light as possible while open, too. Aaron saw 6.5% CPU
and 170 MB with the winter look, all presents open and the mouse moving, and wanted it "as low as we can".

**0.3.2** (26.12.2026, released): completely smooth. 0.3.1 moved him in 20-30 steps a second
and Aaron saw it right away: being completely smooth is "something I really need", more important than savings.

**0.4.0** (27.12.2026, only ever on Aaron's PC): Glorp's own tray menu instead of the plain Windows one.

**1.0.0** (27.12.2026, released): the first "real" version. Aaron found it perfect as it was; what was left were four
weak spots (below) and the auto-updater, which he wanted in it: "important enough for the first real version".

Ideas for after 1.0: hold-down mode, click sequences over several saved spots, more themes and mascots.

## What matters

- Glorp is the heart of it: cute, playful, alive. Savings must never take that away while someone's with him.
- Closing the window tucks him into the tray; he keeps working from there.
- Clicks are exactly on time, whether the window is open or not.
- **Completely smooth comes before savings** (Aaron): whatever can be seen moves at the monitor's full rate,
  always. Save where nobody can see it.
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

### Updates (1.0.0, Aaron, 27.12.2026)

- He looks by himself (25 s after starting, then every 12 hours), **but always asks before changing**, and
  never while he's clicking. "Not now" is good for a day; the update waits in his tab. There's a switch.
- In his own way: cousin Blorp's ufo beams him up while it loads, and the new Glorp comes down ("tadaa!").
  If it goes wrong, the ufo sets the old one back down.
- A new version shows its window once, even when he's set to start hidden.
- **Every update is signed.** The key is in `C:\Users\raild\.glorp-signing` on Aaron's PC, not in the project and
  not on GitHub. **If it's lost, nobody can be updated anymore** and everyone has to install by hand once.
  `requireSignedVersion` also refuses an older version posing as a newer one.
- He asks GitHub for `latest.json` of the newest release, so **every release needs that file**, or updates
  stop. `npm run release` makes it along with the installer. Nothing about the person is sent.
  For some minutes after a release GitHub can still name the one before; that sorts itself out.

Where: `src-tauri/src/update.rs`, `src/lib/scenes/Upgrade.svelte`, `scripts/release.mjs`. In the browser preview:
`?update=1.1.0` (add `&fail` or `&offline`), `?brandnew`.

### Weak spots fixed for 1.0

- **Stats and settings can't get lost** by a crash while saving: `store.rs` writes a new file first and keeps the
  previous one as `.backup.json`. One that can't be read is put aside as `.broken.json`, never written over.
- **He fits on small screens**: the window gets lower (760 down to 460) where there's no room for it. If it fits,
  it's never moved.
- **If another app has his shortcut, he says so** and F6 stands in; he takes the right one back once it's free.
  Everything that shows the shortcut shows the one that works. (`?taken=F6`, `?taken=`)
- **Apps that run as administrator** don't get his clicks: Windows drops them silently. He notices, says so, and
  doesn't count them. (`?barred`; `cargo test --lib admin_windows -- --ignored --nocapture` lists such windows)
- Quitting in the middle of clicking waits until that run is in the stats.

### The tray menu (0.4.0, Aaron, 27.12.2026)

He saw other apps with their own right-click menus and wanted ours "way cooler and fitting".

- **The menu is Glorp popping out of the tray**: a slime panel stretches up out of his icon, he hangs over
  its top edge with both paws (peeking, not big: Aaron's choice) and reacts to what you point at. Start:
  star eyes, one paw up. Open: waves. Quit: slowly sinks behind the edge, crying; if you stay he's relieved,
  if you don't, one paw waves goodbye. He's asleep after five quiet minutes, and wakes when you look.
- Always dark, like the taskbar: it wears the night colors of his look. The edge is the season (snow, sand,
  leaves, grass, otherwise dripping slime), at night there are stars, and he wears what he wears.
- Aaron picked: what he's up to, the four speeds, and poking him. Not picked: speed with - and +. A speed
  that's none of the four gets a fifth button, "Yours", so there's a way back.
- **Quit reacts only after 0.17 s**: the mouse passes it on every way up from the tray.
- **He doesn't click while the menu is open or the mouse is on his icon**: he'd hit his own menu, or drag
  the mouse away from it, and "Stop" couldn't be reached. Those skipped clicks don't count towards
  "stop after 100 clicks" (Aaron's own setting, with a fixed spot).
- **Start counts down 3-2-1** when he clicks at the mouse, like the big button: the mouse is still at the
  menu then. The old menu started at once, on whatever was behind it.
- A new speed counts at once, also in the middle of a run, from the menu and from his window. Such a run has
  no accuracy in the stats: there's no single speed to compare with.
- It's a window of its own that only exists when needed, so the tray still costs 0%. First opening about
  0.6 s (Aaron: fine), less if the mouse rests on the icon first (he starts getting ready then), instant
  within a minute. Open: 144 frames a second, no gap over 13 ms.
- Windows doesn't reliably tell when the mouse leaves an icon: `look_at_icon` looks for itself.
- **The hidden icons stay open next to the menu**, like with other apps (Aaron's wish). That little window closes
  as soon as another one takes the keyboard, so there the menu never does: Esc and clicks elsewhere are looked
  after in `watch`, and only an arrow key brings the keyboard over. Esc closes the hidden icons along with it.
- While he hangs there his body simply goes on below the edge (`hanging` in `Glorp.svelte`), and so does his arm:
  otherwise hopping showed his feet, and bouncing the end of his arm. No somersaults there either.

Where: `src-tauri/src/menu.rs`, `src/routes/menu`, `src/lib/menu`. In the browser preview: `/menu`, with `?run`
(clicking), `?quiet=900` (asleep), `?ms=27` (own speed), `?theme=bubblegum`, `?below`, and `?now=` as usual.
Testing it with a real mouse: only let him click while your own test window is really under the mouse.

### When Glorp moves (0.3.2)

**Every movement gets every frame the monitor shows** (143 a second here), also while another app is active,
while clicking and while he's asleep. 0.3.1 had a "conductor" that moved everything in 12-30 steps a second
to save CPU. It looked choppy, so it's gone; don't bring back anything like it.

What makes it affordable is how a frame gets made, not how many there are:

- **The browser moves things by itself.** Animate `transform` and `opacity` only, in CSS: then this page does
  nothing at all per frame. Anything run by a timer or `requestAnimationFrame` costs 2-3 times as much.
- **His gaze** (`src/lib/gaze.ts`) follows the mouse the same way: each time the mouse moves he gets a finished
  curve from where he is to where he should look, a soft spring that flows into the next one.
- **Drawn by the processor, in the browser's own graphics process** (`--disable-gpu`, but never together with
  `--in-process-gpu`: that puts each frame on screen in an expensive way, 51% instead of 30%). The graphics
  card would be a little cheaper (20-22%), but stutters 30-200 ms whenever something new appears.
- **Big see-through layers are the expensive part.** Seven stars on three sky-sized layers cost as much as
  all of the snow; now each twinkles on its own tiny layer.
- **When another window hides him completely** (`src-tauri/src/covered.rs`), everything holds still, and
  carries on within 0.15 s of being visible again. When in doubt he counts as visible.

Winter with presents, share of one core (Task Manager shows this divided by 24 here):

| Glorp is… | 0.3.0 | 0.3.1 (choppy) | 0.3.2 |
|---|---|---|---|
| in use, day / night | 29% | 8% | 30% / 33% |
| fast gaming mouse moving over him | 108% | 15% | 47% |
| open, another app active | 15% | 5% | same as in use |
| clicking | 56% | 18% | 58% |
| hidden by another window | not measured | not measured | 2% |
| in the tray or minimized | 0-1% | 0% | 0% |

Checked with recordings of what reaches the screen: 144 frames a second in every season and on every special
day, asleep, and through a tour of tabs, presents, pokes and starting; no gap longer than 14 ms.

Memory: open 125-214 MB in 0.3.0, about 55-105 MB now. In the tray 5 MB (2 MB if started there).

- **The mouse.** A 1000 Hz mouse made the browser spend a quarter of a core just on receiving messages.
  `src-tauri/vendor/wry` is wry 0.57.0 plus `src/webview2/visual.rs`: the browser only draws, our window
  gets the mouse, and pauses 16 ms after each movement (8 ms while dragging) so Windows merges the rest.
  Clicks and keys aren't held up noticeably. When updating Tauri, carry this over: copy the new wry,
  add `visual.rs` and its call in `webview2/mod.rs`. If the visual way fails, wry's normal one is used.
- **No browser in the tray.** 60 s after closing, the webview is let go; a start into the tray doesn't
  even create one. Opening then takes about 0.6 s instead of 0.1. What should survive that (tab,
  snow-glorp, flowers, eggs…) goes through `src/lib/keep.ts`; quitting starts afresh, as before.
  Every way of showing or hiding the window has to go through `show_main` / `hide_main`.
- **Tidying up** (`tidy_up`): starting leaves about 30 MB of leftovers, so the webview is told to clean
  up 2 s after the start and every 30 s. No stutter or flicker, checked by filming the window.
- **Browser flags** (`additionalBrowserArgs`): drawing without the graphics card (see above); the network runs
  inside the browser process. Setting this replaces wry's own flags, so those are repeated at the front.
- **The click engine** stays awake before a click only as long as this PC tends to oversleep, learned as
  it runs. Precision is unchanged.
- Tried without gain: V8's lite and small-heap modes, square corners, no snow.
- The Glorps in the theme picker only move while hovered.
- What he'd have said to an empty room waits: the hello on first open, milestone parties, and how
  many clicks he did while hidden.

### Measuring CPU use

Don't trust Windows' normal CPU time (Task Manager, `TotalProcessorTime`) for this: it's sampled at
fixed ticks, and work in step with the monitor showed anything from 1% to 57% for the same thing.
Use `QueryProcessCycleTime`, over all of Glorp's processes including `msedgewebview2.exe`.
For tests, build with another `identifier`, so real settings and stats stay untouched. Move the mouse for
real (`SendInput`, 1000 times a second): moves sent through the debugger skip the most expensive part.
For smoothness, record a trace and look at the gaps between `Display::DrawAndSwap`; the average hides stutters.
