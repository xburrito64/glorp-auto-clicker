//! The menu that comes up when Glorp's tray icon is right-clicked: a small see-through window of
//! its own (`src/routes/menu`), standing right above the icon.
//!
//! Like the main window it only exists while it's needed, so in the tray he still costs nothing.

use serde::Serialize;
use std::{
    sync::{
        atomic::{AtomicBool, AtomicIsize, AtomicU32, AtomicU64, Ordering},
        Mutex,
    },
    thread,
    time::{Duration, Instant},
};
use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, PhysicalSize, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

use crate::{
    input,
    settings::{PositionMode, Settings},
    AppState,
};

const LABEL: &str = "menu";
/// The window, in the page's own units. Most of it is see-through room for Glorp's head and the
/// shadow; the page fills it from the bottom up.
const SIZE: (f64, f64) = (304.0, 420.0);
/// See-through rim below the menu, for its shadow. (Same number as in the page.)
const RIM: f64 = 22.0;
/// Between the menu and the icon.
const GAP: f64 = 4.0;
/// How long the page takes to melt back into the tray.
const LEAVING: Duration = Duration::from_millis(260);
/// How long it stays ready for the next right-click before it's let go.
const NAP: Duration = Duration::from_secs(60);
/// The mouse resting on his icon for this long probably means a click is coming: he gets the menu
/// ready, which saves about half of the wait. If none comes, it's soon let go again.
const LINGERS: Duration = Duration::from_millis(70);
const NAP_UNUSED: Duration = Duration::from_secs(12);
const WATCH_EVERY: Duration = Duration::from_millis(15);
const COUNT_FROM: u32 = 3;

/// x, y, width and height on screen.
#[derive(Clone, Copy, Default)]
struct Spot(f64, f64, f64, f64);

pub struct TrayMenu {
    /// It's meant to be open.
    open: AtomicBool,
    /// It can be seen, also while it's still on its way out.
    on_screen: AtomicBool,
    /// Its page can take orders.
    ready: AtomicBool,
    creating: AtomicBool,
    handle: AtomicIsize,
    /// Goes up at each opening and closing, so old plans are dropped.
    turn: AtomicU64,
    /// Where the tray icon is, and whether the mouse is on it.
    icon: Mutex<Spot>,
    over_icon: AtomicBool,
    /// Counting down to the first click: which number he's at (0: not counting) and which count it is.
    count: AtomicU32,
    counting: AtomicU64,
    /// When there was last anything going on, for whether he has dozed off.
    last_awake: Mutex<Instant>,
}

impl Default for TrayMenu {
    fn default() -> Self {
        Self {
            open: AtomicBool::new(false),
            on_screen: AtomicBool::new(false),
            ready: AtomicBool::new(false),
            creating: AtomicBool::new(false),
            handle: AtomicIsize::new(0),
            turn: AtomicU64::new(0),
            icon: Mutex::default(),
            over_icon: AtomicBool::new(false),
            count: AtomicU32::new(0),
            counting: AtomicU64::new(0),
            last_awake: Mutex::new(Instant::now()),
        }
    }
}

impl TrayMenu {
    /// While someone uses his menu he doesn't click: his own clicks would hit it, or close it, or
    /// carry the mouse away from it. Same on the tray icon, for clicks that go where the mouse is.
    pub fn holds_clicks(&self, at_cursor: bool) -> bool {
        self.on_screen.load(Ordering::Relaxed)
            || (at_cursor && self.over_icon.load(Ordering::Relaxed) && self.cursor_at_icon())
    }

    /// Where the icon is, or was: it says nothing about whether it can be seen right now.
    fn cursor_at_icon(&self) -> bool {
        let Spot(x, y, w, h) = *self.icon.lock().unwrap();
        let (cx, cy) = input::cursor_pos();
        let (cx, cy) = (cx as f64, cy as f64);
        cx >= x && cx < x + w && cy >= y && cy < y + h
    }

    fn remember_icon(&self, rect: tauri::Rect) {
        let at = rect.position.to_physical::<f64>(1.0);
        let size = rect.size.to_physical::<f64>(1.0);
        *self.icon.lock().unwrap() = Spot(at.x, at.y, size.width, size.height);
    }

    pub fn is_open(&self) -> bool {
        self.open.load(Ordering::Relaxed)
    }

    /// Something happened: he's wide awake.
    pub fn stir(&self) {
        *self.last_awake.lock().unwrap() = Instant::now();
    }

    pub fn stop_counting(&self) {
        self.counting.fetch_add(1, Ordering::Relaxed);
        self.count.store(0, Ordering::Relaxed);
    }
}

/// What the page needs to know each time it opens.
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct Opening {
    settings: Settings,
    running: bool,
    /// In the run that's going on.
    clicks: u64,
    today: u64,
    count: u32,
    /// How long nothing has happened.
    quiet_secs: u64,
    /// Where the middle of the tray icon is, from the window's left edge.
    icon_x: f64,
    /// No room above the icon: the menu hangs below it.
    below: bool,
}

/// Windows says the mouse is on his icon.
pub fn mouse_on_icon(app: &AppHandle, rect: tauri::Rect) {
    app.state::<TrayMenu>().remember_icon(rect);
    look_at_icon(app);
}

/// If the mouse is on his icon, remembers that for as long as it stays there. We aren't reliably told
/// when it leaves, or when the little window with the hidden icons closes under it, so we look ourselves.
pub fn look_at_icon(app: &AppHandle) {
    let menu = app.state::<TrayMenu>();
    let on_icon = |menu: &TrayMenu| menu.cursor_at_icon() && input::cursor_over_tray();
    if !on_icon(&menu) || menu.over_icon.swap(true, Ordering::Relaxed) {
        return;
    }
    let app = app.clone();
    thread::spawn(move || {
        let menu = app.state::<TrayMenu>();
        let since = Instant::now();
        let mut expected = false;
        while on_icon(&menu) {
            if !expected && since.elapsed() >= LINGERS {
                expected = true;
                if app.get_webview_window(LABEL).is_none() {
                    create(&app);
                }
            }
            thread::sleep(LINGERS / 2);
        }
        menu.over_icon.store(false, Ordering::Relaxed);
    });
}

pub fn open(app: &AppHandle, icon: tauri::Rect) {
    let state = app.state::<AppState>();
    let menu = app.state::<TrayMenu>();
    if state.picking.load(Ordering::Relaxed) {
        return;
    }
    menu.remember_icon(icon);
    menu.turn.fetch_add(1, Ordering::Relaxed);
    menu.open.store(true, Ordering::Relaxed);
    // From here on, so he's already still while the page is on its way.
    menu.on_screen.store(true, Ordering::Relaxed);
    crate::refresh_tray(app, state.clicker.is_running());
    if menu.ready.load(Ordering::Relaxed) && app.get_webview_window(LABEL).is_some() {
        appear(app);
    } else {
        create(app);
    }
}

fn create(app: &AppHandle) {
    let menu = app.state::<TrayMenu>();
    if menu.creating.swap(true, Ordering::Relaxed) {
        return;
    }
    menu.ready.store(false, Ordering::Relaxed);
    let app = app.clone();
    // Not on the main thread: that one has to keep running for the webview to come up.
    thread::spawn(move || {
        let menu = app.state::<TrayMenu>();
        // Both windows share one browser, which only works if they start it the same way.
        let flags = app.config().app.windows.first().and_then(|w| w.additional_browser_args.clone()).unwrap_or_default();
        let made = WebviewWindowBuilder::new(&app, LABEL, WebviewUrl::App("menu".into()))
            .title("Glorp")
            .inner_size(SIZE.0, SIZE.1)
            .decorations(false)
            .transparent(true)
            .shadow(false)
            .resizable(false)
            .always_on_top(true)
            .skip_taskbar(true)
            .visible(false)
            .additional_browser_args(&flags)
            .build();
        menu.creating.store(false, Ordering::Relaxed);
        let Ok(window) = made else {
            menu.open.store(false, Ordering::Relaxed);
            menu.on_screen.store(false, Ordering::Relaxed);
            return;
        };
        let handle = window.hwnd().map(|h| h.0 as isize).unwrap_or(0);
        menu.handle.store(handle, Ordering::Relaxed);
    });
}

/// The page is up and listening.
#[tauri::command]
pub fn menu_ready(app: AppHandle) {
    let menu = app.state::<TrayMenu>();
    menu.ready.store(true, Ordering::Relaxed);
    if menu.open.load(Ordering::Relaxed) {
        appear(&app);
    } else {
        let turn = menu.turn.load(Ordering::Relaxed);
        thread::spawn(move || rest(&app, turn, NAP_UNUSED));
    }
}

fn appear(app: &AppHandle) {
    let state = app.state::<AppState>();
    let menu = app.state::<TrayMenu>();
    let Some(window) = app.get_webview_window(LABEL) else { return };
    let (icon_x, below) = place(app, &window, *menu.icon.lock().unwrap());
    let clicks = state.clicker.clicks();
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let opening = Opening {
        settings: state.settings.lock().unwrap().clone(),
        running: clicks.is_some(),
        clicks: clicks.unwrap_or(0),
        today: state.stats.lock().unwrap().daily.get(&today).copied().unwrap_or(0) + clicks.unwrap_or(0),
        count: menu.count.load(Ordering::Relaxed),
        quiet_secs: menu.last_awake.lock().unwrap().elapsed().as_secs(),
        icon_x,
        below,
    };
    let webview: &tauri::Webview = window.as_ref();
    let _ = webview.show();
    let _ = app.emit_to(LABEL, "menu-open", opening);
    // The little window with the hidden icons closes as soon as another one takes the keyboard from
    // it. So next to that one the menu stays a mere guest, like other apps' menus.
    let guest = input::cursor_over_hidden_icons();
    let _ = window.set_focusable(!guest);
    let _ = window.show();
    input::keep_out_of_alt_tab(menu.handle.load(Ordering::Relaxed));
    if !guest {
        let _ = window.set_focus();
    }
    watch(app, menu.turn.load(Ordering::Relaxed), guest);
}

/// Puts the window above the icon (below it if there's no room), all of it on the same screen.
fn place(app: &AppHandle, window: &WebviewWindow, icon: Spot) -> (f64, bool) {
    let Spot(x, y, w, h) = icon;
    let middle = x + w / 2.0;
    let Some(screen) = app.monitor_from_point(middle, y + h / 2.0).ok().flatten() else {
        return (SIZE.0 / 2.0, false);
    };
    let scale = screen.scale_factor();
    let (at, size) = (screen.position(), screen.size());
    let (left, top) = (at.x as f64, at.y as f64);
    let (right, bottom) = (left + size.width as f64, top + size.height as f64);
    let (width, height) = (SIZE.0 * scale, SIZE.1 * scale);
    let (rim, gap) = (RIM * scale, GAP * scale);
    let above = y - gap + rim - height;
    let below = above < top;
    // Only the see-through rim may stick out at the sides.
    let wx = (middle - width / 2.0).clamp(left - rim / 2.0, (right + rim / 2.0 - width).max(left));
    let wy = if below { (y + h + gap).min(bottom - height + rim) } else { above };
    let _ = window.set_size(PhysicalSize::new(width.round() as u32, height.round() as u32));
    let _ = window.set_position(PhysicalPosition::new(wx.round() as i32, wy.round() as i32));
    // Moving to a screen with another scale makes Windows resize it on the way.
    let _ = window.set_size(PhysicalSize::new(width.round() as u32, height.round() as u32));
    ((middle - wx) / scale, below)
}

/// Closes the menu as soon as someone clicks anywhere else or goes to another window.
/// A `guest` doesn't get any keys, so those are looked after here as well.
fn watch(app: &AppHandle, turn: u64, mut guest: bool) {
    let app = app.clone();
    thread::spawn(move || {
        let menu = app.state::<TrayMenu>();
        let handle = menu.handle.load(Ordering::Relaxed);
        let (mut released, mut was_front) = (false, false);
        // Whoever has the keyboard now may keep it.
        let host = input::front();
        let mut behind = 0;
        while menu.turn.load(Ordering::Relaxed) == turn {
            let pressed = input::any_button_down();
            // The right-click that opened it doesn't count.
            released |= !pressed;
            if released && pressed && !input::cursor_over(handle) {
                return close(&app);
            }
            if guest && input::escape_down() {
                return close(&app);
            }
            if let Some(step) = input::arrow_down().filter(|_| guest) {
                guest = false;
                if let Some(w) = app.get_webview_window(LABEL) {
                    let _ = w.set_focusable(true);
                    input::keep_out_of_alt_tab(handle);
                    let _ = w.set_focus();
                    let _ = app.emit_to(LABEL, "menu-step", step);
                }
            }
            let front = input::front();
            if front == handle {
                was_front = true;
                behind = 0;
            } else if guest && front == host {
                behind = 0;
            } else if was_front || guest {
                behind += 1;
                if behind > 3 {
                    return close(&app);
                }
            }
            thread::sleep(WATCH_EVERY);
        }
    });
}

/// It melts back into the tray, and a while later the page is let go.
pub fn close(app: &AppHandle) {
    let menu = app.state::<TrayMenu>();
    menu.open.store(false, Ordering::Relaxed);
    let turn = menu.turn.fetch_add(1, Ordering::Relaxed) + 1;
    menu.stir();
    crate::refresh_tray(app, app.state::<AppState>().clicker.is_running());
    let _ = app.emit_to(LABEL, "menu-close", ());
    let app = app.clone();
    thread::spawn(move || {
        let menu = app.state::<TrayMenu>();
        thread::sleep(LEAVING);
        if menu.turn.load(Ordering::Relaxed) == turn {
            rest(&app, turn, NAP);
        }
    });
}

/// Out of sight, but ready for a while; then the page is let go. Unless it's opened meanwhile.
fn rest(app: &AppHandle, turn: u64, nap: Duration) {
    let menu = app.state::<TrayMenu>();
    if let Some(w) = app.get_webview_window(LABEL) {
        let _ = w.hide();
        // Or it would go on drawing for nobody.
        let webview: &tauri::Webview = w.as_ref();
        let _ = webview.hide();
    }
    menu.on_screen.store(false, Ordering::Relaxed);
    thread::sleep(nap);
    if menu.turn.load(Ordering::Relaxed) != turn {
        return;
    }
    if let Some(w) = app.get_webview_window(LABEL) {
        menu.ready.store(false, Ordering::Relaxed);
        menu.handle.store(0, Ordering::Relaxed);
        let _ = w.destroy();
        // Right-clicked in that very moment? Then it gets a new window.
        thread::sleep(Duration::from_millis(500));
        if menu.open.load(Ordering::Relaxed) && app.get_webview_window(LABEL).is_none() {
            create(app);
        }
    }
}

#[tauri::command]
pub fn menu_close(app: AppHandle) {
    close(&app);
}

#[tauri::command]
pub fn menu_open_glorp(app: AppHandle) {
    close(&app);
    crate::show_main(&app);
}

/// Starts clicking. If he clicks wherever the mouse is, he counts down first (like the big button
/// in his window): the mouse is still at the menu then. Asking again calls it off.
#[tauri::command]
pub fn menu_start(app: AppHandle) {
    let state = app.state::<AppState>();
    let menu = app.state::<TrayMenu>();
    if menu.count.load(Ordering::Relaxed) > 0 {
        menu.stop_counting();
        let _ = app.emit_to(LABEL, "menu-count", 0);
        return;
    }
    let at_cursor = state.settings.lock().unwrap().position_mode == PositionMode::Cursor;
    if !at_cursor {
        close(&app);
        crate::start(&app);
        return;
    }
    let mine = menu.counting.fetch_add(1, Ordering::Relaxed) + 1;
    menu.count.store(COUNT_FROM, Ordering::Relaxed);
    thread::spawn(move || {
        let menu = app.state::<TrayMenu>();
        for n in (1..=COUNT_FROM).rev() {
            menu.count.store(n, Ordering::Relaxed);
            let _ = app.emit_to(LABEL, "menu-count", n);
            let until = Instant::now() + Duration::from_secs(1);
            while Instant::now() < until {
                thread::sleep(Duration::from_millis(20));
                if menu.counting.load(Ordering::Relaxed) != mine {
                    return;
                }
            }
        }
        if menu.open.load(Ordering::Relaxed) {
            close(&app);
        }
        crate::start(&app);
    });
}

/// Another speed, also for the run that's going on.
#[tauri::command]
pub fn menu_speed(app: AppHandle, interval_ms: f64) -> Result<Settings, String> {
    let state = app.state::<AppState>();
    let new = {
        let mut settings = state.settings.lock().unwrap();
        settings.interval_ms = interval_ms;
        *settings = settings.clone().sanitized();
        settings.clone()
    };
    state.clicker.set_interval(new.interval_ms);
    crate::settings::save(&app, &new)?;
    // His window has a copy of its own, and would put the old speed back.
    let _ = app.emit("speed-changed", new.interval_ms);
    Ok(new)
}
