//! Can anyone see Glorp? While a single other window lies over all of him (a fullscreen game, a
//! maximized browser), his page holds every animation still, and drawing costs nothing.
//!
//! When in doubt he counts as visible: freezing where someone can see it would be far worse than
//! drawing for nobody.

use std::{ffi::c_void, mem::size_of, ptr::null_mut};
use windows_sys::Win32::{
    Foundation::{HWND, RECT},
    Graphics::{
        Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED, DWMWA_EXTENDED_FRAME_BOUNDS},
        Gdi::GetWindowRgnBox,
    },
    UI::WindowsAndMessaging::{
        GetWindow, GetWindowLongW, IsIconic, IsWindowVisible, GWL_EXSTYLE, GW_HWNDPREV, WS_EX_LAYERED,
        WS_EX_NOREDIRECTIONBITMAP, WS_EX_TRANSPARENT,
    },
};

/// Windows that may be see-through: overlays, widgets, and those drawing themselves in glass.
const MAYBE_GLASS: u32 = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_NOREDIRECTIONBITMAP;
/// Never look at more windows than this.
const ENOUGH: usize = 500;

unsafe fn frame(hwnd: HWND) -> Option<RECT> {
    let mut r = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    let ok = DwmGetWindowAttribute(hwnd, DWMWA_EXTENDED_FRAME_BOUNDS as u32, &mut r as *mut _ as *mut c_void, size_of::<RECT>() as u32);
    (ok == 0 && r.right > r.left && r.bottom > r.top).then_some(r)
}

/// Shown according to Windows, but not on screen: on another virtual desktop, or a sleeping app.
unsafe fn cloaked(hwnd: HWND) -> bool {
    let mut value = 0u32;
    DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED as u32, &mut value as *mut _ as *mut c_void, size_of::<u32>() as u32) == 0 && value != 0
}

/// Whether one window lies over all of this one, or it's on another virtual desktop.
pub fn is_covered(handle: isize) -> bool {
    let hwnd = handle as HWND;
    unsafe {
        if cloaked(hwnd) {
            return true;
        }
        let Some(me) = frame(hwnd) else { return false };
        let mut above = GetWindow(hwnd, GW_HWNDPREV);
        for _ in 0..ENOUGH {
            if above == null_mut() {
                return false;
            }
            if IsWindowVisible(above) != 0
                && IsIconic(above) == 0
                && GetWindowLongW(above, GWL_EXSTYLE) as u32 & MAYBE_GLASS == 0
                && frame(above).is_some_and(|r| r.left <= me.left && r.top <= me.top && r.right >= me.right && r.bottom >= me.bottom)
                && !cloaked(above)
                // 0: it has no cut-out shape.
                && GetWindowRgnBox(above, &mut RECT { left: 0, top: 0, right: 0, bottom: 0 }) == 0
            {
                return true;
            }
            above = GetWindow(above, GW_HWNDPREV);
        }
    }
    false
}
