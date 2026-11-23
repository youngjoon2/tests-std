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
    open(&mut h, &scratch, "tests/boot.hbt", NavTarget::Start);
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
    let mut h = AppHarness::start(cx, scratch.inputs()).unwrap();
    h.settle();
    for (id, title) in COMMANDS_STAGE3 {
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
fn the_profile_picker_preserves_the_bench_and_completion_adds_both_edits_together(
    cx: &mut TestAppContext,
) {
    let scratch = ScratchApp::new("stage3-profile");
    scratch.write_stage3_project();
    let mut h = start_scenario(cx, &scratch, None);
    let relative = "tests/role.hbt";
    let initial = b"uses supply main\ntest Roles\n  mar";
    scratch.write(&scratch.project_path(relative), initial);
    let id = open(&mut h, &scratch, relative, NavTarget::Start);
    h.main_window().draw();
    assert!(
        frame(&h, id)
            .strip()
            .iter()
            .any(|item| item.text.contains("DUT 프로필을 고르지 않음"))
    );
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
        frame(&h, id).freshness().unwrap()[CheckLayer::Registry.index()],
        Freshness::Current
    );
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
