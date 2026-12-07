//! Package UXR-RUN (contract change UXR-C2, ADR 0071 groups A, D, G) through the assembly: the
//! direct start and its refusals (ACC-7.30, ACC-7.31), the debug keys that open no plan replay
//! (ACC-7.32), the results after a run (ACC-7.36) and the editor toolbar's facts in the status
//! bar (ACC-7.38). No device is opened: a bench target is chosen in the workspace without a
//! connection, and only the cases of `sim` run the real engine on a simulation.
use crate::{
    scenario as editor,
    support::{AppHarness, ScratchApp},
};
use gpui::{Entity, TestAppContext};
use hbs_view_run::{ReplayFrame, RunPanel};
use hbs_workspace::{DocumentId, NavTarget, Target};
use hbstudio::{AppInputs, NextAction, fixtures::part4 as hand};

pub(crate) mod fix2;
mod keys;
mod run2;
mod sim;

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

/// Chooses the example's DUT profile `ecu_a` from the palette, as a person does.
fn choose_dut(h: &mut AppHarness) {
    editor::run_title(h, "작업공간: DUT 프로필 고르기");
    h.main_window().draw();
    let shell = editor::shell(h);
    let picker = h.cx.read(|cx| {
        shell
            .read(cx)
            .finder()
            .unwrap_or_else(|| panic!("DUT picker did not open"))
    });
    crate::start::type_query(&mut h.main_window(), &picker, "ecu_a.dut.toml");
    editor::press(h, "enter");
    h.settle();
    assert!(dut(h).is_some(), "the DUT profile was chosen");
}

/// The workspace's DUT profile.
fn dut(h: &AppHarness) -> Option<std::sync::Arc<std::path::Path>> {
    h.read(|a, cx| a.models().context().read(cx).snapshot().dut.clone())
}

/// The workspace's target becomes `target`, as the status bar's choice makes it (with no bench
/// connected: no device is opened here).
fn set_target(h: &mut AppHarness, target: Target) {
    let context = h.read(|a, _| a.models().context().clone());
    h.cx.update(|cx| {
        context.update(cx, |c, cx| {
            let now = c.snapshot();
            c.set(now.dut.clone(), now.bench.clone(), Some(target), cx)
        })
    });
    h.settle();
}

/// One key, and everything it set off.
fn press(h: &mut AppHarness, key: &str) {
    editor::press(h, key);
    h.main_window().draw();
    h.settle();
}

fn panel(h: &AppHarness) -> Entity<RunPanel> {
    h.read(|a, _| a.run_panel().unwrap_or_else(|| panic!("no run panel")))
}

fn replay(h: &AppHarness) -> Option<ReplayFrame> {
    let panel = panel(h);
    h.cx.read(|cx| panel.read(cx).replay())
}

/// Whether a run started: the runs model has a current run.
fn started(h: &AppHarness) -> bool {
    h.read(|a, cx| {
        a.models()
            .runs()
            .is_some_and(|runs| runs.read(cx).snapshot().current.is_some())
    })
}

/// The notices of the log, oldest first, with their next actions.
fn notices(h: &AppHarness) -> Vec<(String, Option<NextAction>)> {
    h.read(|a, _| {
        a.notices()
            .notices()
            .map(|(notice, _)| (notice.text.to_string(), notice.action().cloned()))
            .collect()
    })
}

/// The newest notice.
fn newest(h: &AppHarness) -> (String, Option<NextAction>) {
    notices(h)
        .pop()
        .unwrap_or_else(|| panic!("no notice was given"))
}

/// The run panel's head entry [실행] (`debug` false) or [디버그] pressed, and its reason now.
fn entry(h: &mut AppHarness, debug: bool) {
    let panel = panel(h);
    h.cx.update(|cx| {
        panel.update(cx, |_, cx| cx.emit(hbs_view_run::StartEntry { debug }));
    });
    h.main_window().draw();
    h.settle();
}

fn entry_reason(h: &AppHarness, debug: bool) -> Option<String> {
    let panel = panel(h);
    h.cx.read(|cx| {
        panel
            .read(cx)
            .start_entry_reason(debug, hbs_ui::UiLanguage::Korean)
            .map(|reason| reason.to_string())
    })
}

/// The run settings window, open, with its debug choice; `None` when it is not open.
fn settings_debug(h: &AppHarness) -> Option<bool> {
    let view = h.read(|a, _| a.run_settings())?;
    Some(h.cx.read(|cx| view.read(cx).frame().debug))
}

/// Closes the run settings as their Escape does.
fn close_settings(h: &mut AppHarness) {
    press(h, "escape");
    assert_eq!(settings_debug(h), None, "Escape closed the run settings");
}

/// The open boot file, focused.
fn boot(h: &mut AppHarness, scratch: &ScratchApp) -> DocumentId {
    let doc = editor::open(h, scratch, hand::TEST_PATH, NavTarget::Start);
    editor::focus_view(h, doc);
    doc
}

/// ACC-7.30 and ACC-7.31, the refusals and the windows (no run starts here). A project of one
/// DUT profile: F5, Ctrl+F5 and the head's [디버그] and [실행] start nothing while no profile is
/// chosen, say `쓸 수 없음(DUT 프로필을 고르지 않음)` under their command's title with the next
/// action that opens the profile finder, and pick nothing (PRD-6). With a profile and a bench
/// target, every entry opens the run settings with the debug choice of the entry and nothing
/// starts (the window's [시작] is off without a connected, armed bench). With unsaved edits
/// on a simulation, every entry opens the run settings, whose confirmation is [저장하고 실행],
/// and the document stays unsaved. Catches a single profile picked in silence, an entry that
/// starts a bench run or saves without the person, and entries that judge apart.
#[gpui::test]
fn a_direct_start_picks_no_profile_and_opens_the_settings_for_a_bench_or_unsaved_input(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("uxr-run-refusals");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    std::fs::remove_file(scratch.project_path("duts/ecu_b.dut.toml"))
        .unwrap_or_else(|e| panic!("one profile left: {e}"));
    let mut h = launch(cx, &scratch, inputs);
    let doc = boot(&mut h, &scratch);
    h.main_window().draw();
    let no_profile = "쓸 수 없음(DUT 프로필을 고르지 않음)";
    for (key, title) in [
        ("f5", "디버그: 디버그 시작"),
        ("ctrl-f5", "실행: 디버그 없이 실행"),
    ] {
        press(&mut h, key);
        assert_eq!(
            newest(&h),
            (
                format!("{title}: {no_profile}"),
                Some(NextAction::PickDutProfile)
            ),
            "{key}"
        );
    }
    for debug in [true, false] {
        assert_eq!(entry_reason(&h, debug).as_deref(), Some(no_profile));
        entry(&mut h, debug);
    }
    assert_eq!(
        newest(&h),
        (
            format!("실행: 디버그 없이 실행: {no_profile}"),
            Some(NextAction::PickDutProfile)
        )
    );
    assert_eq!(dut(&h), None, "a single profile is not picked");
    assert!(!started(&h));
    assert_eq!(settings_debug(&h), None);

    // A bench target: the run settings, never a start.
    choose_dut(&mut h);
    set_target(&mut h, Target::Bench);
    editor::focus_view(&mut h, doc);
    for (key, debug) in [("f5", true), ("ctrl-f5", false)] {
        press(&mut h, key);
        assert_eq!(settings_debug(&h), Some(debug), "{key}");
        let view = h.read(|a, _| a.run_settings()).unwrap();
        let confirm = h.cx.read(|cx| view.read(cx).frame().confirm);
        // The window's [시작] is off with the reason it gives today: no bench connected
        // (fix round 2, F5).
        assert_eq!(
            confirm,
            Some(hbs_view_run::ConfirmState::Unavailable(
                "벤치 연결 없음".into()
            )),
            "{key}"
        );
        assert!(!started(&h), "{key}");
        close_settings(&mut h);
        editor::focus_view(&mut h, doc);
    }
    for debug in [true, false] {
        assert_eq!(entry_reason(&h, debug), None);
        entry(&mut h, debug);
        assert_eq!(settings_debug(&h), Some(debug));
        assert!(!started(&h));
        close_settings(&mut h);
    }

    // Unsaved edits on a simulation: the run settings with [저장하고 실행]; nothing is saved.
    set_target(&mut h, Target::Simulation);
    let text = editor::text(&h, doc);
    editor::focus_view(&mut h, doc);
    editor::caret_at(&mut h, doc, editor::line_end(&text, 1));
    editor::type_scalars(&mut h, " ");
    h.settle();
    assert!(editor::snapshot(&h, doc).dirty);
    for (key, debug) in [("ctrl-f5", false), ("f5", true)] {
        editor::focus_view(&mut h, doc);
        press(&mut h, key);
        assert_eq!(settings_debug(&h), Some(debug), "{key}");
        let view = h.read(|a, _| a.run_settings()).unwrap();
        let confirm = h.cx.read(|cx| view.read(cx).frame().confirm);
        assert_eq!(
            confirm,
            Some(hbs_view_run::ConfirmState::SaveAndRun),
            "{key}"
        );
        assert!(editor::snapshot(&h, doc).dirty, "{key}: not saved");
        assert!(!started(&h), "{key}");
        close_settings(&mut h);
    }
    drop(h);
    scratch.finish();
}

/// ACC-7.32. With no run, no record walk and no replay, F10, F11, Shift+F11 and F6 on a test
/// file open no plan replay and each says `쓸 수 없음(현재 디버그 위치에서 할 수 없는 동작)` under
/// its command's title; pressed again, the same notice is not kept twice. `디버그: 계획 재생`
/// opens the replay at the plan's first place and F10 then walks it. Catches a debug key that
/// still opens a replay, a key that says nothing, and a log filled by one key held down.
#[gpui::test]
fn the_debug_keys_open_no_replay_and_the_replay_command_does(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("uxr-run-replay");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    let mut h = launch(cx, &scratch, inputs);
    choose_dut(&mut h);
    let doc = boot(&mut h, &scratch);
    let refused = "쓸 수 없음(현재 디버그 위치에서 할 수 없는 동작)";
    for (key, title) in [
        ("f10", "디버그: Step Over"),
        ("f11", "디버그: Step In"),
        ("shift-f11", "디버그: Step Out"),
        ("f6", "디버그: 일시 정지"),
    ] {
        editor::focus_view(&mut h, doc);
        press(&mut h, key);
        assert_eq!(replay(&h), None, "{key}");
        assert!(!started(&h), "{key}");
        assert_eq!(newest(&h).0, format!("{title}: {refused}"), "{key}");
    }
    let kept = notices(&h).len();
    press(&mut h, "f6");
    assert_eq!(
        notices(&h).len(),
        kept,
        "the same unseen notice is not kept twice"
    );
    crate::fx_replay::open_replay(&mut h);
    let frame = replay(&h).unwrap_or_else(|| panic!("the command opened no replay"));
    assert_eq!(frame.step.map(|s| s.line), Some(8));
    editor::focus_view(&mut h, doc);
    press(&mut h, "f10");
    let frame = replay(&h).unwrap_or_else(|| panic!("no replay"));
    assert_eq!(frame.step.map(|s| s.line), Some(9));
    assert!(!started(&h));
    drop(h);
    scratch.finish();
}

/// The run panel's More menu drawn open: whether its entry `label` is off with `reason` (its
/// note), and whether the entry is there at all. The menu is closed again.
fn more_menu(h: &mut AppHarness, entries: &[(&str, &str)]) -> Vec<(bool, bool)> {
    let shell = editor::shell(h);
    let mut main = h.main_window();
    main.update(|w, cx| {
        shell.update(cx, |s, cx| {
            s.activate_panel(hbstudio::PANEL_RUN, false, w, cx)
        })
    })
    .unwrap_or_else(|e| panic!("showing the run panel: {e:?}"));
    main.draw();
    let trigger = main
        .cx
        .debug_bounds("shell-panel-menu-hbstudio.panel.run")
        .unwrap_or_else(|| panic!("no More menu of the run panel"));
    main.cx
        .simulate_click(trigger.center(), gpui::Modifiers::none());
    main.draw();
    let popup = main.cx.debug_bounds("menu-popup").expect("the More menu");
    let seen = entries
        .iter()
        .map(|(label, reason)| {
            let note = Box::leak(format!("menu-note:{label}:{reason}").into_boxed_str());
            let shown = Box::leak(hbs_ui::text_selector(label).into_boxed_str());
            (
                main.cx
                    .debug_bounds(note)
                    .is_some_and(|at| popup.contains(&at.center())),
                main.cx
                    .debug_bounds(shown)
                    .is_some_and(|at| popup.contains(&at.center())),
            )
        })
        .collect();
    main.key("escape");
    drop(main);
    h.settle();
    seen
}

/// Fix round 1, F1 (`ux.md` 1: the menus use the command's availability and reason): the run
/// panel's More menu holds `디버그 없이 실행` and `디버그 시작`, the head's direct start entries a
/// narrow head hides first. While no DUT profile is chosen both are off with the reason their
/// head buttons, keys and palette rows give, `쓸 수 없음(DUT 프로필을 고르지 않음)`; once a
/// profile and the simulation target are chosen on a test tab, neither is off. Catches entries
/// left on without a reason, entries off with another reason than the buttons', and entries off
/// when they can run.
#[gpui::test]
fn the_more_menus_start_entries_are_off_with_the_buttons_reason(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("uxr-run-more");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let inputs = crate::support::engine::install(&scratch);
    let mut h = launch(cx, &scratch, inputs);
    boot(&mut h, &scratch);
    h.main_window().draw();
    let no_profile = "쓸 수 없음(DUT 프로필을 고르지 않음)";
    for debug in [true, false] {
        assert_eq!(entry_reason(&h, debug).as_deref(), Some(no_profile));
    }
    let entries = [
        ("디버그 없이 실행", no_profile),
        ("디버그 시작", no_profile),
    ];
    assert_eq!(more_menu(&mut h, &entries), [(true, true), (true, true)]);
    choose_dut(&mut h);
    set_target(&mut h, Target::Simulation);
    boot(&mut h, &scratch);
    h.main_window().draw();
    for debug in [true, false] {
        assert_eq!(entry_reason(&h, debug), None);
    }
    assert_eq!(more_menu(&mut h, &entries), [(false, true), (false, true)]);
    assert!(!started(&h), "opening the menu starts nothing");
    drop(h);
    scratch.finish();
}
