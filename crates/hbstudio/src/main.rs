// Last-window shutdown is adapted from Apache-2.0 code in
// https://github.com/zed-industries/zed, commit
// e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/examples/on_window_close_quit.rs.
// See ../NOTICE.md and ../LICENSE-GPUI-APACHE.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use gpui::{App, AppContext, Empty, WindowHandle, WindowOptions};
use std::{cell::Cell, process::ExitCode, rc::Rc};

fn main() -> ExitCode {
    let failed = Rc::new(Cell::new(false));
    let startup_failed = failed.clone();

    // The pinned platform constructor reports initialization errors by panicking:
    // Rust's panic handler writes the cause to stderr and exits unsuccessfully.
    gpui_platform::application().run(move |cx| {
        if let Err(error) = initialize(cx, |cx| cx.quit()) {
            eprintln!("hbstudio: {error}");
            startup_failed.set(true);
            cx.quit();
        }
    });

    if failed.get() {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn initialize(
    cx: &mut App,
    mut quit: impl FnMut(&mut App) + 'static,
) -> Result<WindowHandle<Empty>, String> {
    cx.on_window_closed(move |cx, _| {
        if cx.windows().is_empty() {
            quit(cx);
        }
    })
    .detach();

    cx.open_window(WindowOptions::default(), |window, cx| {
        window.set_window_title("hbstudio");
        cx.new(|_| Empty)
    })
    .map_err(|error| format!("failed to open the main window: {error:#}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{TestAppContext, VisualTestContext};

    // These expectations are test assertions; production errors remain Results.
    #[allow(clippy::expect_used)]
    #[gpui::test]
    fn opens_one_named_empty_window_and_requests_quit_after_close(cx: &mut TestAppContext) {
        let quit_requests = Rc::new(Cell::new(0));
        let observed_requests = quit_requests.clone();
        let window = cx
            .update(|cx| {
                initialize(cx, move |_| {
                    observed_requests.set(observed_requests.get() + 1);
                })
            })
            .expect("main window must open on the test platform");

        assert_eq!(cx.windows(), vec![window.into()]);
        assert_eq!(
            VisualTestContext::from_window(window.into(), cx).window_title(),
            Some("hbstudio".to_owned())
        );
        assert_eq!(quit_requests.get(), 0);

        window
            .update(cx, |_, window, _| window.remove_window())
            .expect("the main window must still be open");
        cx.run_until_parked();

        assert!(cx.windows().is_empty());
        assert_eq!(quit_requests.get(), 1);
    }

    // These expectations are test assertions; production errors remain Results.
    #[allow(clippy::expect_used)]
    #[gpui::test]
    fn closing_a_window_keeps_the_app_running_while_another_is_open(cx: &mut TestAppContext) {
        let quit_requests = Rc::new(Cell::new(0));
        let observed_requests = quit_requests.clone();
        let first = cx
            .update(|cx| {
                initialize(cx, move |_| {
                    observed_requests.set(observed_requests.get() + 1);
                })
            })
            .expect("main window must open on the test platform");
        let second = cx
            .update(|cx| cx.open_window(WindowOptions::default(), |_, cx| cx.new(|_| Empty)))
            .expect("second test window must open");

        first
            .update(cx, |_, window, _| window.remove_window())
            .expect("first test window must still be open");
        cx.run_until_parked();
        assert_eq!(cx.windows(), vec![second.into()]);
        assert_eq!(quit_requests.get(), 0);

        second
            .update(cx, |_, window, _| window.remove_window())
            .expect("second test window must still be open");
        cx.run_until_parked();
        assert!(cx.windows().is_empty());
        assert_eq!(quit_requests.get(), 1);
    }
}
