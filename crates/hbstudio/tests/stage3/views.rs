//! The palette, subviews and real model services of assembly part 3.
use crate::scenario::{
    caret, caret_at, focus_view, frame, line_id, line_start, menu_labels, open, press, run_title,
    shell, start_scenario, text, view,
};
use crate::support::{AppHarness, ScratchApp};
use gpui::{Focusable, TestAppContext};
use hbs_shell::{Region, ShellError};
use hbs_workspace::{CheckLayer, Freshness, NavTarget, Target};
use hbstudio::{
    COMMAND_PICK_DUT, COMMAND_VIEW_SOURCE, COMMAND_VIEW_STEPS, COMMANDS_STAGE3, PANEL_PROBLEMS,
};

fn run_id(h: &mut AppHarness, id: &str) -> Result<(), ShellError> {
    let shell = shell(h);
    h.main_window()
        .update(|window, cx| shell.update(cx, |shell, cx| shell.run_command(id, window, cx)))
}
fn shown(h: &mut AppHarness) -> Option<String> {
    h.main_window().draw();
    h.cx.read(|cx| {
        shell(h)
            .read(cx)
            .frame()
            .subview
            .as_ref()
            .map(|sub| sub.subview.as_str().to_owned())
    })
}
fn refused(h: &mut AppHarness, id: &str, reason: &str) {
    assert!(
        matches!(run_id(h,id),Err(ShellError::Unavailable{reason:why,..}) if why.as_str()==reason),
        "{id}"
    );
}

#[gpui::test]
fn the_palette_switches_views_and_the_card_returns_a_line_without_taking_focus(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("stage3-subviews");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = start_scenario(cx, &scratch, None);
    let file = "tests/steps.hbt";
    scratch.write(
        &scratch.project_path(file),
        b"test Steps\n  step First\n    wait 1 s\n  step Second\n    wait 2 s\n",
    );
    let id = open(&mut h, &scratch, file, NavTarget::Start);
    let source = text(&h, id);
    let first = line_id(&source, 2);
    let second = line_id(&source, 4);
    let (steps, diagram) = h.read(|assembly, _| {
        let tab = assembly.tab_of(id).unwrap();
        (
            assembly.steps_view(&tab).unwrap(),
            assembly.diagram_view(&tab).unwrap(),
        )
    });
    assert_eq!(shown(&mut h).as_deref(), Some("source"));
    caret_at(&mut h, id, line_start(&source, 2) + 2);
    run_title(&mut h, "보기: 다이어그램");
    assert_eq!(shown(&mut h).as_deref(), Some("diagram"));
    assert_eq!(
        h.cx.read(|cx| diagram.read(cx).frame(cx).highlighted),
        Some(first)
    );
    run_title(&mut h, "보기: 단계");
    assert_eq!(shown(&mut h).as_deref(), Some("steps"));
    assert_eq!(
        h.cx.read(|cx| steps.read(cx).frame(cx).highlighted),
        Some(first)
    );
    let (steps_focus, source_focus) =
        h.cx.read(|cx| (steps.focus_handle(cx), view(&h, id).focus_handle(cx)));
    h.main_window()
        .update(|window, cx| steps.update(cx, |steps, cx| steps.select_line(second, window, cx)))
        .unwrap();
    h.main_window().draw();
    assert!(h.main_window().is_focused(&steps_focus));
    assert!(!h.main_window().is_focused(&source_focus));
    run_title(&mut h, "보기: 원문");
    assert_eq!(shown(&mut h).as_deref(), Some("source"));
    assert_eq!(frame(&h, id).followed_line(), Some(second));
    assert_eq!(caret(&h, id), line_start(&source, 4));
    let profile = "duts/example.dut.toml";
    scratch.write(&scratch.project_path(profile), b"schema=1\n");
    open(&mut h, &scratch, profile, NavTarget::Start);
    assert_eq!(shown(&mut h).as_deref(), Some("hbstudio.view.form"));
    run_title(&mut h, "보기: 원문");
    assert_eq!(shown(&mut h).as_deref(), Some("source"));
    refused(&mut h, COMMAND_VIEW_STEPS, "이 탭에 해당 보기가 없음");
    scratch.write(&scratch.project_path("readme.md"), b"example");
    open(&mut h, &scratch, "readme.md", NavTarget::Start);
    assert_eq!(shown(&mut h), None);
    refused(&mut h, COMMAND_VIEW_SOURCE, "탭에 하위 보기가 없음");
    drop(h);
    scratch.finish();
}

#[gpui::test]
fn the_problems_key_reveals_and_focuses_the_bottom_panel(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("stage3-problems-key");
    let mut h = start_scenario(cx, &scratch, None);
    let document = open(&mut h, &scratch, "tests/boot.hbt", NavTarget::Start);
    let shell_view = shell(&h);
    h.main_window()
        .update(|window, cx| {
            shell_view.update(cx, |s, cx| {
                s.activate_panel(hbstudio::PANEL_COMMAND, false, window, cx)
            })
        })
        .unwrap();
    h.main_window().draw();
    assert!(h.cx.read(|cx| {
        shell_view.read(cx).frame().active_panels[Region::Right.index()].as_deref()
            == Some(hbstudio::PANEL_COMMAND)
    }));
    let command = h.read(|a, cx| a.command_view().unwrap().focus_handle(cx));
    focus_view(&mut h, document);
    press(&mut h, "ctrl-alt-right");
    for _ in 0..8 {
        if h.main_window().is_focused(&command) {
            break;
        }
        press(&mut h, "tab");
    }
    assert!(h.main_window().is_focused(&command));
    let handle = h.read(|assembly, cx| assembly.problems_view().unwrap().focus_handle(cx));
    press(&mut h, "ctrl-shift-m");
    h.main_window().draw();
    let panel =
        h.cx.read(|cx| shell(&h).read(cx).frame().active_panels[Region::Bottom.index()].clone());
    assert_eq!(panel.as_deref(), Some(PANEL_PROBLEMS));
    assert!(h.main_window().is_focused(&handle));
    drop(h);
    scratch.finish();
}

#[gpui::test]
fn all_registered_part_three_commands_show_the_missing_pack_input(
    cx: &mut TestAppContext,
    with_packs: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("stage3-availability");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = AppHarness::start(cx, scratch.inputs()).unwrap();
    h.settle();
    for (id, title) in COMMANDS_STAGE3 {
        let title = title.korean;
        let picker = crate::scenario::palette_query(&mut h, title);
        let rows = h.cx.read(|cx| picker.read(cx).frame().rows);
        assert_eq!(rows.len(), 1, "{title}");
        assert!(rows[0].disabled, "{title}");
        press(&mut h, "escape");
        refused(&mut h, id, "팩 자리를 받지 않음");
    }
    assert!(h.read(|a, _| a.command_view().is_none() && a.problems_view().is_none()));
    drop(h);
    scratch.write_stage3_project();
    let mut h = AppHarness::start(with_packs, scratch.inputs_with_packs()).unwrap();
    h.settle();
    refused(&mut h, COMMAND_PICK_DUT, hbstudio::UNAVAILABLE_NO_FOLDER);
    drop(h);
    scratch.finish();
}

#[gpui::test]
fn a_pending_command_reissues_one_form_after_the_selected_analysis_is_published(
    cx: &mut TestAppContext,
) {
    use hbs_view_command::{CommandTarget, DerivedState};
    use hbs_workspace::AnalysisEvent;
    use std::{cell::RefCell, rc::Rc, sync::Arc};
    let scratch = ScratchApp::new("stage3-command-pending");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    scratch.write_stage3_project();
    let mut h = start_scenario(cx, &scratch, None);
    let relative = "tests/pending.hbt";
    scratch.write(
        &scratch.project_path(relative),
        b"uses example.marker marker\ntest Pending\n  marker.mark\n  marker.mark\n",
    );
    let id = open(&mut h, &scratch, relative, NavTarget::Start);
    let source = text(&h, id);
    let line = line_id(&source, 4);
    let (command, analysis, context) = h.read(|a, _| {
        (
            a.command_view().unwrap(),
            a.models().analysis().unwrap().clone(),
            a.models().context().clone(),
        )
    });
    caret_at(&mut h, id, line_start(&source, 3) + 2);
    h.settle();
    let first = h.cx.read(|cx| command.read(cx).frame(cx));
    assert!(
        matches!(first.target,CommandTarget::Command{line:at,resolved:true,..} if at==line_id(&source,3))
    );
    let answers = Rc::new(RefCell::new(Vec::new()));
    let sink = answers.clone();
    let subscription = h.cx.update(|cx| {
        cx.subscribe(&analysis, move |_, event: &AnalysisEvent, _| {
            if let AnalysisEvent::Form(answer) = event {
                sink.borrow_mut().push((answer.request, answer.line));
            }
        })
    });
    let missing: Arc<std::path::Path> = scratch.project_path("duts/missing.dut.toml").into();
    h.cx.update(|cx| context.update(cx, |ctx, cx| ctx.set(Some(missing.clone()), None, None, cx)));
    caret_at(&mut h, id, line_start(&source, 4) + 2);
    let pending = h.cx.read(|cx| command.read(cx).frame(cx));
    assert_eq!(
        pending.target,
        CommandTarget::Pending { document: id, line }
    );
    assert_eq!(pending.state, DerivedState::Searching);
    assert_eq!(pending.request, None);
    assert!(pending.help.is_none() && pending.fields.is_empty());
    assert!(answers.borrow().is_empty());
    let shell = shell(&h);
    h.main_window()
        .update(|w, cx| shell.update(cx, |s, cx| s.run_command("hbstudio.scenario.author", w, cx)))
        .unwrap();
    assert!(
        crate::start::notices(&h)
            .iter()
            .any(|(_, line)| line == "찾는 중")
    );
    h.settle();
    let ready = h.cx.read(|cx| command.read(cx).frame(cx));
    assert!(matches!(ready.target,CommandTarget::Command{line:at,resolved:true,..} if at==line));
    assert_eq!(ready.state, DerivedState::Current);
    // The reason names the missing file (FR-UXA-44).
    assert_eq!(
        ready.layer.as_deref().map(|layer| layer.to_owned()),
        Some(format!(
            "DUT 프로필과 벤치: 쓸 수 없음(DUT 프로필을 읽지 못함 · {} · 운영체제 원문: 지정된 파일을 찾을 수 없습니다. (os error 2))",
            missing.display()
        ))
    );
    assert_ne!(ready.request, first.request);
    assert_eq!(
        answers.borrow().as_slice(),
        &[(ready.request.unwrap(), line)]
    );
    h.main_window().draw();
    assert_eq!(answers.borrow().len(), 1);
    let settings = h.read(|a, _| a.models().settings().clone());
    h.cx.update(|cx| {
        settings.update(cx, |model, cx| {
            model
                .set(
                    hbs_workspace::SettingKey::Language,
                    hbs_workspace::SettingValue::Language(hbs_workspace::Language::English),
                    cx,
                )
                .unwrap()
        })
    });
    h.settle();
    assert!(
        crate::start::notices(&h)
            .iter()
            .any(|(_, line)| line == "Searching")
    );
    drop(subscription);
    scratch.finish();
}

#[gpui::test]
fn the_profile_picker_preserves_the_bench_and_completion_adds_both_edits_together(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("stage3-profile");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    scratch.write_stage3_project();
    let mut h = start_scenario(cx, &scratch, None);
    let relative = "tests/role.hbt";
    let initial = b"uses supply main\ntest Roles\n  mar";
    scratch.write(&scratch.project_path(relative), initial);
    let id = open(&mut h, &scratch, relative, NavTarget::Start);
    h.main_window().draw();
    assert!(frame(&h, id).strip().iter().any(|item| matches!(
        item.kind,
        hbs_view_source::StripKind::Unavailable(CheckLayer::Bench)
    ) && item.text.as_ref()
        == "DUT 프로필과 벤치: 쓸 수 없음(DUT 프로필을 고르지 않음)"));
    let bench: std::sync::Arc<std::path::Path> =
        scratch.project_path("benches/example.bench.toml").into();
    let context = h.read(|assembly, _| assembly.models().context().clone());
    h.cx.update(|cx| context.update(cx, |ctx, cx| ctx.set(None, Some(bench.clone()), None, cx)));
    run_title(&mut h, "작업공간: DUT 프로필 고르기");
    h.main_window().draw();
    assert!(h.cx.read(|cx| shell(&h).read(cx).finder().is_some()));
    press(&mut h, "enter");
    h.settle();
    let chosen = h.cx.read(|cx| context.read(cx).snapshot());
    assert_eq!(
        chosen.dut.as_deref(),
        Some(scratch.project_path("duts/ecu_a.dut.toml").as_path())
    );
    assert_eq!(chosen.bench, Some(bench));
    assert_eq!(chosen.target, Some(Target::Simulation));
    let parsed = crate::scenario::analysis(&h, id).unwrap();
    assert_eq!(
        parsed.layers[CheckLayer::Bench.index()],
        hbs_workspace::LayerState::Done
    );
    assert_eq!(
        frame(&h, id).freshness().unwrap()[CheckLayer::Bench.index()],
        Freshness::Current
    );
    h.main_window().draw();
    assert!(!frame(&h, id).strip().iter().any(|item| matches!(
        item.kind,
        hbs_view_source::StripKind::Unavailable(CheckLayer::Bench)
            | hbs_view_source::StripKind::Stale(CheckLayer::Bench)
    )
        || item.text.starts_with("DUT 프로필과 벤치: 쓸 수 없음")));
    focus_view(&mut h, id);
    caret_at(&mut h, id, initial.len());
    run_title(&mut h, "보기: 다이어그램");
    h.main_window().draw();
    run_title(&mut h, "편집기: 완성 보이기");
    h.main_window().draw();
    assert_eq!(shown(&mut h).as_deref(), Some("source"));
    assert_eq!(menu_labels(&h, id), ["marker"]);
    let focus = h.cx.read(|cx| view(&h, id).focus_handle(cx));
    assert!(h.main_window().is_focused(&focus));
    press(&mut h, "enter");
    h.settle();
    press(&mut h, "ctrl-s");
    h.settle();
    assert_eq!(
        scratch.read(&scratch.project_path(relative)).unwrap(),
        b"uses supply main\nuses example.marker marker\ntest Roles\n  marker"
    );
    press(&mut h, "ctrl-z");
    h.settle();
    assert_eq!(text(&h, id).as_bytes(), initial);
    caret_at(&mut h, id, initial.len());
    let explorer = h.read(|assembly, cx| assembly.explorer().unwrap().focus_handle(cx));
    h.main_window().focus(&explorer);
    run_title(&mut h, "편집기: 완성 보이기");
    h.main_window().draw();
    assert!(h.main_window().is_focused(&focus));
    assert_eq!(menu_labels(&h, id), ["marker"]);
    drop(h);
    scratch.finish();
}

#[gpui::test]
fn a_confirm_from_the_previous_profile_list_keeps_the_new_selection_and_names_the_stale_list(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("stage3-profile-generation");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    scratch.write_stage3_project();
    let mut h = start_scenario(cx, &scratch, None);
    run_title(&mut h, "작업공간: DUT 프로필 고르기");
    h.main_window().draw();
    let shell = shell(&h);
    let project = h.read(|a, _| a.models().project().clone());
    let before = h.read(|a, cx| a.models().context().read(cx).snapshot().dut.clone());
    let finder = hbs_shell::FinderId::new(COMMAND_PICK_DUT).unwrap();
    h.cx.update(|cx| {
        project
            .update(cx, |project, cx| project.rescan(cx))
            .unwrap();
        shell.update(cx, |_, cx| {
            cx.emit(hbs_shell::FinderEvent::Confirmed {
                finder,
                item: "duts/ecu_a.dut.toml".into(),
            })
        });
    });
    h.settle();
    assert_eq!(
        h.read(|a, cx| a.models().context().read(cx).snapshot().dut.clone()),
        before
    );
    assert!(
        crate::start::notices(&h)
            .iter()
            .any(|(level, reason)| *level == hbstudio::NoticeLevel::Warning
                && reason == "쓸 수 없음(파일 목록이 바뀜)")
    );
    drop(h);
    scratch.finish();
}
