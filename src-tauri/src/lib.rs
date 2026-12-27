mod clicker;
mod covered;
mod fit;
mod input;
mod menu;
mod settings;
mod stats;
mod store;
mod update;

use serde::Serialize;
use std::{
    sync::{
        atomic::{AtomicBool, AtomicIsize, AtomicU64, Ordering},
        Arc, Mutex,
    },
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use tauri::{
    image::Image,
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, RunEvent, WebviewWindow, WebviewWindowBuilder, WindowEvent,
};
use tauri_plugin_autostart::ManagerExt as _;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use clicker::{Clicker, LiveStats};
use fit::Area;
use menu::TrayMenu;
use settings::Settings;
use stats::{LifetimeStats, Session};
use update::Updates;

const TRAY_ID: &str = "glorp-tray";
const AUTOSTART_FLAG: &str = "--minimized";
/// How long the window stays ready for a quick return after it's closed to the tray. After that
/// the whole webview goes, and only the clicker itself (a few MB) stays.
const NAP_BEFORE_LEAVING: Duration = Duration::from_secs(60);
/// How often the open window clears out what it no longer needs.
const TIDY_EVERY: Duration = Duration::from_secs(30);
/// How often to check whether another window hides him; also how soon he moves again once it's gone.
const PEEK_EVERY: Duration = Duration::from_millis(100);
/// The shortcut everyone starts with, and the stand-in while another app has the chosen one.
const SPARE_HOTKEY: &str = "F6";
/// How often to check whether that other app is done with it.
const HOTKEY_AGAIN: Duration = Duration::from_secs(15);
const TRAY_IDLE: &[u8] = include_bytes!("../icons/tray-idle.png");
const TRAY_ACTIVE: &[u8] = include_bytes!("../icons/tray-active.png");

struct AppState {
    settings: Mutex<Settings>,
    stats: Mutex<LifetimeStats>,
    clicker: Clicker,
    /// Set while the user is picking a screen position (hotkey is ignored meanwhile).
    picking: Arc<AtomicBool>,
    /// Set while the UI is recording a new hotkey.
    hotkey_suspended: AtomicBool,
    /// The page has drawn itself once, so the window can be shown without a flash.
    shown_once: AtomicBool,
    /// False while nobody can see the window; the webview draws nothing then.
    ui_awake: AtomicBool,
    /// Set while the window is being brought up; its in-between states must not send it to sleep.
    showing: AtomicBool,
    /// The window is being made right now.
    creating: AtomicBool,
    /// Its handle, 0 while there is no window.
    window_handle: Arc<AtomicIsize>,
    /// Goes up whenever the window is shown or hidden, so an old plan to let it go is dropped.
    comings_and_goings: AtomicU64,
    /// Tells the page whether it's still the same Glorp it remembers things from.
    life: String,
    last_run: Mutex<LiveStats>,
    /// The shortcut that really works right now: normally the chosen one.
    listening: Mutex<Option<String>>,
    /// Waiting for another app to let go of the chosen one.
    hoping: AtomicBool,
    /// This is the first start of a new version, and he hasn't told anyone yet.
    brand_new: AtomicBool,
}

#[derive(Clone, Serialize)]
struct StatePayload {
    running: bool,
    reason: &'static str,
}

#[derive(Clone, Serialize)]
struct PickPayload {
    x: i32,
    y: i32,
}

/// Tells the UI and the tray that the clicker started/stopped.
pub(crate) fn notify_state(app: &AppHandle, running: bool, reason: &'static str) {
    let _ = app.emit("clicker-state", StatePayload { running, reason });
    app.state::<TrayMenu>().stir();
    refresh_tray(app, running);
}

/// Adds a finished run to the lifetime stats, saves them, and tells the UI.
pub(crate) fn record_session(app: &AppHandle, session: Session) {
    let state = app.state::<AppState>();
    let snapshot = {
        let mut stats = state.stats.lock().unwrap();
        stats.record(&session);
        stats.clone()
    };
    let _ = stats::save(app, &state.stats);
    let _ = app.emit("stats-updated", snapshot);
}

fn refresh_tray(app: &AppHandle, running: bool) {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let bytes = if running { TRAY_ACTIVE } else { TRAY_IDLE };
        if let Ok(icon) = Image::from_bytes(bytes) {
            let _ = tray.set_icon(Some(icon));
        }
        let tip = if running {
            "Glorp Clicker · glorping!"
        } else {
            "Glorp Clicker · resting"
        };
        // Windows would lay its hint right over the menu.
        let tip = (!app.state::<TrayMenu>().is_open()).then_some(tip);
        let _ = tray.set_tooltip(Some(tip.unwrap_or_default()));
    }
}

fn pretty_hotkey(hotkey: &str) -> String {
    hotkey
        .split('+')
        .map(|part| {
            let p = part.trim();
            if let Some(rest) = p.strip_prefix("Key") {
                rest.to_string()
            } else if let Some(rest) = p.strip_prefix("Digit") {
                rest.to_string()
            } else {
                p.to_string()
            }
        })
        .collect::<Vec<_>>()
        .join("+")
}

pub(crate) fn remember_run(app: &AppHandle, live: &LiveStats) {
    *app.state::<AppState>().last_run.lock().unwrap() = live.clone();
}

/// Makes the window. It shows itself once its page has rendered (see `frontend_ready`).
fn create_window(app: &AppHandle) {
    let state = app.state::<AppState>();
    if state.creating.swap(true, Ordering::Relaxed) {
        return;
    }
    state.shown_once.store(false, Ordering::Relaxed);
    state.ui_awake.store(true, Ordering::Relaxed);
    let app = app.clone();
    // Not on the main thread: that one has to keep running for the webview to come up.
    thread::spawn(move || {
        let state = app.state::<AppState>();
        let made = app
            .config()
            .app
            .windows
            .first()
            .ok_or(tauri::Error::WindowNotFound)
            .and_then(|config| WebviewWindowBuilder::from_config(&app, config)?.build());
        if let Ok(window) = &made {
            let handle = window.hwnd().map(|h| h.0 as isize).unwrap_or(0);
            state.window_handle.store(handle, Ordering::Relaxed);
            fit_to_screen(window);
            watch_window(&app, window);
            watch_cover(&app, handle);
        }
        state.creating.store(false, Ordering::Relaxed);
        // Safety net in case the UI never reports ready.
        thread::sleep(Duration::from_secs(4));
        if made.is_ok() {
            frontend_ready(app.clone());
        }
        let handle = state.window_handle.load(Ordering::Relaxed);
        thread::sleep(Duration::from_secs(2));
        // For as long as this window lives.
        while handle != 0 && state.window_handle.load(Ordering::Relaxed) == handle {
            tidy_up(&app);
            thread::sleep(TIDY_EVERY);
        }
    });
}

/// Makes sure all of him is on screen: many laptops are too low for the full window. What doesn't
/// fit can be scrolled to.
fn fit_to_screen(window: &WebviewWindow) {
    let (Ok(Some(screen)), Ok(size), Ok(at)) = (window.current_monitor(), window.inner_size(), window.outer_position()) else {
        return;
    };
    let room = screen.work_area();
    let now = Area { x: at.x as f64, y: at.y as f64, w: size.width as f64, h: size.height as f64 };
    let room = Area { x: room.position.x as f64, y: room.position.y as f64, w: room.size.width as f64, h: room.size.height as f64 };
    if let Some(to) = fit::main_window(now, room, screen.scale_factor()) {
        let _ = window.set_size(PhysicalSize::new(to.w as u32, to.h as u32));
        let _ = window.set_position(PhysicalPosition::new(to.x as i32, to.y as i32));
    }
}

fn watch_window(app: &AppHandle, window: &WebviewWindow) {
    let h = app.clone();
    window.on_window_event(move |event| match event {
        // Closing the window only hides it; Glorp keeps living in the tray.
        WindowEvent::CloseRequested { api, .. } => {
            api.prevent_close();
            hide_main(&h);
        }
        // Windows reports minimizing and restoring as a resize.
        WindowEvent::Resized(_) => sync_ui_awake(&h),
        WindowEvent::Destroyed => h.state::<AppState>().window_handle.store(0, Ordering::Relaxed),
        _ => {}
    });
}

/// Tells the page when another window hides him completely, and when he can be seen again.
fn watch_cover(app: &AppHandle, handle: isize) {
    let app = app.clone();
    thread::spawn(move || {
        let state = app.state::<AppState>();
        let mut covered = false;
        while handle != 0 && state.window_handle.load(Ordering::Relaxed) == handle {
            let awake = state.ui_awake.load(Ordering::Relaxed) && state.shown_once.load(Ordering::Relaxed);
            let now = awake && covered::is_covered(handle);
            if now != covered {
                covered = now;
                let _ = app.emit("covered", covered);
            }
            thread::sleep(if awake { PEEK_EVERY } else { PEEK_EVERY * 5 });
        }
    });
}

/// Lets the webview go if the window is still closed after a while. That's most of Glorp's memory;
/// clicking, hotkey and tray don't need it. The page keeps what it wants to know next time.
fn plan_leaving(app: &AppHandle) {
    let state = app.state::<AppState>();
    let plan = state.comings_and_goings.fetch_add(1, Ordering::Relaxed) + 1;
    let app = app.clone();
    thread::spawn(move || {
        thread::sleep(NAP_BEFORE_LEAVING);
        let state = app.state::<AppState>();
        if state.comings_and_goings.load(Ordering::Relaxed) != plan || state.picking.load(Ordering::Relaxed) {
            return;
        }
        if let Some(w) = app.get_webview_window("main") {
            // Closed while a new hotkey was being recorded: nobody's left to finish that.
            if state.hotkey_suspended.load(Ordering::Relaxed) {
                let _ = suspend_hotkey(app.clone(), false);
            }
            state.ui_awake.store(false, Ordering::Relaxed);
            let _ = w.destroy();
            // Opened again in that very moment? Then he gets a new window.
            thread::sleep(Duration::from_millis(500));
            if state.comings_and_goings.load(Ordering::Relaxed) != plan && app.get_webview_window("main").is_none() {
                create_window(&app);
            }
        }
    });
}

/// Asks the webview to keep as little in memory as it can (while nobody's looking), or not.
fn set_frugal(window: &WebviewWindow, frugal: bool) {
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
    };
    use windows_core::Interface;
    let _ = window.with_webview(move |webview| unsafe {
        let level = if frugal { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW } else { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL };
        if let Ok(view) = webview.controller().CoreWebView2().and_then(|v| v.cast::<ICoreWebView2_19>()) {
            let _ = view.SetMemoryUsageTargetLevel(level);
        }
    });
}

/// Has the webview throw away what it no longer needs. Starting up leaves about 30 MB of that behind,
/// and by itself it would only clean up when the whole PC runs low.
fn tidy_up(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main").filter(|_| is_ui_awake(app)) {
        set_frugal(&w, true);
        thread::sleep(Duration::from_secs(1));
        // Closed in the meantime? Then it stays that way.
        set_frugal(&w, !is_ui_awake(app));
    }
}

/// Puts the webview to sleep or wakes it.
///
/// Hiding or minimizing a window does NOT stop its webview: it keeps drawing every animation at
/// the monitor's full frame rate for nobody (that cost 20-50% of a CPU core in the tray). Only
/// hiding the webview itself stops the drawing. The page notices via `visibilitychange`.
fn set_ui_awake(app: &AppHandle, awake: bool) {
    let Some(w) = app.get_webview_window("main") else {
        return;
    };
    if app.state::<AppState>().ui_awake.swap(awake, Ordering::Relaxed) == awake {
        return;
    }
    let webview: &tauri::Webview = w.as_ref();
    let _ = if awake { webview.show() } else { webview.hide() };
    set_frugal(&w, !awake);
}

/// Matches the webview's sleep state to whether the window is actually on screen.
fn sync_ui_awake(app: &AppHandle) {
    // Until the page has rendered once it has to stay awake, even though the window is hidden.
    let state = app.state::<AppState>();
    if !state.shown_once.load(Ordering::Relaxed) || state.showing.load(Ordering::Relaxed) {
        return;
    }
    if let Some(w) = app.get_webview_window("main") {
        let on_screen = w.is_visible().unwrap_or(true) && !w.is_minimized().unwrap_or(false);
        set_ui_awake(app, on_screen);
    }
}

pub(crate) fn is_ui_awake(app: &AppHandle) -> bool {
    app.state::<AppState>().ui_awake.load(Ordering::Relaxed)
}

fn show_main(app: &AppHandle) {
    let state = app.state::<AppState>();
    state.comings_and_goings.fetch_add(1, Ordering::Relaxed);
    let Some(w) = app.get_webview_window("main") else {
        create_window(app);
        return;
    };
    // Still loading: it comes up by itself in a moment.
    if state.shown_once.load(Ordering::Relaxed) {
        state.showing.store(true, Ordering::Relaxed);
        // Wake first, so the window never appears with a stale or empty picture.
        set_ui_awake(app, true);
        let _ = w.show();
        let _ = w.unminimize();
        // The screens may have changed since.
        fit_to_screen(&w);
        let _ = w.set_focus();
        state.showing.store(false, Ordering::Relaxed);
        sync_ui_awake(app);
    }
}

fn hide_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.hide();
        app.state::<TrayMenu>().stir();
        sync_ui_awake(app);
        plan_leaving(app);
    }
}

fn start(app: &AppHandle) -> bool {
    let state = app.state::<AppState>();
    let settings = state.settings.lock().unwrap().clone();
    app.state::<TrayMenu>().stop_counting();
    menu::look_at_icon(app);
    let started = state
        .clicker
        .start(app.clone(), settings, Arc::clone(&state.window_handle));
    if started {
        notify_state(app, true, "started");
    }
    started
}

fn stop(app: &AppHandle) -> bool {
    let stopped = app.state::<AppState>().clicker.stop();
    if stopped {
        notify_state(app, false, "stopped");
    }
    stopped
}

fn toggle(app: &AppHandle) -> bool {
    if app.state::<AppState>().clicker.is_running() {
        stop(app);
        false
    } else {
        start(app)
    }
}

fn register_hotkey(app: &AppHandle, hotkey: &str) -> Result<(), String> {
    let shortcut: Shortcut = hotkey
        .parse()
        .map_err(|_| format!("\"{hotkey}\" isn't a key combo Glorp understands"))?;
    let gs = app.global_shortcut();
    gs.unregister_all().map_err(|e| e.to_string())?;
    gs.register(shortcut)
        .map_err(|_| format!("{} is already used by another app", pretty_hotkey(hotkey)))
}

/// Listens for the chosen shortcut. If another app has it, the spare one stands in, he says so, and
/// takes the right one back as soon as it's free.
fn listen_for_hotkey(app: &AppHandle) {
    let state = app.state::<AppState>();
    let wanted = state.settings.lock().unwrap().hotkey.clone();
    let works = [wanted.as_str(), SPARE_HOTKEY].into_iter().find(|k| register_hotkey(app, k).is_ok()).map(String::from);
    let hopeful = works.as_ref() != Some(&wanted);
    now_listening(app, works);
    if !hopeful || state.hoping.swap(true, Ordering::Relaxed) {
        return;
    }
    let app = app.clone();
    thread::spawn(move || {
        let state = app.state::<AppState>();
        loop {
            thread::sleep(HOTKEY_AGAIN);
            let wanted = state.settings.lock().unwrap().hotkey.clone();
            let current = state.listening.lock().unwrap().clone();
            if current.as_ref() == Some(&wanted) {
                break;
            }
            // Not while the stand-in may be needed any moment to stop him.
            if state.clicker.is_running() || state.hotkey_suspended.load(Ordering::Relaxed) {
                continue;
            }
            let keys = app.global_shortcut();
            let Ok(shortcut) = wanted.parse::<Shortcut>() else { break };
            if keys.register(shortcut).is_ok() {
                if let Some(Ok(spare)) = current.map(|k| k.parse::<Shortcut>()) {
                    let _ = keys.unregister(spare);
                }
                now_listening(&app, Some(wanted));
                break;
            }
        }
        state.hoping.store(false, Ordering::Relaxed);
    });
}

fn now_listening(app: &AppHandle, hotkey: Option<String>) {
    let news = {
        let state = app.state::<AppState>();
        let mut listening = state.listening.lock().unwrap();
        let news = *listening != hotkey;
        *listening = hotkey.clone();
        news
    };
    if news {
        let _ = app.emit("hotkey", hotkey);
    }
}

/// Stops, and waits until that run is in the stats.
fn finish_clicking(app: &AppHandle) {
    stop(app);
    app.state::<AppState>().clicker.settle(Duration::from_secs(2));
}

// ---------------------------------------------------------------- commands

#[tauri::command]
fn get_settings(state: tauri::State<AppState>) -> Settings {
    state.settings.lock().unwrap().clone()
}

#[tauri::command]
fn update_settings(app: AppHandle, settings: Settings) -> Result<Settings, String> {
    let state = app.state::<AppState>();
    let new = settings.sanitized();
    let old = state.settings.lock().unwrap().clone();

    if new.hotkey != old.hotkey {
        if let Err(e) = register_hotkey(&app, &new.hotkey) {
            // Put the old hotkey back so the user is never left without one.
            listen_for_hotkey(&app);
            return Err(e);
        }
        now_listening(&app, Some(new.hotkey.clone()));
    }
    if new.autostart != old.autostart {
        let al = app.autolaunch();
        let res = if new.autostart { al.enable() } else { al.disable() };
        res.map_err(|e| format!("Couldn't change start-with-Windows: {e}"))?;
    }

    *state.settings.lock().unwrap() = new.clone();
    if new.interval_ms != old.interval_ms {
        state.clicker.set_interval(new.interval_ms);
    }
    settings::save(&app, &new)?;
    Ok(new)
}

#[tauri::command]
fn start_clicking(app: AppHandle) -> bool {
    start(&app)
}

#[tauri::command]
fn stop_clicking(app: AppHandle) -> bool {
    stop(&app)
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct RunReport {
    /// Different every time Glorp is started.
    life: String,
    running: bool,
    /// The run that's going on, or else the last one.
    last: LiveStats,
    /// The shortcut that works right now, if any.
    hotkey: Option<String>,
    barred: bool,
    version: String,
    /// He's just been updated. Only true the first time someone asks.
    brand_new: bool,
    /// A newer version that's waiting.
    update: Option<String>,
}

/// What a freshly opened page needs to know about the clicking so far.
#[tauri::command]
fn get_run(app: AppHandle, state: tauri::State<AppState>) -> RunReport {
    RunReport {
        life: state.life.clone(),
        running: state.clicker.is_running(),
        last: state.last_run.lock().unwrap().clone(),
        hotkey: state.listening.lock().unwrap().clone(),
        barred: state.clicker.is_barred(),
        version: app.package_info().version.to_string(),
        brand_new: state.brand_new.swap(false, Ordering::Relaxed),
        update: app.state::<Updates>().waiting(),
    }
}

/// While the UI records a new hotkey, the current one must not fire.
#[tauri::command]
fn suspend_hotkey(app: AppHandle, suspend: bool) -> Result<(), String> {
    let state = app.state::<AppState>();
    state.hotkey_suspended.store(suspend, Ordering::Relaxed);
    if suspend {
        app.global_shortcut()
            .unregister_all()
            .map_err(|e| e.to_string())
    } else {
        listen_for_hotkey(&app);
        Ok(())
    }
}

/// Hides the window, waits for a left click anywhere, then reports the point via
/// the `pick-result` event (payload is `null` when cancelled with Esc).
#[tauri::command]
fn pick_location(app: AppHandle) {
    let state = app.state::<AppState>();
    if state.picking.swap(true, Ordering::Relaxed) {
        return;
    }
    stop(&app);
    let picking = Arc::clone(&state.picking);
    hide_main(&app);
    thread::spawn(move || {
        let cancel = AtomicBool::new(false);
        let point = input::pick_point(&cancel, Duration::from_secs(60));
        picking.store(false, Ordering::Relaxed);
        show_main(&app);
        let _ = app.emit("pick-result", point.map(|(x, y)| PickPayload { x, y }));
    });
}

#[tauri::command]
fn get_stats(state: tauri::State<AppState>) -> LifetimeStats {
    state.stats.lock().unwrap().clone()
}

#[tauri::command]
fn reset_stats(app: AppHandle) -> Result<LifetimeStats, String> {
    stats::reset(&app, &app.state::<AppState>().stats)
}

/// Someone poked Glorp. This is important data.
#[tauri::command(async)]
fn record_poke(app: AppHandle) -> u64 {
    let state = app.state::<AppState>();
    let pokes = {
        let mut stats = state.stats.lock().unwrap();
        stats.pokes += 1;
        stats.pokes
    };
    let _ = stats::save(&app, &state.stats);
    // He can be poked in his window and in the tray menu: both keep count.
    let _ = app.emit("pokes", pokes);
    pokes
}

/// Called by the UI once it has rendered, so the window never flashes blank.
#[tauri::command]
fn frontend_ready(app: AppHandle) {
    let state = app.state::<AppState>();
    if !state.shown_once.swap(true, Ordering::Relaxed) {
        show_main(&app);
    }
}

#[tauri::command]
fn hide_window(app: AppHandle) {
    hide_main(&app);
}

#[tauri::command(async)]
fn quit_app(app: AppHandle) {
    finish_clicking(&app);
    app.exit(0);
}

// ---------------------------------------------------------------- setup

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    TrayIconBuilder::with_id(TRAY_ID)
        .icon(Image::from_bytes(TRAY_IDLE)?)
        .tooltip("Glorp Clicker · resting")
        .on_tray_icon_event(|tray, event| {
            let app = tray.app_handle();
            match event {
                TrayIconEvent::Click { button, button_state: MouseButtonState::Up, rect, .. } => match button {
                    MouseButton::Left => show_main(app),
                    MouseButton::Right => menu::open(app, rect),
                    _ => {}
                },
                TrayIconEvent::Enter { rect, .. } | TrayIconEvent::Move { rect, .. } => menu::mouse_on_icon(app, rect),
                _ => {}
            }
        })
        .build(app)?;
    refresh_tray(app, false);
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let launched_minimized = std::env::args().any(|a| a == AUTOSTART_FLAG);

    tauri::Builder::default()
        // Must be first: a second launch just brings the existing window forward.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            show_main(app);
        }))
        .plugin(
            tauri_plugin_autostart::Builder::new()
                .arg(AUTOSTART_FLAG)
                .app_name("Glorp Clicker")
                .build(),
        )
        .plugin(
            tauri_plugin_global_shortcut::Builder::new()
                .with_handler(|app, _shortcut, event| {
                    if event.state() != ShortcutState::Pressed {
                        return;
                    }
                    let state = app.state::<AppState>();
                    if state.picking.load(Ordering::Relaxed)
                        || state.hotkey_suspended.load(Ordering::Relaxed)
                    {
                        return;
                    }
                    toggle(app);
                })
                .build(),
        )
        .plugin(tauri_plugin_updater::Builder::new().build())
        .setup(move |app| {
            let handle = app.handle().clone();
            let saved = settings::load(&handle);
            let known = saved.is_some();
            let mut settings = saved.unwrap_or_default();
            let version = app.package_info().version.to_string();
            let new_version = settings.version_seen != version;
            if new_version {
                settings.version_seen = version;
                let _ = settings::save(&handle, &settings);
            }
            let brand_new = known && new_version;
            let in_tray = launched_minimized || settings.start_minimized;
            app.manage(AppState {
                settings: Mutex::new(settings),
                stats: Mutex::new(stats::load(&handle)),
                clicker: Clicker::default(),
                picking: Arc::new(AtomicBool::new(false)),
                hotkey_suspended: AtomicBool::new(false),
                shown_once: AtomicBool::new(false),
                ui_awake: AtomicBool::new(false),
                showing: AtomicBool::new(false),
                creating: AtomicBool::new(false),
                window_handle: Arc::new(AtomicIsize::new(0)),
                comings_and_goings: AtomicU64::new(0),
                life: SystemTime::now()
                    .duration_since(UNIX_EPOCH)
                    .map_or(0, |d| d.as_millis())
                    .to_string(),
                last_run: Mutex::new(LiveStats::default()),
                listening: Mutex::new(None),
                hoping: AtomicBool::new(false),
                brand_new: AtomicBool::new(brand_new),
            });
            app.manage(TrayMenu::default());
            app.manage(Updates::default());

            listen_for_hotkey(&handle);
            build_tray(&handle)?;

            // Started into the tray, he doesn't need a window at all until someone opens it.
            // A new version shows itself once either way.
            if !in_tray || brand_new {
                create_window(&handle);
            }
            update::keep_looking(&handle);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_settings,
            update_settings,
            start_clicking,
            stop_clicking,
            get_run,
            suspend_hotkey,
            pick_location,
            frontend_ready,
            get_stats,
            reset_stats,
            record_poke,
            hide_window,
            quit_app,
            update::check_update,
            update::install_update,
            menu::menu_ready,
            menu::menu_close,
            menu::menu_open_glorp,
            menu::menu_start,
            menu::menu_speed,
        ])
        // Raw mouse and keyboard events, up to 1000 a second: nothing here needs them.
        .device_event_filter(tauri::DeviceEventFilter::Always)
        .build(tauri::generate_context!())
        .expect("error while starting Glorp Clicker")
        .run(|_app, event| {
            // Having no window is normal for him. Only Quit (which comes with a code) ends him.
            if let RunEvent::ExitRequested { code: None, api, .. } = event {
                api.prevent_exit();
            }
        });
}
