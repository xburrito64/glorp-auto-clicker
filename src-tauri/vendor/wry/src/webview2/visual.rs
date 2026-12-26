// Glorp Clicker's own addition to wry; everything else in this folder is wry 0.57.0 as released.
//
// Normally the browser puts its own window inside ours and Windows hands it every mouse message
// directly. A gaming mouse sends up to 1000 of those a second, and the browser spends about a
// quarter of a CPU core just receiving them, no matter what's on the page.
//
// Here the browser only draws ("visual hosting", the way Windows' own apps embed it) and the mouse
// comes to our window. We pass everything on, but movements only as often as anyone can see.

use std::{
  cell::{Cell, RefCell},
  sync::mpsc,
  time::Duration,
};

use webview2_com::{Microsoft::Web::WebView2::Win32::*, *};
use windows::{
  core::Interface,
  Win32::{
    Foundation::*,
    Graphics::{DirectComposition::*, Gdi::ScreenToClient},
    UI::{Input::KeyboardAndMouse::*, Shell::*, WindowsAndMessaging::*},
  },
};

const WM_MOUSELEAVE: u32 = 0x02a3;
const SUBCLASS_ID: usize = 0x61;
/// The pause after each movement: relaxed while the mouse just wanders around, short while a button
/// is held (dragging a slider should feel direct).
const WANDER: Duration = Duration::from_millis(35);
const DRAG: Duration = Duration::from_millis(8);
/// Mouse button flags in a mouse message's wparam (left, right, middle, X1, X2).
const BUTTONS: usize = 0x73;

struct Visual {
  browser: ICoreWebView2CompositionController,
  controller: ICoreWebView2Controller,
  // These hold what's on screen; dropping them would make the window go blank.
  _device: IDCompositionDesktopDevice,
  _target: IDCompositionTarget,
  _root: IDCompositionVisual2,
  /// The mouse is over the page, and Windows will tell us when it leaves.
  inside: Cell<bool>,
  cursor: Cell<HCURSOR>,
  token: RefCell<i64>,
}

impl Visual {
  fn send(&self, msg: u32, keys: usize, data: u32, at: POINT) {
    unsafe {
      let _ = self.browser.SendMouseInput(
        COREWEBVIEW2_MOUSE_EVENT_KIND(msg as i32),
        COREWEBVIEW2_MOUSE_EVENT_VIRTUAL_KEYS((keys & 0xffff) as i32),
        data,
        at,
      );
    }
  }

  fn moved(&self, hwnd: HWND, keys: usize, at: POINT) {
    if !self.inside.replace(true) {
      let mut track = TRACKMOUSEEVENT {
        cbSize: std::mem::size_of::<TRACKMOUSEEVENT>() as u32,
        dwFlags: TME_LEAVE,
        hwndTrack: hwnd,
        dwHoverTime: 0,
      };
      let _ = unsafe { TrackMouseEvent(&mut track) };
    }
    self.send(WM_MOUSEMOVE, keys, 0, at);
    // A breather. Windows merges all movements that pile up meanwhile into one, with the newest
    // position. Taking hundreds of them out of the queue costs more than all the rest here
    // together, and waiting for "anything but movement" doesn't help: each one ends the wait.
    // Clicks and everything else come through right after.
    std::thread::sleep(if keys & BUTTONS != 0 { DRAG } else { WANDER });
  }
}

fn point_in(lparam: LPARAM) -> POINT {
  POINT {
    x: (lparam.0 & 0xffff) as i16 as i32,
    y: ((lparam.0 >> 16) & 0xffff) as i16 as i32,
  }
}

unsafe extern "system" fn proc(
  hwnd: HWND,
  msg: u32,
  wparam: WPARAM,
  lparam: LPARAM,
  _id: usize,
  data: usize,
) -> LRESULT {
  let visual = &*(data as *const Visual);
  match msg {
    WM_MOUSEMOVE => {
      visual.moved(hwnd, wparam.0, point_in(lparam));
      return LRESULT(0);
    }
    WM_LBUTTONDOWN | WM_LBUTTONUP | WM_LBUTTONDBLCLK | WM_RBUTTONDOWN | WM_RBUTTONUP
    | WM_RBUTTONDBLCLK | WM_MBUTTONDOWN | WM_MBUTTONUP | WM_MBUTTONDBLCLK | WM_XBUTTONDOWN
    | WM_XBUTTONUP | WM_XBUTTONDBLCLK => {
      let up = matches!(msg, WM_LBUTTONUP | WM_RBUTTONUP | WM_MBUTTONUP | WM_XBUTTONUP);
      if up {
        // Let go of the mouse with the last button.
        if wparam.0 & BUTTONS == 0 && GetCapture() == hwnd {
          let _ = ReleaseCapture();
        }
      } else {
        // Keep getting the mouse when it's dragged out of the window.
        SetCapture(hwnd);
        let _ = visual.controller.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
      }
      let button = matches!(msg, WM_XBUTTONDOWN | WM_XBUTTONUP | WM_XBUTTONDBLCLK);
      let extra = if button { (wparam.0 >> 16) as u32 & 0xffff } else { 0 };
      visual.send(msg, wparam.0, extra, point_in(lparam));
      return LRESULT(if button { 1 } else { 0 });
    }
    WM_MOUSEWHEEL | WM_MOUSEHWHEEL => {
      let mut at = point_in(lparam);
      let _ = ScreenToClient(hwnd, &mut at);
      let turned = (wparam.0 >> 16) as u16 as i16 as i32 as u32;
      visual.send(msg, wparam.0, turned, at);
      return LRESULT(0);
    }
    WM_MOUSELEAVE => {
      visual.inside.set(false);
      visual.send(WM_MOUSELEAVE, 0, 0, POINT::default());
      return LRESULT(0);
    }
    WM_SETCURSOR if (lparam.0 & 0xffff) as u32 == HTCLIENT => {
      SetCursor(Some(visual.cursor.get()));
      return LRESULT(1);
    }
    WM_SETFOCUS => {
      let _ = visual.controller.MoveFocus(COREWEBVIEW2_MOVE_FOCUS_REASON_PROGRAMMATIC);
      return LRESULT(0);
    }
    WM_NCDESTROY => {
      let _ = RemoveWindowSubclass(hwnd, Some(proc), SUBCLASS_ID);
      drop(Box::from_raw(data as *mut Visual));
    }
    _ => {}
  }
  DefSubclassProc(hwnd, msg, wparam, lparam)
}

/// Creates a browser that draws into `hwnd` without a window of its own.
pub unsafe fn create(
  hwnd: HWND,
  env: &ICoreWebView2Environment10,
  options: &ICoreWebView2ControllerOptions,
) -> crate::Result<ICoreWebView2Controller> {
  let device: IDCompositionDesktopDevice = DCompositionCreateDevice2(None::<&windows::core::IUnknown>)?;
  let target = device.CreateTargetForHwnd(hwnd, true)?;
  let root = device.CreateVisual()?;
  target.SetRoot(&root)?;

  let (tx, rx) = mpsc::channel();
  let handler = CreateCoreWebView2CompositionControllerCompletedHandler::create(Box::new(
    move |error_code, controller| {
      let result: windows::core::Result<_> =
        error_code.and_then(|_| controller.ok_or_else(|| windows::core::Error::from(E_POINTER)));
      tx.send(result)
        .map_err(|_| windows::core::Error::from(E_UNEXPECTED))
    },
  ));
  env.CreateCoreWebView2CompositionControllerWithOptions(hwnd, options, &handler)?;
  let browser: ICoreWebView2CompositionController = webview2_com::wait_with_pump(rx)??;

  browser.SetRootVisualTarget(&root)?;
  device.Commit()?;
  let controller: ICoreWebView2Controller = browser.cast()?;

  let visual = Box::into_raw(Box::new(Visual {
    browser: browser.clone(),
    controller: controller.clone(),
    _device: device,
    _target: target,
    _root: root,
    inside: Cell::new(false),
    cursor: Cell::new(LoadCursorW(None, IDC_ARROW)?),
    token: RefCell::new(0),
  }));
  let _ = SetWindowSubclass(hwnd, Some(proc), SUBCLASS_ID, visual as usize);

  // The page wants a different cursor (a hand over buttons).
  let window = hwnd.0 as isize;
  let _ = browser.add_CursorChanged(
    &CursorChangedEventHandler::create(Box::new(move |browser, _| {
      let Some(browser) = browser else { return Ok(()) };
      let mut cursor = HCURSOR::default();
      browser.Cursor(&mut cursor)?;
      let mut data = 0usize;
      let hwnd = HWND(window as _);
      if GetWindowSubclass(hwnd, Some(proc), SUBCLASS_ID, Some(&mut data)).as_bool() {
        let visual = &*(data as *const Visual);
        visual.cursor.set(cursor);
        if visual.inside.get() {
          SetCursor(Some(cursor));
        }
      }
      Ok(())
    })),
    &mut *(*visual).token.borrow_mut(),
  );
  Ok(controller)
}
