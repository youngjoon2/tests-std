//! Package FX-ASK2 (fix round 1, item 2): the command panel edits the text of an `ask` and an
//! `operator` line with the keyword value form (`hbs_plan.md` 18.3.1, `hbs_view_command.md`
//! 4.1), one token's bytes at a time, without typing the line.

use gpui::{Entity, TestAppContext};
use hbs_view_command::{CommandView, FieldKind, FieldState};
use hbs_workspace::NavTarget;

use crate::scenario::{caret_at, line_start, line_text, open, press, start_scenario, text};
use crate::support::{AppHarness, ScratchApp};

const TEST: &str =
    "uses supply main\ntest Person\n  ask \"LED on?\"  # 눈으로\n  operator \"Press reset\"\n";

fn language(scratch: &ScratchApp, code: &str) {
    scratch.write(
        &scratch.settings_file(),
        format!("language = '{code}'\n").as_bytes(),
    );
}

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

/// Catches a person line the panel calls `명령 줄 아님` or shows without its text field, a
/// field named by its internal name instead of the window's language, a text value written
/// without its quotes, and an edit that touches more than the value: the question of the `ask`
/// becomes `"Fan on?"` and its comment stays, as one undo step; the instruction of the
/// `operator` is edited the same way.
#[gpui::test]
fn the_text_of_a_person_line_is_edited_in_the_command_panel(cx: &mut TestAppContext) {
    for (code, ask, operator, question, instruction, not_text) in [
        (
            "ko",
            "키워드 줄 · ask",
            "키워드 줄 · operator",
            "질문",
            "지시",
            "선언된 타입의 값이 아님",
        ),
        (
            "en",
            "Keyword line · ask",
            "Keyword line · operator",
            "Question",
            "Instruction",
            "Value does not match the declared type",
        ),
    ] {
        let scratch = ScratchApp::new(&format!("fx-ask2-values-{code}"));
        language(&scratch, code);
        let mut h = start_scenario(cx, &scratch, None);
        let file = "tests/person.hbt";
        scratch.write(&scratch.project_path(file), TEST.as_bytes());
        let id = open(&mut h, &scratch, file, NavTarget::Start);
        on_line(&mut h, id, 3);
        let fields = h.cx.read(|cx| panel(&h).read(cx).frame(cx).fields.clone());
        assert_eq!(fields.len(), 1, "{code}");
        assert!(
            matches!(
                &fields[0].kind,
                FieldKind::Typed {
                    value_type: hbs_schema::ValueType::Text,
                    ..
                }
            ),
            "{code}: {:?}",
            fields[0].kind
        );
        assert_eq!(&*fields[0].text, "\"LED on?\"", "{code}");
        let drawn = rows(&h);
        for row in [ask, question] {
            assert!(
                drawn.iter().any(|r| r == row),
                "{code}: no row {row}: {drawn:?}"
            );
        }
        // A word is no text value: the line would not read a question.
        assert_eq!(
            set(&mut h, 0, "Fan"),
            FieldState::Refused(not_text.into()),
            "{code}"
        );
        assert_eq!(text(&h, id).as_str(), TEST);
        assert_eq!(set(&mut h, 0, "\"Fan on?\""), FieldState::Set, "{code}");
        apply(&mut h, 0);
        assert_eq!(
            line_text(&text(&h, id), 3),
            "  ask \"Fan on?\"  # 눈으로",
            "{code}"
        );
        assert_eq!(
            text(&h, id).as_str(),
            TEST.replace("\"LED on?\"", "\"Fan on?\""),
            "{code}: one value's bytes"
        );
        let documents = h.read(|a, _| a.models().documents().clone());
        documents.update(&mut h.cx, |d, cx| d.undo(id, cx)).unwrap();
        h.settle();
        assert_eq!(text(&h, id).as_str(), TEST, "{code}: one undo step");
        // The instruction of the `operator`.
        on_line(&mut h, id, 4);
        let drawn = rows(&h);
        for row in [operator, instruction] {
            assert!(
                drawn.iter().any(|r| r == row),
                "{code}: no row {row}: {drawn:?}"
            );
        }
        assert_eq!(set(&mut h, 0, "\"Hold reset\""), FieldState::Set, "{code}");
        apply(&mut h, 0);
        assert_eq!(
            line_text(&text(&h, id), 4),
            "  operator \"Hold reset\"",
            "{code}"
        );
        press(&mut h, "escape");
        drop(h);
        scratch.finish();
    }
}
