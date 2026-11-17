// Last-window shutdown is adapted from Apache-2.0 code in
// https://github.com/zed-industries/zed, commit
// e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/examples/on_window_close_quit.rs.
// See ../NOTICE.md and ../LICENSE-GPUI-APACHE.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

use gpui::{App, AppContext, WindowHandle};
use hbs_project::workspace::Workspace;
use hbs_shell::{Panel, PreparedLayout, Region, Registry, Shell, install_keymap};
use hbs_ui::{UiAppearance, metrics::FontSize, theme::ThemeMode};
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
) -> Result<WindowHandle<Shell>, String> {
    cx.on_window_closed(move |cx, _| {
        if cx.windows().is_empty() {
            quit(cx);
        }
    })
    .detach();

    install_keymap(cx);
    hbs_view_source::install_keymap(cx);
    // All app/view bindings belong above this final protection registration.
    hbs_ui::install_text_input_keymap(cx)?;
    let prepared = PreparedLayout::for_app(None, cx).map_err(|e| e.to_string())?;
    let mut registry = Registry::default();
    let workspace = cx.new(|_| Workspace::default());
    let menu_workspace = workspace.clone();
    registry
        .add_menu("파일 열기…", move |window, cx| {
            hbs_view_source::prompt_open(menu_workspace.clone(), window, cx)
        })
        .map_err(|e| e.to_string())?;
    registry
        .add_panel(Panel::new(
            "source",
            "원문",
            Region::Center,
            move |window, cx| hbs_view_source::create(workspace, window, cx),
        ))
        .map_err(|e| e.to_string())?;
    registry
        .add_menu("종료", |_, cx| cx.quit())
        .map_err(|e| e.to_string())?;
    cx.open_window(prepared.window_options(), move |window, cx| {
        window.set_window_title("hbstudio");
        let appearance = cx.new(|cx| {
            UiAppearance::new(
                ThemeMode::System,
                FontSize::UI_DEFAULT,
                FontSize::CONTENT_DEFAULT,
                window,
                cx,
            )
        });
        cx.new(|cx| Shell::new(registry, appearance, prepared, window, cx))
    })
    .map_err(|error| format!("failed to open the main window: {error:#}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Empty, TestAppContext, VisualTestContext, WindowOptions};

    #[allow(clippy::unwrap_used)]
    #[gpui::test]
    fn startup_protects_shell_bindings_only_while_input_is_composing(cx: &mut TestAppContext) {
        use gpui::{KeyContext, Keystroke};
        cx.update(|cx| {
            initialize(cx, |_| {}).unwrap();
        });
        cx.update(|cx| {
            let map = cx.key_bindings();
            let map = map.borrow();
            for (key, _) in hbs_shell::KEYMAP {
                let key = [Keystroke::parse(key).unwrap()];
                let normal = [
                    KeyContext::parse("Shell").unwrap(),
                    KeyContext::parse("HbsTextInput").unwrap(),
                ];
                let composing = [
                    KeyContext::parse("Shell").unwrap(),
                    KeyContext::parse("HbsTextInput composing").unwrap(),
                ];
                let (normal_actions, pending) = map.bindings_for_input(&key, &normal);
                assert_eq!(normal_actions.len(), 1);
                assert!(!pending);
                let (ime_actions, pending) = map.bindings_for_input(&key, &composing);
                assert!(
                    ime_actions.is_empty(),
                    "app initialization must install protection after {key:?}"
                );
                assert!(!pending);
            }
        });
    }

    // These expectations are test assertions; production errors remain Results.
    #[allow(clippy::expect_used)]
    #[gpui::test]
    fn opens_one_named_window_and_requests_quit_after_close(cx: &mut TestAppContext) {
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
