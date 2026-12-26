mod clicker;
mod covered;
mod input;
mod settings;
mod stats;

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
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, RunEvent, WebviewWindow, WebviewWindowBuilder, WindowEvent, Wry,
};
use tauri_plugin_autostart::ManagerExt as _;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

use clicker::{Clicker, LiveStats};
use settings::Settings;
use stats::{LifetimeStats, Session};

const TRAY_ID: &str = "glorp-tray";
const AUTOSTART_FLAG: &str = "--minimized";
/// How long the window stays ready for a quick return after it's closed to the tray. After that
/// the whole webview goes, and only the clicker itself (a few MB) stays.
const NAP_BEFORE_LEAVING: Duration = Duration::from_secs(60);
/// How often the open window clears out what it no longer needs.
const TIDY_EVERY: Duration = Duration::from_secs(30);
/// How often to check whether another window hides him; also how soon he moves again once it's gone.
const PEEK_EVERY: Duration = Duration::from_millis(100);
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
    tray_toggle: Mutex<Option<MenuItem<Wry>>>,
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
    let _ = stats::save(app, &snapshot);
    let _ = app.emit("stats-updated", snapshot);
}

fn refresh_tray(app: &AppHandle, running: bool) {
    let state = app.state::<AppState>();
    let hotkey = state.settings.lock().unwrap().hotkey.clone();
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
        let _ = tray.set_tooltip(Some(tip));
    }
    let item = state.tray_toggle.lock().unwrap().clone();
    if let Some(item) = item {
        let label = if running { "Stop clicking" } else { "Start clicking" };
        let _ = item.set_text(format!("{label}\t{}", pretty_hotkey(&hotkey)));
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
        let _ = w.set_focus();
        state.showing.store(false, Ordering::Relaxed);
        sync_ui_awake(app);
    }
}

fn hide_main(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.hide();
        sync_ui_awake(app);
        plan_leaving(app);
    }
}

fn start(app: &AppHandle) -> bool {
    let state = app.state::<AppState>();
    let settings = state.settings.lock().unwrap().clone();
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
            let _ = register_hotkey(&app, &old.hotkey);
            return Err(e);
        }
    }
    if new.autostart != old.autostart {
        let al = app.autolaunch();
        let res = if new.autostart { al.enable() } else { al.disable() };
        res.map_err(|e| format!("Couldn't change start-with-Windows: {e}"))?;
    }

    *state.settings.lock().unwrap() = new.clone();
    settings::save(&app, &new)?;
    if new.hotkey != old.hotkey {
        refresh_tray(&app, state.clicker.is_running());
    }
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
}

/// What a freshly opened page needs to know about the clicking so far.
#[tauri::command]
fn get_run(state: tauri::State<AppState>) -> RunReport {
    RunReport {
        life: state.life.clone(),
        running: state.clicker.is_running(),
        last: state.last_run.lock().unwrap().clone(),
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
        let hotkey = state.settings.lock().unwrap().hotkey.clone();
        register_hotkey(&app, &hotkey)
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
    let fresh = LifetimeStats::default();
    *app.state::<AppState>().stats.lock().unwrap() = fresh.clone();
    stats::save(&app, &fresh)?;
    Ok(fresh)
}

/// Someone poked Glorp. This is important data.
#[tauri::command]
fn record_poke(app: AppHandle) -> u64 {
    let state = app.state::<AppState>();
    let snapshot = {
        let mut stats = state.stats.lock().unwrap();
        stats.pokes += 1;
        stats.clone()
    };
    let _ = stats::save(&app, &snapshot);
    snapshot.pokes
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

#[tauri::command]
fn quit_app(app: AppHandle) {
    stop(&app);
    app.exit(0);
}

// ---------------------------------------------------------------- setup

fn build_tray(app: &AppHandle) -> tauri::Result<()> {
    let toggle_item = MenuItem::with_id(app, "toggle", "Start clicking", true, None::<&str>)?;
    let open_item = MenuItem::with_id(app, "open", "Open Glorp", true, None::<&str>)?;
    let quit_item = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[
            &toggle_item,
            &open_item,
            &PredefinedMenuItem::separator(app)?,
            &quit_item,
        ],
    )?;
    *app.state::<AppState>().tray_toggle.lock().unwrap() = Some(toggle_item);

    TrayIconBuilder::with_id(TRAY_ID)
        .icon(Image::from_bytes(TRAY_IDLE)?)
        .tooltip("Glorp Clicker · resting")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "toggle" => {
                toggle(app);
            }
            "open" => show_main(app),
            "quit" => quit_app(app.clone()),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_main(tray.app_handle());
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
        .setup(move |app| {
            let handle = app.handle().clone();
            let settings = settings::load(&handle);
            let hotkey = settings.hotkey.clone();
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
                tray_toggle: Mutex::new(None),
            });

            if register_hotkey(&handle, &hotkey).is_err() {
                // Fall back to the default if the saved one is taken.
                let _ = register_hotkey(&handle, "F6");
            }
            build_tray(&handle)?;

            // Started into the tray, he doesn't need a window at all until someone opens it.
            if !in_tray {
                create_window(&handle);
            }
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
