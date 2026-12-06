//! FR-UXA-54: the command panel edits the values of a keyword line with the planner's rules,
//! one value's bytes at a time (`hbs_plan.md` 18.3.1, `hbs_view_command.md` 4.1).

use gpui::{Entity, TestAppContext};
use hbs_view_command::{CommandView, FieldKind, FieldState};
use hbs_workspace::NavTarget;

use super::language;
use crate::scenario::{caret_at, line_start, line_text, open, press, start_scenario, text};
use crate::support::{AppHarness, ScratchApp};

const TEST: &str = "uses supply main\ntest Boot\n  main.on\n    within 1 s  # 창\n      expect main.voltage <= 5 V\n  repeat 3\n    wait 10 ms\n";

fn panel(h: &AppHarness) -> Entity<CommandView> {
    h.read(|a, _| a.command_view()).expect("the command panel")
}

/// The texts of the rows the panel drew.
fn rows(h: &AppHarness) -> Vec<String> {
    let panel = panel(h);
    h.cx.read(|cx| {
        panel
            .read(cx)
            .frame(cx)
            .rows
            .iter()
            .map(|row| row.label.to_string())
            .collect()
    })
}

fn set(h: &mut AppHarness, index: usize, value: &str) -> FieldState {
    let panel = panel(h);
    h.main_window()
        .update(|window, cx| panel.update(cx, |p, cx| p.set_field(index, value, window, cx)))
        .unwrap();
    h.main_window().draw();
    h.cx.read(|cx| panel.read(cx).frame(cx).fields[index].state.clone())
}

fn apply(h: &mut AppHarness, index: usize) {
    let panel = panel(h);
    h.main_window()
        .update(|window, cx| panel.update(cx, |p, cx| p.apply_field(index, window, cx)))
        .unwrap();
    h.settle();
    h.main_window().draw();
}

/// Puts the caret on the 1-based line `number` and lets the panel take its form.
fn on_line(h: &mut AppHarness, id: hbs_workspace::DocumentId, number: usize) {
    let at = line_start(&text(h, id), number) + 1;
    caret_at(h, id, at);
    h.settle();
    let mut main = h.main_window();
    // The first screen keeps the right region closed (review L12): show the command panel.
    let shell = h.read(|a, _| a.shell()).expect("the shell");
    main.update(|window, cx| {
        shell.update(cx, |s, cx| {
            s.activate_panel(hbstudio::PANEL_COMMAND, false, window, cx)
        })
    })
    .expect("the command panel opens");
    main.draw();
    let language = h.read(|a, cx| a.models().settings().read(cx).snapshot().language());
    let open = language.labels()("Open argument form", "인자 폼 열기");
    let words = Box::leak(hbs_ui::text_selector(open).into_boxed_str());
    let button = main
        .cx
        .debug_bounds(words)
        .expect("the keyword summary offers its argument form");
    main.cx
        .simulate_click(button.center(), gpui::Modifiers::none());
    main.draw();
}

/// Catches a keyword line the panel calls `명령 줄 아님`, a value written without the planner's
/// rules (no unit, a part of a nanosecond, a count past the bound, a title the parser reads
/// otherwise), and an edit that touches more than the value (FR-UXA-54): the `within` line's
/// duration becomes `2 s` and its comment stays, as one undo step; the `repeat` count and the
/// title are edited the same way; the rows and the refusals are in the window's language.
#[gpui::test]
fn the_values_of_a_keyword_line_are_edited_in_the_command_panel(cx: &mut TestAppContext) {
    for (code, header, value_form, duration, no_unit, not_whole, out_of_range) in [
        (
            "ko",
            "키워드 줄 · within",
            "값 폼",
            "시간",
            "단위가 없는 양",
            "시간이 ns의 정수배가 아님",
            "값이 선언 범위를 벗어남",
        ),
        (
            "en",
            "Keyword line · within",
            "Value form",
            "Duration",
            "Quantity has no unit",
            "Duration is not a whole number of nanoseconds",
            "Value outside the declared range",
        ),
    ] {
        let scratch = ScratchApp::new(&format!("fx-auth-values-{code}"));
        language(&scratch, code);
        let mut h = start_scenario(cx, &scratch, None);
        let file = "tests/values.hbt";
        scratch.write(&scratch.project_path(file), TEST.as_bytes());
        let id = open(&mut h, &scratch, file, NavTarget::Start);
        on_line(&mut h, id, 4);
        let fields = h.cx.read(|cx| panel(&h).read(cx).frame(cx).fields.clone());
        assert_eq!(fields.len(), 1, "{code}");
        assert!(
            matches!(fields[0].kind, FieldKind::Duration { .. }),
            "{code}"
        );
        let drawn = rows(&h);
        for row in [header, value_form, duration] {
            assert!(
                drawn.iter().any(|r| r == row),
                "{code}: no row {row}: {drawn:?}"
            );
        }
        assert_eq!(
            set(&mut h, 0, "2"),
            FieldState::Refused(no_unit.into()),
            "{code}"
        );
        assert_eq!(
            set(&mut h, 0, "1.5 ns"),
            FieldState::Refused(not_whole.into())
        );
        assert_eq!(text(&h, id).as_str(), TEST);
        assert_eq!(set(&mut h, 0, "2 s"), FieldState::Set);
        apply(&mut h, 0);
        assert_eq!(
            line_text(&text(&h, id), 4),
            "    within 2 s  # 창",
            "{code}"
        );
        assert_eq!(
            text(&h, id).as_str(),
            TEST.replace("within 1 s", "within 2 s"),
            "{code}: one value's bytes"
        );
        let documents = h.read(|a, _| a.models().documents().clone());
        documents.update(&mut h.cx, |d, cx| d.undo(id, cx)).unwrap();
        h.settle();
        assert_eq!(text(&h, id).as_str(), TEST, "{code}: one undo step");
        // The `repeat` count: an integer up to the planner's bound.
        on_line(&mut h, id, 6);
        assert_eq!(
            set(&mut h, 0, "2000000"),
            FieldState::Refused(out_of_range.into()),
            "{code}"
        );
        assert_eq!(set(&mut h, 0, "5"), FieldState::Set);
        apply(&mut h, 0);
        assert_eq!(line_text(&text(&h, id), 6), "  repeat 5");
        // The title: the text to the end of the line, read back as written.
        on_line(&mut h, id, 2);
        let kind =
            h.cx.read(|cx| panel(&h).read(cx).frame(cx).fields[0].kind.clone());
        assert_eq!(kind, FieldKind::Title);
        assert!(matches!(set(&mut h, 0, ""), FieldState::Refused(_)));
        assert_eq!(set(&mut h, 0, "부팅 확인 #1"), FieldState::Set);
        apply(&mut h, 0);
        assert_eq!(line_text(&text(&h, id), 2), "test 부팅 확인 #1");
        press(&mut h, "escape");
        drop(h);
        scratch.finish();
    }
}
