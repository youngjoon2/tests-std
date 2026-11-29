//! Put an owned native surface just beyond the interactive desktop during capture.
//! Otherwise a person's pointer can highlight an arbitrary row or editor gutter.
use gpui::{AnyWindowHandle, AsyncApp, Pixels, Size};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use windows::Win32::{
    Foundation::{HWND, RECT},
    UI::WindowsAndMessaging::{
        GetSystemMetrics, GetWindowRect, SM_CXVIRTUALSCREEN, SM_XVIRTUALSCREEN, SWP_NOACTIVATE,
        SWP_NOOWNERZORDER, SWP_NOZORDER, SetWindowPos,
    },
};

pub fn size_and_place(
    window: AnyWindowHandle,
    target: Size<Pixels>,
    cx: &mut AsyncApp,
) -> super::Result<()> {
    window
        .update(cx, |_, own, cx| {
            let handle = HasWindowHandle::window_handle(own).map_err(|e| e.to_string())?;
            let RawWindowHandle::Win32(raw) = handle.as_raw() else {
                return Err("Capture requires a native Win32 window".into());
            };
            let hwnd = HWND(raw.hwnd.get() as *mut core::ffi::c_void);
            let delta = target - own.viewport_size();
            let scale = own.scale_factor();
            // SAFETY: this HWND belongs to our GPUI window on its owning thread.
            // Preserve its non-client border, stacking and activation.
            let mut rect = RECT::default();
            unsafe {
                let width = GetSystemMetrics(SM_CXVIRTUALSCREEN);
                if width <= 0 {
                    return Err("No virtual display extent for capture".into());
                }
                let right = GetSystemMetrics(SM_XVIRTUALSCREEN) + width;
                GetWindowRect(hwnd, &mut rect).map_err(|e| e.to_string())?;
                SetWindowPos(
                    hwnd,
                    None,
                    right + 32,
                    0,
                    rect.right - rect.left + (f32::from(delta.width) * scale).round() as i32,
                    rect.bottom - rect.top + (f32::from(delta.height) * scale).round() as i32,
                    SWP_NOZORDER | SWP_NOOWNERZORDER | SWP_NOACTIVATE,
                )
            }
            .map_err(|e| format!("Positioning the capture window: {e}"))?;
            own.bounds_changed(cx);
            Ok(())
        })
        .map_err(|e| e.to_string())?
}
