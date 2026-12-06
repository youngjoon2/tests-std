//! The one place where the app opens a window, and the square outer corners it asks for
//! (ADR 0049, package WIN-CORNER; `hbstudio.md`, "창의 바깥 모서리").
//!
//! Every window of the product code (the main window, the settings window, any window added
//! later) is opened through [`open`]. The integration test `win_corner` holds the crate's
//! source to that: gpui's `App::open_window` is called here and nowhere else.
//!
//! On Windows 11 the desktop window manager (DWM) rounds a window's outer corners. Before the
//! root view is built and before the first frame, [`open`] sets the window's DWM corner
//! preference to "never round" (`DWMWA_WINDOW_CORNER_PREFERENCE` = `DWMWCP_DONOTROUND`).
//! That one attribute is all it changes: not the size, the border, the shadow, the title bar,
//! the background or a colour, and it does not show, hide or activate the window.
//!
//! The attribute is the window's shape only, not a state the person judges. ADR 0049 names the
//! exception: the window opens whatever became of the request, and the outcome is neither a
//! notice nor a reason to refuse the window.
//! - A window without a Win32 handle (gpui's test platform) is left alone: nothing is asked.
//! - An OS that does not know the attribute (it is supported from Windows 11 build 22000 on, so
//!   not on Windows 10) may refuse it or ignore it. Either way the window keeps the corners DWM
//!   draws for it, which on Windows 10 are square already. There is no version check: it would
//!   change nothing the person sees, and it would be a second call with a build number of its
//!   own that could be wrong.

use gpui::{App, Entity, Render, Window, WindowHandle, WindowOptions};

/// Opens a window as gpui's `App::open_window` does, and first asks DWM not to round its outer
/// corners ([`corners::square`]). `build` makes the root view as before. The window opens
/// whatever became of the request (ADR 0049); the result is gpui's.
pub(crate) fn open<V: Render + 'static>(
    cx: &mut App,
    options: WindowOptions,
    build: impl FnOnce(&mut Window, &mut App) -> Entity<V>,
) -> gpui::Result<WindowHandle<V>> {
    #[cfg(feature = "fixtures")]
    let options = WindowOptions {
        focus: options.focus && cx.try_global::<BackgroundScene>().is_none(),
        ..options
    };
    cx.open_window(options, move |window, cx| {
        // ADR 0049's named exception: the outcome is the window's shape, not a state, so it is
        // neither a notice nor a reason not to open the window.
        #[cfg(windows)]
        let _ = corners::square(window);
        build(window, cx)
    })
}

/// The developer scene runner opens its own windows without activating the desktop.
#[cfg(feature = "fixtures")]
pub struct BackgroundScene;

#[cfg(feature = "fixtures")]
impl gpui::Global for BackgroundScene {}

/// A scene can focus a control inside the window without activating the native window.
pub(crate) fn activate(window: &mut Window, _cx: &App) {
    #[cfg(feature = "fixtures")]
    if _cx.try_global::<BackgroundScene>().is_some() {
        return;
    }
    window.activate_window();
}

/// Asks Windows to flash `window`'s taskbar button until the window comes to the foreground
/// (ADR 0070 A.3, package UXR-FLOW): `FlashWindowEx` with `FLASHW_TRAY | FLASHW_TIMERNOFG`, so
/// the flash stops by itself when the person activates the window. The caption is not flashed,
/// no sound is made and no toast is shown. A window without a Win32 handle (gpui's test platform)
/// is left alone, as [`corners::square`] leaves it; elsewhere than Windows there is nothing to ask.
pub(crate) fn flash_taskbar(window: &Window) {
    #[cfg(windows)]
    flash::taskbar(window);
    #[cfg(not(windows))]
    let _ = window;
}

/// The taskbar flash of one window (Windows only).
#[cfg(windows)]
mod flash {
    use gpui::Window;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        FLASHW_TIMERNOFG, FLASHW_TRAY, FLASHWINFO, FlashWindowEx,
    };

    pub(super) fn taskbar(window: &Window) {
        let Ok(handle) = HasWindowHandle::window_handle(window) else {
            return;
        };
        let RawWindowHandle::Win32(win32) = handle.as_raw() else {
            return;
        };
        let info = FLASHWINFO {
            cbSize: size_of::<FLASHWINFO>() as u32,
            hwnd: HWND(win32.hwnd.get() as *mut core::ffi::c_void),
            dwFlags: FLASHW_TRAY | FLASHW_TIMERNOFG,
            uCount: 0,
            dwTimeout: 0,
        };
        // SAFETY: `info.hwnd` is the handle of `window`, borrowed from it for this call (`handle`
        // lives as long as the borrow of `window`), so the window exists, on the thread that
        // created it. `info` is a local that outlives the call and `cbSize` is its size; Windows
        // only reads it. The answer is the window's previous caption state, not an error: the
        // flash is a signal the person sees, so nothing reads it (ADR 0070 A.3).
        let _ = unsafe { FlashWindowEx(&raw const info) };
    }
}

/// The DWM corner preference of one window (Windows only: elsewhere there is no Win32 handle
/// and nothing to ask).
#[cfg(windows)]
pub(crate) mod corners {
    use gpui::Window;
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows::Win32::Foundation::HWND;
    use windows::Win32::Graphics::Dwm::{
        DWM_WINDOW_CORNER_PREFERENCE, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND,
        DWMWINDOWATTRIBUTE, DwmSetWindowAttribute,
    };

    /// The attribute asked for: the window's rounded-corner preference.
    pub(crate) const ATTRIBUTE: DWMWINDOWATTRIBUTE = DWMWA_WINDOW_CORNER_PREFERENCE;
    /// The value asked for: never round the window's corners.
    pub(crate) const PREFERENCE: DWM_WINDOW_CORNER_PREFERENCE = DWMWCP_DONOTROUND;
    /// The size in bytes of the value DWM reads (a 32-bit enum).
    pub(crate) const PREFERENCE_BYTES: u32 = size_of::<DWM_WINDOW_CORNER_PREFERENCE>() as u32;

    /// What became of the request for one window.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    pub(crate) enum Corners {
        /// DWM took the request.
        Asked,
        /// The window has no Win32 handle (gpui's test platform): nothing was asked.
        NoWin32Window,
        /// DWM refused the request (an OS that does not know the attribute may): the window
        /// keeps the corners DWM draws for it.
        Refused,
    }

    /// Asks DWM not to round `window`'s outer corners. A window whose handle is not a Win32
    /// handle is left alone.
    pub(crate) fn square(window: &Window) -> Corners {
        // The trait's method: gpui's own `Window::window_handle` is its `AnyWindowHandle`.
        let Ok(handle) = HasWindowHandle::window_handle(window) else {
            return Corners::NoWin32Window;
        };
        let RawWindowHandle::Win32(win32) = handle.as_raw() else {
            return Corners::NoWin32Window;
        };
        let hwnd = HWND(win32.hwnd.get() as *mut core::ffi::c_void);
        let preference = PREFERENCE;
        // SAFETY: `hwnd` is the handle of `window`, borrowed from it for this call (`handle`
        // lives as long as the borrow of `window`), so the window exists; gpui calls the root
        // view's builder on the thread that created it. `pvattribute` points to `preference`, a
        // local that outlives the call, and `cbattribute` is its size, the size DWM reads for this
        // attribute. DWM only reads the value and keeps no pointer to it.
        let asked = unsafe {
            DwmSetWindowAttribute(
                hwnd,
                ATTRIBUTE,
                (&raw const preference).cast(),
                PREFERENCE_BYTES,
            )
        };
        match asked {
            Ok(()) => Corners::Asked,
            Err(_) => Corners::Refused,
        }
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::corners::{ATTRIBUTE, Corners, PREFERENCE, PREFERENCE_BYTES, square};
    use super::open;
    use gpui::{
        AppContext, Context, IntoElement, Render, TestAppContext, Window, WindowOptions, div,
    };

    /// The values come from Microsoft's `dwmapi.h` (`DWMWA_WINDOW_CORNER_PREFERENCE = 33`,
    /// `DWMWCP_DONOTROUND = 1`, a 32-bit enum), written by hand. Catches a request for another
    /// preference (`DWMWCP_DEFAULT` 0 lets DWM round, `DWMWCP_ROUND` 2, `DWMWCP_ROUNDSMALL` 3) or
    /// another attribute (`DWMWA_BORDER_COLOR` 34 beside it), and a wrong size of the value.
    #[test]
    fn the_request_asks_dwm_never_to_round_the_corners() {
        assert_eq!(ATTRIBUTE.0, 33);
        assert_eq!(PREFERENCE.0, 1);
        assert_eq!(PREFERENCE_BYTES, 4);
    }

    struct Blank;

    impl Render for Blank {
        fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
            div()
        }
    }

    /// gpui's test platform gives a window no Win32 handle. Catches an `open` that does not open
    /// a window, or does not build its root view, when the corners were not asked for (the
    /// request's outcome made a reason to refuse), and a missing handle answered with some other
    /// handle (a null `HWND` that DWM refuses: `Refused` instead of `NoWin32Window`).
    #[gpui::test]
    fn a_window_without_a_win32_handle_opens_and_is_left_alone(cx: &mut TestAppContext) {
        let handle = cx
            .update(|cx| open(cx, WindowOptions::default(), |_, cx| cx.new(|_| Blank)))
            .unwrap_or_else(|error| panic!("the window did not open: {error}"));
        assert!(handle.root(cx).is_ok());
        let corners = handle.update(cx, |_, window, _| square(window)).unwrap();
        assert_eq!(corners, Corners::NoWin32Window);
    }
}
