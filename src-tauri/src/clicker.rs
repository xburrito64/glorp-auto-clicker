//! The click engine: one background thread per run, with drift-free timing.
//!
//! Timing works like a train timetable: click #n is due at exactly `start + n × interval`.
//! Each wait is measured against that timetable, never against the previous click, so if
//! Windows makes one click a little late, the next gap is automatically a little shorter
//! (and vice versa). Errors can't stack up, however long Glorp runs.

use serde::Serialize;
use std::{
    sync::{
        atomic::{AtomicBool, AtomicIsize, AtomicU64, AtomicUsize, Ordering},
        Arc, Mutex,
    },
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager};

use crate::{
    input,
    menu::TrayMenu,
    settings::{ClickKind, PositionMode, RepeatMode, Settings},
    stats::Session,
};

/// How often live stats are pushed to the UI.
const STATS_EVERY: Duration = Duration::from_millis(150);
/// How often to check whether Windows lets him click where the mouse is.
const BOUNCER_EVERY: Duration = Duration::from_millis(100);
/// For accuracy, the last bit of every wait is spent wide awake instead of sleeping. Being awake
/// costs CPU, so it's only as long as this PC tends to oversleep, within these limits.
const SPIN_LONGEST: Duration = Duration::from_micros(700);
const SPIN_SHORTEST: Duration = Duration::from_micros(80);
/// Longest single nap, so a stop request is noticed within a few milliseconds.
const MAX_NAP: Duration = Duration::from_millis(8);
/// While catching up after a late click, gaps may shrink to this fraction of normal, no further.
/// That keeps the correction smooth instead of firing a burst of back-to-back clicks.
const MIN_GAP_FRACTION: f64 = 0.5;

#[derive(Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LiveStats {
    pub clicks: u64,
    /// Clicks/sec over the last moment (lively, for animations).
    pub cps: f64,
    /// Average clicks/sec since the run started (steady, shows the real accuracy).
    pub avg_cps: f64,
    pub elapsed_secs: f64,
}

// ---------------------------------------------------------------- pacing

/// Seconds between clicks, changeable while a run is going on.
#[derive(Default)]
pub struct Speed(AtomicU64);

impl Speed {
    pub fn new(secs: f64) -> Self {
        Self(AtomicU64::new(secs.to_bits()))
    }
    pub fn set(&self, secs: f64) {
        self.0.store(secs.to_bits(), Ordering::Relaxed);
    }
    pub fn get(&self) -> f64 {
        f64::from_bits(self.0.load(Ordering::Relaxed))
    }
}

pub struct PaceConfig {
    pub speed: Arc<Speed>,
    /// Random variation of each gap, as a fraction (0.1 = ±10%).
    pub jitter: f64,
    pub max_clicks: Option<u64>,
    pub max_secs: Option<f64>,
}

pub struct PaceReport {
    pub ticks: u64,
    /// From start until the run ended.
    pub elapsed: Duration,
    /// From the first tick to the last tick.
    pub span: Duration,
    /// True if the run reached its click/time goal (false if it was stopped).
    pub completed: bool,
    /// The speed stayed the same all the way.
    pub steady: bool,
    /// Diagnostics: time spent inside `tick`, and how the sleeps behaved.
    pub tick_time_total: Duration,
    pub tick_time_max: Duration,
    pub naps: u64,
    pub oversleep_total: Duration,
    pub oversleep_max: Duration,
    pub high_res_timer: bool,
}

/// Calls `tick` on a drift-free schedule until stopped or a goal is reached. `tick` says whether it
/// really clicked: only those count towards `max_clicks`.
pub fn pace(cfg: &PaceConfig, active: &AtomicBool, mut tick: impl FnMut(u64) -> bool) -> PaceReport {
    let start = Instant::now();
    let end = cfg.max_secs.map(|s| start + Duration::from_secs_f64(s));
    let max_clicks = cfg.max_clicks.unwrap_or(u64::MAX);
    let mut clicked = 0u64;
    // If we ever fall further behind than this (e.g. the PC froze for a moment), the missed
    // time is forgiven rather than "made up" with a flood of clicks.
    let catch_up_limit = |interval: f64| (interval * 4.0).clamp(0.03, 0.5);
    let mut interval = cfg.speed.get();
    let mut steady = true;

    // Seconds after `start` at which the next click is due. Kept as one running total
    // (not a chain of rounded waits) so no rounding error can accumulate.
    let mut due_at = 0.0f64;
    let mut ticks = 0u64;
    let mut first_tick: Option<Instant> = None;
    let mut last_tick = start;
    let sleeper = input::PreciseSleeper::new();
    let mut tick_time_total = Duration::ZERO;
    let mut tick_time_max = Duration::ZERO;

    let completed = loop {
        if !active.load(Ordering::Relaxed) {
            break false;
        }
        if end.is_some_and(|e| Instant::now() >= e) {
            break true;
        }

        // A click "happens" when it starts. Gaps are measured start-to-start, so a click that
        // takes Windows a few ms to deliver doesn't push all later clicks back.
        last_tick = Instant::now();
        clicked += tick(ticks) as u64;
        ticks += 1;
        let took = last_tick.elapsed();
        tick_time_total += took;
        tick_time_max = tick_time_max.max(took);
        first_tick.get_or_insert(last_tick);
        if clicked >= max_clicks {
            break true;
        }

        // A new speed counts right away, also in the middle of a long wait: then a new timetable
        // starts from the last click.
        let ended = loop {
            let wanted = cfg.speed.get();
            if wanted != interval {
                interval = wanted;
                steady = false;
                due_at = (last_tick - start).as_secs_f64();
            }
            let before = due_at;
            let gap = if cfg.jitter > 0.0 {
                interval * (1.0 + cfg.jitter * (fastrand::f64() * 2.0 - 1.0))
            } else {
                interval
            };
            due_at += gap;

            let now_secs = start.elapsed().as_secs_f64();
            if now_secs - due_at > catch_up_limit(interval) {
                due_at = now_secs;
            }

            // Course correction: aim for the timetable, but never closer to the last click
            // than half a normal gap.
            let on_schedule = start + Duration::from_secs_f64(due_at);
            let earliest = last_tick + Duration::from_secs_f64(gap * MIN_GAP_FRACTION);
            let deadline = on_schedule.max(earliest);

            let last_wait = end.is_some_and(|e| deadline >= e);
            let until = if last_wait { end.unwrap() } else { deadline };
            if wait_until(until, active, &sleeper, || cfg.speed.get() != interval) {
                break last_wait;
            }
            due_at = before;
        };
        if ended {
            break active.load(Ordering::Relaxed);
        }
    };

    PaceReport {
        ticks,
        elapsed: start.elapsed(),
        span: first_tick.map(|f| last_tick - f).unwrap_or_default(),
        completed,
        steady,
        tick_time_total,
        tick_time_max,
        naps: sleeper.naps.get(),
        oversleep_total: sleeper.oversleep_total.get(),
        oversleep_max: sleeper.oversleep_max.get(),
        high_res_timer: sleeper.is_high_res(),
    }
}

fn spin_window(sleeper: &input::PreciseSleeper) -> Duration {
    sleeper.usual_oversleep().clamp(SPIN_SHORTEST, SPIN_LONGEST)
}

/// Returns false if `changed` ended the wait early.
fn wait_until(deadline: Instant, active: &AtomicBool, sleeper: &input::PreciseSleeper, changed: impl Fn() -> bool) -> bool {
    loop {
        if !active.load(Ordering::Relaxed) {
            return true;
        }
        let now = Instant::now();
        if now >= deadline {
            return true;
        }
        if changed() {
            return false;
        }
        let left = deadline - now;
        let spin = spin_window(sleeper);
        if left > spin {
            sleeper.sleep((left - spin).min(MAX_NAP));
        } else {
            std::hint::spin_loop();
            thread::yield_now();
        }
    }
}

// ---------------------------------------------------------------- runs

struct Run {
    active: Arc<AtomicBool>,
    speed: Arc<Speed>,
    clicks: Arc<AtomicU64>,
}

#[derive(Default)]
pub struct Clicker {
    current: Arc<Mutex<Option<Run>>>,
    /// Runs that aren't in the stats yet, also those already told to stop.
    unfinished: Arc<AtomicUsize>,
    /// The program under the mouse runs as administrator, so Windows would drop his clicks.
    barred: Arc<AtomicBool>,
    /// That happened at some point in this run.
    was_barred: Arc<AtomicBool>,
}

impl Clicker {
    pub fn was_barred(&self) -> bool {
        self.was_barred.load(Ordering::Relaxed)
    }

    pub fn is_barred(&self) -> bool {
        self.barred.load(Ordering::Relaxed)
    }

    /// Waits until every run is in the stats.
    pub fn settle(&self, patience: Duration) {
        let since = Instant::now();
        while self.unfinished.load(Ordering::Acquire) > 0 && since.elapsed() < patience {
            thread::sleep(Duration::from_millis(5));
        }
    }

    pub fn is_running(&self) -> bool {
        self.current.lock().unwrap().is_some()
    }

    /// Clicks made in the run that's going on.
    pub fn clicks(&self) -> Option<u64> {
        self.current.lock().unwrap().as_ref().map(|r| r.clicks.load(Ordering::Relaxed))
    }

    /// Changes the speed of the run that's going on, if there is one.
    pub fn set_interval(&self, ms: f64) {
        if let Some(run) = self.current.lock().unwrap().as_ref() {
            run.speed.set(ms / 1000.0);
        }
    }

    /// Starts a run with a snapshot of `settings`. Returns false if already running.
    /// `own_window` is our main window handle (0 while there's no window); clicks that would land
    /// on it are skipped.
    pub fn start(&self, app: AppHandle, settings: Settings, own_window: Arc<AtomicIsize>) -> bool {
        let mut current = self.current.lock().unwrap();
        if current.is_some() {
            return false;
        }
        let active = Arc::new(AtomicBool::new(true));
        let slot = Arc::clone(&self.current);
        let run_active = Arc::clone(&active);
        let speed = Arc::new(Speed::new(settings.interval_ms / 1000.0));
        let clicks = Arc::new(AtomicU64::new(0));
        let (run_speed, run_clicks) = (Arc::clone(&speed), Arc::clone(&clicks));
        let (unfinished, barred, was_barred) = (Arc::clone(&self.unfinished), Arc::clone(&self.barred), Arc::clone(&self.was_barred));
        unfinished.fetch_add(1, Ordering::Relaxed);
        thread::Builder::new()
            .name("glorp-clicker".into())
            .spawn(move || {
                let over = Arc::new(AtomicBool::new(false));
                watch_bouncer(&app, &over, &barred, &was_barred);
                let completed = run(&app, &settings, &own_window, &run_active, run_speed, &run_clicks, &barred);
                over.store(true, Ordering::Relaxed);
                unfinished.fetch_sub(1, Ordering::Release);
                // Only report "done" if nobody stopped us in the meantime.
                if completed {
                    let mut current = slot.lock().unwrap();
                    let still_ours = current
                        .as_ref()
                        .is_some_and(|r| Arc::ptr_eq(&r.active, &run_active));
                    if still_ours {
                        *current = None;
                        drop(current);
                        crate::notify_state(&app, false, "done");
                    }
                }
            })
            .expect("failed to spawn clicker thread");
        *current = Some(Run { active, speed, clicks });
        true
    }

    /// Stops the current run. Returns false if nothing was running.
    pub fn stop(&self) -> bool {
        match self.current.lock().unwrap().take() {
            Some(run) => {
                run.active.store(false, Ordering::Relaxed);
                true
            }
            None => false,
        }
    }
}

/// Keeps `barred` right until the run is `over`. A thread of its own, as looking can take a while.
fn watch_bouncer(app: &AppHandle, over: &Arc<AtomicBool>, barred: &Arc<AtomicBool>, was_barred: &Arc<AtomicBool>) {
    let (app, over, barred, was_barred) = (app.clone(), Arc::clone(over), Arc::clone(barred), Arc::clone(was_barred));
    was_barred.store(false, Ordering::Relaxed);
    let mut bouncer = input::Bouncer::default();
    let tell = move |now: bool| {
        if barred.swap(now, Ordering::Relaxed) != now {
            was_barred.fetch_or(now, Ordering::Relaxed);
            let _ = app.emit("barred", now);
        }
    };
    tell(bouncer.bars_cursor());
    thread::spawn(move || {
        while !over.load(Ordering::Relaxed) {
            thread::sleep(BOUNCER_EVERY);
            tell(bouncer.bars_cursor());
        }
        tell(false);
    });
}

/// Runs one clicking session. Returns true if it ended by itself (goal reached).
fn run(
    app: &AppHandle,
    s: &Settings,
    own_window: &AtomicIsize,
    active: &AtomicBool,
    speed: Arc<Speed>,
    count: &AtomicU64,
    barred: &AtomicBool,
) -> bool {
    let timer = input::HighResTimer::new();
    input::boost_current_thread();
    let cpu_before = input::process_cpu_time();
    let started = Instant::now();

    let cfg = PaceConfig {
        speed,
        jitter: s.jitter_pct as f64 / 100.0,
        max_clicks: (s.repeat_mode == RepeatMode::Count).then_some(s.repeat_count),
        max_secs: (s.repeat_mode == RepeatMode::Time).then_some(s.duration_secs),
    };

    let mut clicks: u64 = 0;
    let mut last_emit = Instant::now();
    let mut clicks_at_emit: u64 = 0;
    let emit = |clicks: u64, cps: f64, ticks: u64| {
        let elapsed = started.elapsed().as_secs_f64();
        let avg_cps = if ticks > 1 && elapsed > 0.0 {
            (ticks - 1) as f64 / elapsed
        } else {
            0.0
        };
        let live = LiveStats {
            clicks,
            cps,
            avg_cps,
            elapsed_secs: elapsed,
        };
        crate::remember_run(app, &live);
        let _ = app.emit("clicker-stats", live);
    };

    // Diagnostics: time spent in each step of a tick (move, check, click, ui update).
    let mut steps = [StepTime::default(); 4];
    let menu = app.state::<TrayMenu>();
    let report = pace(&cfg, active, |tick| {
        let t0 = Instant::now();
        // Someone's at his tray menu: he keeps his paws (and the mouse) still, or it couldn't be used.
        let hold = menu.holds_clicks(s.position_mode == PositionMode::Cursor);
        if s.position_mode == PositionMode::Fixed && !hold {
            input::set_cursor_pos(s.fixed_x, s.fixed_y);
        }
        let t1 = Instant::now();
        // Safety: never click on Glorp's own window (e.g. the Start/Stop button).
        // And no counting clicks that Windows won't let through.
        let blocked = hold || barred.load(Ordering::Relaxed) || input::cursor_over_own_window(own_window.load(Ordering::Relaxed));
        let t2 = Instant::now();
        if !blocked {
            input::click(s.button, s.click_kind);
            clicks += 1;
            count.store(clicks, Ordering::Relaxed);
        }
        let t3 = Instant::now();
        let since = last_emit.elapsed();
        if since >= STATS_EVERY && crate::is_ui_awake(app) {
            emit(clicks, (clicks - clicks_at_emit) as f64 / since.as_secs_f64(), tick + 1);
            last_emit = Instant::now();
            clicks_at_emit = clicks;
        }
        let t4 = Instant::now();
        for (step, d) in steps.iter_mut().zip([t1 - t0, t2 - t1, t3 - t2, t4 - t3]) {
            step.add(d);
        }
        !blocked
    });
    emit(clicks, 0.0, report.ticks);
    write_timing_log(app, &cfg, &report, timer.unthrottled, &steps);

    crate::record_session(
        app,
        Session {
            clicks,
            ticks: report.ticks,
            secs: report.elapsed.as_secs_f64(),
            span_secs: report.span.as_secs_f64(),
            target_cps: 1.0 / cfg.speed.get(),
            steady: report.steady,
            button: s.button,
            double: s.click_kind == ClickKind::Double,
            cpu_secs: (input::process_cpu_time() - cpu_before).as_secs_f64(),
        },
    );
    report.completed
}

#[derive(Default, Clone, Copy)]
struct StepTime {
    n: u32,
    total: Duration,
    max: Duration,
}

impl StepTime {
    fn add(&mut self, d: Duration) {
        self.n += 1;
        self.total += d;
        self.max = self.max.max(d);
    }
}

impl std::fmt::Display for StepTime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let avg = if self.n == 0 { Duration::ZERO } else { self.total / self.n };
        write!(f, "avg {avg:?}, max {:?}", self.max)
    }
}

/// Writes timing diagnostics to `timing-log.txt` in the config folder, but only when the
/// `GLORP_TIMING_LOG` environment variable is set. Used to investigate accuracy problems.
fn write_timing_log(
    app: &AppHandle,
    cfg: &PaceConfig,
    r: &PaceReport,
    unthrottled: bool,
    steps: &[StepTime; 4],
) {
    if std::env::var_os("GLORP_TIMING_LOG").is_none() {
        return;
    }
    let Ok(dir) = app.path().app_config_dir() else { return };
    let per = |total: Duration, n: u64| if n == 0 { Duration::ZERO } else { total / n as u32 };
    let actual = if r.span.as_secs_f64() > 0.0 { (r.ticks.saturating_sub(1)) as f64 / r.span.as_secs_f64() } else { 0.0 };
    let text = format!(
        "target {:.2} cps, actual {:.2} cps, ticks {}\n\
         power throttling opt-out ok: {unthrottled}, high-res timer: {}\n\
         tick time avg {:?}, max {:?}\n\
         naps {}, oversleep avg {:?}, max {:?}\n\
         move {}\ncheck {}\nclick {}\nui {}\n",
        1.0 / cfg.speed.get(),
        actual,
        r.ticks,
        r.high_res_timer,
        per(r.tick_time_total, r.ticks),
        r.tick_time_max,
        r.naps,
        per(r.oversleep_total, r.naps),
        r.oversleep_max,
        steps[0],
        steps[1],
        steps[2],
        steps[3],
    );
    let _ = std::fs::write(dir.join("timing-log.txt"), text);
}
// ---------------------------------------------------------------- tests

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg(interval: f64) -> PaceConfig {
        PaceConfig {
            speed: Arc::new(Speed::new(interval)),
            jitter: 0.0,
            max_clicks: None,
            max_secs: None,
        }
    }

    /// The headline test: 100 clicks/sec for 3 seconds while the "click" itself randomly
    /// takes up to 4 ms (simulated system lag). A naive clicker drifts badly here;
    /// course correction must land on 300 ticks.
    #[test]
    fn stays_on_target_despite_lag() {
        let _t = input::HighResTimer::new();
        let active = AtomicBool::new(true);
        let mut c = cfg(0.010);
        c.max_secs = Some(3.0);
        let report = pace(&c, &active, |_| {
            thread::sleep(Duration::from_micros(fastrand::u64(0..4000)));
            true
        });
        println!("lagged 100 cps for 3s -> {} ticks", report.ticks);
        assert!(report.completed);
        assert!((299..=301).contains(&report.ticks), "got {} ticks", report.ticks);
    }

    /// Some PCs take several ms to deliver each click (other programs watching the mouse).
    /// As long as a click takes less than one gap, the speed must not suffer.
    #[test]
    fn slow_clicks_dont_slow_the_schedule() {
        let _t = input::HighResTimer::new();
        let active = AtomicBool::new(true);
        let mut c = cfg(0.010);
        c.max_secs = Some(2.0);
        let report = pace(&c, &active, |_| {
            thread::sleep(Duration::from_millis(7));
            true
        });
        println!("100 cps with 7ms clicks for 2s -> {} ticks", report.ticks);
        assert!((199..=201).contains(&report.ticks), "got {} ticks", report.ticks);
    }

    /// Big occasional hiccups (longer than one interval) are caught up smoothly.
    #[test]
    fn catches_up_after_hiccups() {
        let _t = input::HighResTimer::new();
        let active = AtomicBool::new(true);
        let mut c = cfg(0.005);
        c.max_secs = Some(2.0);
        let report = pace(&c, &active, |i| {
            if i % 50 == 25 {
                thread::sleep(Duration::from_millis(15));
            }
            true
        });
        println!("200 cps for 2s with 15ms hiccups -> {} ticks", report.ticks);
        assert!((398..=401).contains(&report.ticks), "got {} ticks", report.ticks);
    }

    /// Jitter varies each gap but the average speed still matches the target.
    #[test]
    fn jitter_keeps_average_speed() {
        let _t = input::HighResTimer::new();
        let active = AtomicBool::new(true);
        let mut c = cfg(0.010);
        c.jitter = 0.3;
        c.max_secs = Some(3.0);
        let report = pace(&c, &active, |_| true);
        println!("100 cps ±30% for 3s -> {} ticks", report.ticks);
        assert!((290..=310).contains(&report.ticks), "got {} ticks", report.ticks);
    }

    /// Clicks come when they should, although the wait before them is mostly spent asleep.
    #[test]
    fn clicks_come_on_time() {
        let _t = input::HighResTimer::new();
        input::boost_current_thread();
        let active = AtomicBool::new(true);
        let mut c = cfg(0.010);
        c.max_secs = Some(3.0);
        let start = Instant::now();
        let mut late = Vec::new();
        pace(&c, &active, |i| {
            late.push(start.elapsed().as_secs_f64() * 1e3 - i as f64 * 10.0);
            true
        });
        let first = late[0];
        let mut late: Vec<f64> = late.iter().map(|l| (l - first).abs()).collect();
        late.sort_by(f64::total_cmp);
        let at = |p: f64| late[((late.len() - 1) as f64 * p) as usize];
        println!("late by: usually {:.3} ms, 95% under {:.3}, 99% under {:.3}, worst {:.3}", at(0.5), at(0.95), at(0.99), at(1.0));
        assert!(at(0.5) < 0.5, "clicks are usually {} ms off", at(0.5));
    }

    /// Picking another speed in the middle of a run takes over right away, even out of a long wait.
    #[test]
    fn new_speed_takes_over_at_once() {
        let _t = input::HighResTimer::new();
        let active = AtomicBool::new(true);
        let mut c = cfg(60.0);
        c.max_secs = Some(1.5);
        let speed = Arc::clone(&c.speed);
        let changer = thread::spawn(move || {
            thread::sleep(Duration::from_millis(500));
            speed.set(0.010);
        });
        let report = pace(&c, &active, |_| true);
        changer.join().unwrap();
        println!("60 s gaps, then 100 cps for the last second -> {} ticks", report.ticks);
        assert!(report.completed && !report.steady);
        assert!((99..=103).contains(&report.ticks), "got {} ticks", report.ticks);
    }

    #[test]
    fn stops_after_click_goal() {
        let active = AtomicBool::new(true);
        let mut c = cfg(0.001);
        c.max_clicks = Some(25);
        let report = pace(&c, &active, |_| true);
        assert!(report.completed);
        assert_eq!(report.ticks, 25);
    }

    /// "100 clicks" means 100 real ones, also if he had to hold still in between (at his tray menu).
    #[test]
    fn held_clicks_dont_count_towards_the_goal() {
        let active = AtomicBool::new(true);
        let mut c = cfg(0.001);
        c.max_clicks = Some(100);
        let mut clicks = 0;
        let report = pace(&c, &active, |i| {
            let held = i < 30;
            clicks += !held as u32;
            !held
        });
        assert!(report.completed);
        assert_eq!((clicks, report.ticks), (100, 130));
    }

    #[test]
    fn time_goal_ends_on_time() {
        let active = AtomicBool::new(true);
        let mut c = cfg(0.3);
        c.max_secs = Some(1.0);
        let report = pace(&c, &active, |_| true);
        assert!(report.completed);
        assert_eq!(report.ticks, 4); // at 0.0, 0.3, 0.6 and 0.9 s
        let secs = report.elapsed.as_secs_f64();
        assert!((0.99..1.05).contains(&secs), "ran for {secs}s");
    }

    /// For comparison only (`cargo test naive -- --ignored --nocapture`): the classic
    /// "click, then sleep(interval)" loop under the same lag as the headline test.
    #[test]
    #[ignore]
    fn naive_clicker_drifts() {
        let start = Instant::now();
        let mut ticks = 0;
        while start.elapsed() < Duration::from_secs(3) {
            thread::sleep(Duration::from_micros(fastrand::u64(0..4000)));
            ticks += 1;
            thread::sleep(Duration::from_millis(10));
        }
        println!("naive 100 cps for 3s -> {ticks} ticks (target 300)");
    }
}
