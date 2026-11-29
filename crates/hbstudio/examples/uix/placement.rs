//! Put an owned native surface just beyond the interactive desktop during capture.
//! Otherwise a person's pointer can highlight an arbitrary row or editor gutter.
use gpui::{AnyWindowHandle, AsyncApp};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::{
    Foundation::HWND,
    UI::WindowsAndMessaging::{
        GetSystemMetrics, SM_CXVIRTUALSCREEN, SM_XVIRTUALSCREEN, SWP_NOACTIVATE, SWP_NOOWNERZORDER,
        SWP_NOSIZE, SWP_NOZORDER, SetWindowPos,
    },
};

pub fn outside_pointer_area(window: AnyWindowHandle, cx: &mut AsyncApp) -> super::Result<()> {
    window
        .update(cx, |_, own, cx| {
            let handle = HasWindowHandle::window_handle(own).map_err(|e| e.to_string())?;
            let RawWindowHandle::Win32(raw) = handle.as_raw() else {
                return Err("Capture requires a native Win32 window".into());
            };
            let hwnd = HWND(raw.hwnd.get() as *mut core::ffi::c_void);
            // SAFETY: the borrowed HWND belongs to this GPUI window on its owning thread.
            // The two metrics are screen geometry. Keep its size, activation and stacking.
            unsafe {
                let width = GetSystemMetrics(SM_CXVIRTUALSCREEN);
                if width <= 0 {
                    return Err("No virtual display extent for capture".into());
                }
                let right = GetSystemMetrics(SM_XVIRTUALSCREEN) + width;
                SetWindowPos(
                    hwnd,
                    None,
                    right + 32,
                    0,
                    0,
                    0,
                    SWP_NOSIZE | SWP_NOZORDER | SWP_NOOWNERZORDER | SWP_NOACTIVATE,
                )
            }
            .map_err(|e| format!("Positioning the capture window: {e}"))?;
            // A move without resizing does not always refresh GPUI's cached client coordinates.
            own.bounds_changed(cx);
            Ok(())
        })
        .map_err(|e| e.to_string())?
}
