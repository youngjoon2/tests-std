// Last-window shutdown is adapted from Apache-2.0 code in
// https://github.com/zed-industries/zed, commit
// e8bc16acee5ae1937600d571d441c4b5d7b0d288,
// crates/gpui/examples/on_window_close_quit.rs.
// See ../NOTICE.md and ../LICENSE-GPUI-APACHE.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod close;

use gpui::{App, AppContext, Entity, SharedString, Subscription, WindowHandle};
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
    quit: impl FnMut(&mut App) + 'static,
) -> Result<WindowHandle<Shell>, String> {
    let workspace = cx.new(|_| Workspace::default());
    initialize_workspace(cx, workspace, quit).map(|(window, _)| window)
}

fn initialize_workspace(
    cx: &mut App,
    workspace: Entity<Workspace>,
    mut quit: impl FnMut(&mut App) + 'static,
) -> Result<(WindowHandle<Shell>, Entity<close::CloseGuard>), String> {
    cx.on_window_closed(move |cx, _| {
        if cx.windows().is_empty() {
            quit(cx);
        }
    })
    .detach();

    install_keymap(cx);
    hbs_view_source::install_keymap(cx);
    hbs_view_explorer::install_keymap(cx);
    hbs_view_slot::install_keymap(cx);
    // All app/view bindings belong above this final protection registration.
    hbs_ui::install_text_input_keymap(cx)?;
    let prepared = PreparedLayout::for_app(None, cx).map_err(|e| e.to_string())?;
    let close = cx.new(|_| close::CloseGuard::new(workspace.clone()));
    let close_handle = close.clone();
    let mut registry = Registry::default();
    let menu_workspace = workspace.clone();
    let folder_workspace = workspace.clone();
    let explorer_workspace = workspace.clone();
    let title_workspace = workspace.clone();
    registry
        .add_menu("폴더 열기…", move |window, cx| {
            let workspace = folder_workspace.clone();
            // The menu dispatch is already updating Shell. Enter it again only
            // after that callback returns, then show the shared picker.
            window.defer(cx, move |window, cx| {
                if let Some(Some(shell)) = window.root::<Shell>() {
                    shell.update(cx, |shell, cx| {
                        shell.set_open(Region::Left, true, window, cx)
                    });
                }
                hbs_view_explorer::prompt_open(workspace, window, cx);
            });
        })
        .map_err(|e| e.to_string())?;
    registry
        .add_panel(Panel::new(
            "explorer",
            "탐색",
            Region::Left,
            move |window, cx| hbs_view_explorer::create(explorer_workspace, window, cx),
        ))
        .map_err(|e| e.to_string())?;
    registry
        .add_menu("파일 열기…", move |window, cx| {
            hbs_view_source::prompt_open(menu_workspace.clone(), window, cx)
        })
        .map_err(|e| e.to_string())?;
    let source_close = close.clone();
    registry
        .add_panel(Panel::new(
            "source",
            "원문",
            Region::Center,
            move |window, cx| {
                let source = hbs_view_source::create(workspace, window, cx);
                source_close.update(cx, |guard, _| guard.set_source(source.clone()));
                source
            },
        ))
        .map_err(|e| e.to_string())?;
    registry
        .add_panel(Panel::new("slot", "슬롯", Region::Center, {
            let workspace = title_workspace.clone();
            move |window, cx| {
                let appearance = cx.new(|cx| UiAppearance::defaults(window, cx));
                hbs_view_slot::create(workspace, appearance, window, cx)
            }
        }))
        .map_err(|e| e.to_string())?;
    let menu_close = close.clone();
    registry
        .add_menu("종료", move |window, cx| {
            if menu_close.update(cx, |guard, cx| guard.request(window, cx)) {
                window.remove_window();
            }
        })
        .map_err(|e| e.to_string())?;
    cx.open_window(prepared.window_options(), move |window, cx| {
        window.set_window_title("hbstudio");
        close.update(cx, |guard, cx| guard.attach(window, cx));
        window.on_window_should_close(cx, move |window, cx| {
            close.update(cx, |guard, cx| guard.request(window, cx))
        });
        let appearance = cx.new(|cx| {
            UiAppearance::new(
                ThemeMode::System,
                FontSize::UI_DEFAULT,
                FontSize::CONTENT_DEFAULT,
                window,
                cx,
            )
        });
        let shell = cx.new(|cx| Shell::new(registry, appearance, prepared, window, cx));
        let title_shell = shell.downgrade();
        connect_title(&title_workspace, cx, move |folder, file, cx| {
            let _ = title_shell.update(cx, |shell, cx| shell.set_title(folder, file, cx));
        })
        .detach();
        shell
    })
    .map(|window| (window, close_handle))
    .map_err(|error| format!("failed to open the main window: {error:#}"))
}

/// Connect prepared model names to the shell setter, only on model changes.
fn connect_title(
    workspace: &Entity<Workspace>,
    cx: &mut App,
    mut set_title: impl FnMut(Option<SharedString>, Option<SharedString>, &mut App) + 'static,
) -> Subscription {
    cx.observe(workspace, move |workspace, cx| {
        let workspace = workspace.read(cx);
        let name = |path: &std::path::Path| -> SharedString {
            path.file_name()
                .unwrap_or(path.as_os_str())
                .to_string_lossy()
                .into_owned()
                .into()
        };
        let folder = workspace.project().map(|p| name(p.read(cx).root()));
        let file = workspace
            .visible()
            .map(|d| name(d.read(cx).snapshot().disk.path()));
        set_title(folder, file, cx);
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Empty, TestAppContext, VisualTestContext, WindowOptions};

    #[allow(clippy::unwrap_used)]
    #[gpui::test]
    fn explorer_menu_reopens_left_and_bindings_are_installed_before_ime_protection(
        cx: &mut TestAppContext,
    ) {
        use gpui::{KeyContext, Keystroke};
        let window = cx.update(|cx| initialize(cx, |_| {}).unwrap());
        window
            .update(cx, |s, w, cx| s.set_open(Region::Left, false, w, cx))
            .unwrap();
        let visual = &mut VisualTestContext::from_window(window.into(), cx);
        visual.run_until_parked();
        visual.simulate_keystrokes("ctrl-alt-m home enter");
        visual.run_until_parked();
        assert!(cx.read(|cx| window.read(cx).unwrap().state().regions[0].open));
        cx.simulate_path_prompt_response(|options| {
            assert!(options.directories && !options.files && !options.multiple);
            None
        });
        cx.run_until_parked();
        cx.update(|cx| {
            let map = cx.key_bindings();
            let map = map.borrow();
            for (key, context) in hbs_view_explorer::KEYMAP {
                assert!(!hbs_shell::RESERVED_KEYS.contains(key));
                assert!(
                    !hbs_shell::KEYMAP
                        .iter()
                        .any(|(reserved, _)| reserved == key)
                );
                let key = [Keystroke::parse(key).unwrap()];
                let normal = [KeyContext::parse(context).unwrap()];
                assert!(!map.bindings_for_input(&key, &normal).0.is_empty());
                let composing = [
                    KeyContext::parse(context).unwrap(),
                    KeyContext::parse("HbsTextInput composing").unwrap(),
                ];
                assert!(map.bindings_for_input(&key, &composing).0.is_empty());
            }
        });
    }

    #[allow(clippy::unwrap_used)]
    #[gpui::test]
    fn title_connector_tracks_folder_file_switch_and_closed_document(cx: &mut TestAppContext) {
        use std::{
            cell::RefCell,
            fs,
            path::Path,
            time::{SystemTime, UNIX_EPOCH},
        };
        let target = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../target")
            .canonicalize()
            .unwrap();
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = (0..)
            .find_map(|i| {
                let path = target.join(format!("t065-title-{nonce}-{i}"));
                match fs::create_dir(&path) {
                    Ok(()) => Some(path),
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => None,
                    Err(e) => panic!("fixture: {e}"),
                }
            })
            .unwrap();
        fs::write(root.join("가짜 하나.csv"), hbs_project::fixtures::PLAIN_TC).unwrap();
        fs::write(root.join("가짜 둘.csv"), hbs_project::fixtures::PLAIN_TC).unwrap();
        let names = Rc::new(RefCell::new(Vec::new()));
        let record = names.clone();
        let workspace = cx.update(|cx| {
            let workspace = cx.new(|_| Workspace::default());
            connect_title(&workspace, cx, move |folder, file, _| {
                record.borrow_mut().push((folder, file))
            })
            .detach();
            workspace
        });
        workspace
            .update(cx, |w, cx| w.prepare_folder(root.clone(), cx))
            .detach();
        cx.run_until_parked();
        assert_eq!(
            names.borrow().last().unwrap().0.as_deref(),
            root.file_name().unwrap().to_str()
        );
        assert!(names.borrow().last().unwrap().1.is_none());
        for name in ["가짜 하나.csv", "가짜 둘.csv"] {
            workspace
                .update(cx, |w, cx| w.open_path(root.join(name), cx))
                .detach();
            cx.run_until_parked();
            assert_eq!(names.borrow().last().unwrap().1.as_deref(), Some(name));
        }
        let (project, doc) = workspace.read_with(cx, |w, _| {
            (w.project().unwrap().clone(), w.visible().unwrap().clone())
        });
        project.update(cx, |p, cx| p.close(&doc, cx));
        cx.run_until_parked();
        assert!(names.borrow().last().unwrap().1.is_none());
        workspace.update(cx, |w, cx| w.set_project(None, cx));
        cx.run_until_parked();
        assert_eq!(names.borrow().last().unwrap(), &(None, None));
        fs::remove_dir_all(root).unwrap();
    }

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
