//! Package UXR-FIN2 through the assembly: the run panel's head drawn while the shell is in its
//! own update (goal 1), the tab switcher and the close of the other tabs (goal 2, ADR 0071
//! decision 5, `ux.md` 2.1.1) and the code share of contract tidy UXR-C3 (goal 5). No device is
//! opened: a bench target is chosen in the workspace without a connection.
use crate::{
    scenario as editor,
    support::{AppHarness, ScratchApp, WindowDriver},
};
use gpui::{AppContext as _, Entity, TestAppContext};
use hbs_view_run::RunPanel;
use hbs_workspace::NavTarget;
use hbstudio::{AppInputs, fixtures::part4 as hand};

mod engine;

/// The assembly over `inputs` with the scratch project open.
fn launch(cx: &mut TestAppContext, scratch: &ScratchApp, inputs: AppInputs) -> AppHarness {
    cx.executor().allow_parking();
    let mut h = AppHarness::start(cx, inputs)
        .unwrap_or_else(|error| panic!("starting assembly: {error:?}"));
    h.settle();
    h.update(|a, cx| a.open_folder(scratch.project_root(), cx))
        .unwrap_or_else(|error| panic!("opening scratch project: {error:?}"));
    h.settle();
    h
}

fn panel(h: &AppHarness) -> Entity<RunPanel> {
    h.read(|a, _| a.run_panel().unwrap_or_else(|| panic!("no run panel")))
}

/// A window of its own that holds one view: the run panel's head, drawn apart from the shell.
struct Holder(gpui::AnyView);

impl gpui::Render for Holder {
    fn render(
        &mut self,
        _: &mut gpui::Window,
        _: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        self.0.clone()
    }
}

/// Goal 1 (the panic `cannot read hbs_shell::Shell while it is already being updated`): the run
/// panel's head is drawn while the shell is in its own update. A window opened inside the
/// shell's update draws its first frame at once (gpui's `open_window`), and that window holds
/// the head: the order is the same every run. The head draws its [실행] off with the reason the
/// host judged, and the reason follows a change the shell sees (a test file opened) without
/// the head asking anyone while it draws. Catches a head that reads the shell, or any entity
/// through the host's judgment, while it draws (the panic), and a judgment given once and never
/// again.
#[gpui::test]
fn the_run_head_draws_while_the_shell_is_in_its_update(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("uxr-fin2-reentry");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    let mut h = launch(cx, &scratch, inputs);
    h.main_window().draw();
    let panel = panel(&h);
    let shell = editor::shell(&h);
    let handle = h.cx.update(|cx| {
        shell.update(cx, |_, cx| {
            let head = panel.update(cx, |panel, cx| panel.header_tools(cx));
            cx.open_window(gpui::WindowOptions::default(), move |_, cx| {
                cx.new(|_| Holder(head))
            })
        })
    });
    let handle = handle.unwrap_or_else(|error| panic!("the head's window: {error}"));
    let mut head = WindowDriver::new(handle.into(), &h.cx);
    head.draw();
    let off = |reason: &str| format!("run-start-direct-unavailable:쓸 수 없음({reason})");
    let not_test = off("테스트 파일이 아님");
    assert!(
        head.cx
            .debug_bounds(Box::leak(not_test.into_boxed_str()))
            .is_some()
    );

    // A test file becomes the active tab: the shell changed, and the head says the next reason.
    let doc = editor::open(&mut h, &scratch, hand::TEST_PATH, NavTarget::Start);
    editor::focus_view(&mut h, doc);
    h.settle();
    let mut head = WindowDriver::new(handle.into(), &h.cx);
    head.draw();
    let no_profile = off("DUT 프로필을 고르지 않음");
    assert!(
        head.cx
            .debug_bounds(Box::leak(no_profile.into_boxed_str()))
            .is_some()
    );
    // The same frame again inside the shell's update: nothing reads the shell while it draws.
    head.update(|window, cx| shell.update(cx, |_, cx| window.draw(cx).clear(cx)));
    head.update(|window, _| window.remove_window());
    drop(head);
    drop(h);
    scratch.finish();
}

/// `Ctrl` pressed (`true`) or let go in the main window, as the platform reports it.
fn ctrl(h: &mut AppHarness, held: bool) {
    let modifiers = if held {
        gpui::Modifiers::control()
    } else {
        gpui::Modifiers::none()
    };
    let mut main = h.main_window();
    main.cx.simulate_event(gpui::ModifiersChangedEvent {
        modifiers,
        capslock: Default::default(),
    });
    main.draw();
    drop(main);
    h.settle();
}

fn tab_titles(h: &AppHarness) -> Vec<String> {
    let shell = editor::shell(h);
    h.cx.read(|cx| {
        shell
            .read(cx)
            .tabs()
            .iter()
            .map(|tab| tab.title.to_string())
            .collect()
    })
}

fn active_title(h: &AppHarness) -> Option<String> {
    let shell = editor::shell(h);
    h.cx.read(|cx| {
        let shell = shell.read(cx);
        let active = shell.active_tab()?;
        shell
            .tabs()
            .iter()
            .find(|tab| tab.id == active)
            .map(|tab| tab.title.to_string())
    })
}

/// Goal 2 through the app (ADR 0071 decision 5, `ux.md` 2.1.1, 7.1 「물결 2의 기본 묶음」): the
/// three commands are registered, so the Help key list names them with no `아직 없음` and their
/// keys run. `Ctrl+Tab` held and let go goes to the file active before; `Ctrl+Shift+Alt+T` with
/// an unsaved test file among the others asks once, and `모두 저장` writes it to the disk and
/// closes it and the saved one, leaving the active file. Catches a key that runs nothing, a key
/// list that still says a command is missing, and a close of the other tabs that drops an
/// unsaved edit or closes a tab before its save.
#[gpui::test]
fn the_tab_keys_run_and_save_all_writes_before_it_closes(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("uxr-fin2-tabs");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    let mut h = launch(cx, &scratch, inputs);
    let rows = h.read(|a, _| a.key_list_rows());
    for row in &rows {
        assert!(
            !row.title[1].contains("아직 없음") && !row.title[0].contains("not available yet"),
            "{:?}",
            row.title
        );
    }
    for (keys, title) in [
        ("Ctrl+Tab", "탭: 탭 전환기"),
        ("Ctrl+Shift+Tab", "탭: 탭 전환기(거꾸로)"),
        ("Ctrl+Shift+Alt+T", "탭: 다른 탭 닫기"),
    ] {
        assert!(
            rows.iter()
                .any(|row| row.keys.as_ref() == keys && row.title[1].as_ref() == title),
            "{keys} {title}"
        );
    }

    let boot = editor::open(&mut h, &scratch, hand::TEST_PATH, NavTarget::Start);
    let text = editor::text(&h, boot);
    editor::focus_view(&mut h, boot);
    editor::caret_at(&mut h, boot, editor::line_end(&text, 1));
    editor::type_scalars(&mut h, " ");
    h.settle();
    assert!(editor::snapshot(&h, boot).dirty);
    let profile = editor::open(&mut h, &scratch, hand::DUT_PATH, NavTarget::Start);
    let other = editor::open(&mut h, &scratch, "duts/ecu_b.dut.toml", NavTarget::Start);
    let _ = other;
    // Opened last, its view has the focus.
    h.main_window().draw();
    assert_eq!(active_title(&h).as_deref(), Some("ecu_b.dut.toml"));

    ctrl(&mut h, true);
    editor::press(&mut h, "ctrl-tab");
    h.main_window().draw();
    let shell = editor::shell(&h);
    assert_eq!(
        h.cx.read(|cx| shell.read(cx).overlay()),
        Some(hbs_shell::ShellOverlay::TabSwitcher)
    );
    ctrl(&mut h, false);
    assert_eq!(h.cx.read(|cx| shell.read(cx).overlay()), None);
    assert_eq!(active_title(&h).as_deref(), Some("ecu_a.dut.toml"));
    let _ = profile;

    editor::press(&mut h, "ctrl-shift-alt-t");
    h.main_window().draw();
    assert_eq!(
        h.cx.read(|cx| shell.read(cx).overlay()),
        Some(hbs_shell::ShellOverlay::CloseOthersConfirm)
    );
    assert_eq!(tab_titles(&h).len(), 3, "nothing closes before the answer");
    // `모두 저장`: the confirmation opens on `취소`, two answers to its left.
    editor::press(&mut h, "left");
    editor::press(&mut h, "left");
    editor::press(&mut h, "enter");
    h.settle();
    h.main_window().draw();
    h.settle();
    assert_eq!(tab_titles(&h), ["ecu_a.dut.toml"]);
    let written = scratch
        .read(&scratch.project_path(hand::TEST_PATH))
        .unwrap_or_else(|| panic!("the test file is on the disk"));
    let first = written.split(|b| *b == b'\n').next().unwrap_or_default();
    assert!(first.ends_with(b" "), "the typed space was written");
    drop(h);
    scratch.finish();
}
