//! Works out where his windows go, on any screen. All in real pixels, whatever the scaling.

/// Position and size.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Area {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

impl Area {
    pub fn right(&self) -> f64 {
        self.x + self.w
    }
    pub fn bottom(&self) -> f64 {
        self.y + self.h
    }
}

/// The main window's height if the screen has room for it, and the least he can do with.
const HEIGHT: f64 = 760.0;
const HEIGHT_LEAST: f64 = 460.0;
const MARGIN: f64 = 12.0;

/// The main window, made low enough for the free part of the screen, or `None` if it's fine already.
pub fn main_window(now: Area, room: Area, scale: f64) -> Option<Area> {
    let margin = MARGIN * scale;
    let h = (HEIGHT * scale).min(room.h - 2.0 * margin).max(HEIGHT_LEAST * scale).round();
    if (h - now.h).abs() <= 1.0 {
        return None;
    }
    let x = now.x.min(room.right() - now.w - margin).max(room.x);
    let y = now.y.min(room.bottom() - h - margin).max(room.y);
    Some(Area { x: x.round(), y: y.round(), w: now.w, h })
}

/// The tray menu's size, with room for him and the shadow (the page fills it from the bottom up), how
/// much of it around the edges is see-through (same number as in the page), and its distance to the icon.
pub const MENU: (f64, f64) = (304.0, 420.0);
const RIM: f64 = 22.0;
const GAP: f64 = 4.0;

/// The tray menu: above the icon, or below it if there's no room, all of it on the same screen.
/// Also gives where the middle of the icon is, from the menu's left edge and without the scaling.
pub fn menu(icon: Area, screen: Area, scale: f64) -> (Area, f64, bool) {
    let (w, h) = (MENU.0 * scale, MENU.1 * scale);
    let (rim, gap) = (RIM * scale, GAP * scale);
    let middle = icon.x + icon.w / 2.0;
    let above = icon.y - gap + rim - h;
    let below = above < screen.y;
    // Only the see-through rim may stick out at the sides.
    let x = (middle - w / 2.0).clamp(screen.x - rim / 2.0, (screen.right() + rim / 2.0 - w).max(screen.x));
    let y = if below { (icon.bottom() + gap).min(screen.bottom() - h + rim) } else { above };
    let at = Area { x: x.round(), y: y.round(), w: w.round(), h: h.round() };
    (at, (middle - x) / scale, below)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Screens people really have: size, scaling. The taskbar takes 48 at the bottom.
    const SCREENS: [(f64, f64, f64); 8] =
        [(2560.0, 1440.0, 1.0), (1920.0, 1080.0, 1.0), (1920.0, 1080.0, 1.25), (1920.0, 1080.0, 1.5), (1366.0, 768.0, 1.0), (3840.0, 2160.0, 2.0), (2880.0, 1800.0, 2.0), (1280.0, 720.0, 1.0)];

    #[test]
    fn all_of_him_is_on_every_screen() {
        for (w, h, scale) in SCREENS {
            // Also as the second screen, up and to the left of the main one.
            for (x, y) in [(0.0, 0.0), (-w, -300.0)] {
                let room = Area { x, y, w, h: h - 48.0 * scale };
                let (ww, wh) = (400.0 * scale, 760.0 * scale);
                let now = Area { x: x + (w - ww) / 2.0, y: y + (h - wh) / 2.0, w: ww, h: wh };
                let at = main_window(now, room, scale).unwrap_or(now);
                assert!(at.y >= room.y && at.bottom() <= room.bottom(), "{w}x{h} at {scale}: {at:?}");
                assert!(at.x >= room.x && at.right() <= room.right());
                assert!(at.h >= HEIGHT_LEAST * scale);
                assert_eq!(main_window(at, room, scale), None, "has to come to rest");
            }
        }
    }

    #[test]
    fn where_it_fits_it_is_left_alone() {
        // Partly off the screen because someone put it there.
        let now = Area { x: 2400.0, y: 900.0, w: 400.0, h: 760.0 };
        assert_eq!(main_window(now, Area { x: 0.0, y: 0.0, w: 2560.0, h: 1392.0 }, 1.0), None);
    }

    #[test]
    fn back_on_a_big_screen_he_grows_again() {
        let now = Area { x: 100.0, y: 12.0, w: 400.0, h: 600.0 };
        assert_eq!(main_window(now, Area { x: 0.0, y: 0.0, w: 2560.0, h: 1392.0 }, 1.0).unwrap().h, 760.0);
    }

    #[test]
    fn the_menu_is_at_the_icon_and_on_the_screen() {
        for (w, h, scale) in SCREENS {
            for (x, y) in [(0.0, 0.0), (-w, -300.0), (2560.0, 356.0)] {
                let screen = Area { x, y, w, h };
                let (iw, ih) = (32.0 * scale, 48.0 * scale);
                let bar = |ix: f64, iy: f64| Area { x: x + ix, y: y + iy, w: iw, h: ih };
                // Taskbar at the bottom (also right in the corner), at the top, at the left; and in the hidden icons.
                for (icon, is_below) in [
                    (bar(w * 0.85, h - ih), false),
                    (bar(w - iw, h - ih), false),
                    (bar(w * 0.85, 0.0), true),
                    (bar(0.0, h - 3.0 * ih), false),
                    (bar(w * 0.8, h - 3.0 * ih), false),
                ] {
                    let (at, middle, below) = menu(icon, screen, scale);
                    let rim = RIM * scale + 1.0;
                    assert_eq!(below, is_below, "{w}x{h} at {scale}: {icon:?}");
                    assert!(at.x >= screen.x - rim && at.right() <= screen.right() + rim && at.y >= screen.y && at.bottom() <= screen.bottom() + rim, "{at:?} on {screen:?}");
                    // It points at the icon, and never lies over it.
                    assert!((at.x + middle * scale - (icon.x + icon.w / 2.0)).abs() <= 1.0);
                    assert!(if below { at.y >= icon.bottom() } else { at.bottom() - rim <= icon.y });
                }
            }
        }
    }
}
