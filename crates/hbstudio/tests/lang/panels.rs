//! The panels and subviews of S7-LANG3 through the assembly (ACC-7.5): the outline panel's
//! state line, the problems panel's title and the layer and severity words of its rows, and the
//! diagram's timeline marks, each drawn in English and in Korean and following a change.

use gpui::TestAppContext;
use hbs_workspace::{Language, NavTarget};

use super::{assert_painted, set_language};
use hbs_view_source::OutlineState;

use crate::scenario::{OUTLINE_PANEL, caret_at, open, outline_frame, shell, start_scenario};
use crate::support::{AppHarness, ScratchApp};

/// Runs the registered command `id` in the main window and lets it settle.
fn run(h: &mut AppHarness, id: &str) {
    let shell = shell(h);
    h.main_window()
        .update(|window, cx| shell.update(cx, |shell, cx| shell.run_command(id, window, cx)))
        .unwrap();
    h.settle();
}

/// Catches the outline panel's state line drawn in Korean only (S7-LANG2's manual found it so)
/// or keeping the old language after a change: with no document, `No open document`, and with a
/// document that has nothing to outline, `No outline`.
#[gpui::test]
fn the_outline_state_line_is_drawn_in_the_window_language(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("lang-outline");
    let mut h = start_scenario(cx, &scratch, Some(OUTLINE_PANEL));
    let none = [["No open document"], ["열린 문서 없음"]];
    for (index, (language, _)) in super::LANGUAGES.into_iter().enumerate() {
        set_language(&mut h, language);
        let mut main = h.main_window();
        main.draw();
        assert_painted(&mut main, &none[index], &none[1 - index]);
    }
    scratch.write(
        &scratch.project_path("tests/empty.hbt"),
        b"hbt 1\n# nothing to outline\n",
    );
    let id = open(&mut h, &scratch, "tests/empty.hbt", NavTarget::Start);
    // The outline follows the shared selection: the caret moved to the document's second line.
    caret_at(&mut h, id, "hbt 1\n".len());
    h.settle();
    let frame = outline_frame(&h);
    assert_eq!(
        (frame.state, frame.document),
        (OutlineState::Empty, Some(id)),
        "{:?}",
        frame.message
    );
    let empty = [["No outline"], ["개요 없음"]];
    for (index, (language, _)) in super::LANGUAGES.into_iter().enumerate().rev() {
        set_language(&mut h, language);
        let mut main = h.main_window();
        main.draw();
        assert_painted(&mut main, &empty[index], &empty[1 - index]);
    }
    drop(h);
    scratch.finish();
}

/// The problems panel's text layer row in one language, in its order: the layer's name and the
/// first severity word, the other three severity words (the declared pairs of `ux.md` 3) after
/// their counts, and the freshness word.
const TEXT_LAYER: [[&str; 5]; 2] = [
    [
        "Text: Problem ",
        ", Warning ",
        ", Unresolved ",
        ", Hint ",
        " · Current",
    ],
    [
        "텍스트: 문제 ",
        ", 경고 ",
        ", 풀리지 않음 ",
        ", 힌트 ",
        " · 현재",
    ],
];

/// Whether `row` is the text layer row in the words of `words`.
fn text_layer(row: &str, words: [&str; 5]) -> bool {
    row.starts_with(words[0])
        && row.ends_with(words[4])
        && words[1..4].iter().all(|word| row.contains(word))
}

/// Catches the problems panel's labels (its title, the layer names and the severity words of
/// `labels.rs`) drawn in Korean only, or a panel that keeps the old language after a change.
#[gpui::test]
fn the_problems_panel_labels_are_drawn_in_the_window_language(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("lang-problems");
    let mut h = start_scenario(cx, &scratch, None);
    scratch.write(
        &scratch.project_path("tests/clean.hbt"),
        b"test Clean\n  wait 1 s\n",
    );
    open(&mut h, &scratch, "tests/clean.hbt", NavTarget::Start);
    let shell_view = shell(&h);
    h.main_window()
        .update(|window, cx| {
            shell_view.update(cx, |s, cx| {
                s.activate_panel(hbstudio::PANEL_PROBLEMS, false, window, cx)
            })
        })
        .unwrap();
    h.settle();
    let problems = h.read(|assembly, _| assembly.problems_view()).unwrap();
    let titles = [["Open documents"], ["열린 문서"]];
    let layers = [
        ["Registry: ", "DUT profile and bench: "],
        ["레지스트리: ", "DUT 프로필과 벤치: "],
    ];
    for (index, (language, _)) in super::LANGUAGES.into_iter().enumerate() {
        set_language(&mut h, language);
        let mut main = h.main_window();
        main.draw();
        assert_painted(&mut main, &titles[index], &titles[1 - index]);
        let rows: Vec<String> = h.cx.read(|cx| {
            problems
                .read(cx)
                .frame(cx)
                .painted
                .iter()
                .filter_map(|row| row.label.as_ref().map(|label| label.to_string()))
                .collect()
        });
        assert!(
            rows.iter().any(|row| text_layer(row, TEXT_LAYER[index])),
            "{language:?}: {rows:?}"
        );
        assert!(
            !rows
                .iter()
                .any(|row| text_layer(row, TEXT_LAYER[1 - index])),
            "{language:?}: {rows:?}"
        );
        for prefix in layers[index] {
            assert!(
                rows.iter().any(|row| row.starts_with(prefix)),
                "{language:?} {prefix}: {rows:?}"
            );
        }
    }
    drop(h);
    scratch.finish();
}

/// The wait mark of `wait 1 s` in the diagram's timeline, in one language: the mark's target
/// (`ux.md` 6), the plan's position and clock words and the anchor (`ux.md` 3).
const WAIT_MARK: [&str; 2] = [
    "Wait · Plan · Relative · Anchor End of previous line · Length 1 s",
    "대기 · 계획 · 상대 · 기준 앞 줄 끝 · 길이 1 s",
];

/// Catches a timeline mark of the diagram drawn in Korean only (`timeline.rs`'s table), or a
/// timeline that keeps the old language after a change while it is shown.
#[gpui::test]
fn the_diagram_timeline_is_drawn_in_the_window_language(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("lang-diagram");
    let mut h = start_scenario(cx, &scratch, None);
    scratch.write(
        &scratch.project_path("tests/wait.hbt"),
        b"test Wait\n  wait 1 s\n",
    );
    let doc = open(&mut h, &scratch, "tests/wait.hbt", NavTarget::Start);
    run(&mut h, hbstudio::COMMAND_VIEW_DIAGRAM);
    let (view, wait_line) = h.read(|a, cx| {
        let snapshot = a.models().documents().read(cx).snapshot(doc).unwrap();
        (
            a.diagram_view(&a.tab_of(doc).unwrap()).unwrap(),
            crate::scenario::line_id(&snapshot.text, 2),
        )
    });
    let short = ["Wait · 1 s", "대기 · 1 s"];
    for language in [Language::Korean, Language::English, Language::Korean] {
        let index = usize::from(language == Language::Korean);
        set_language(&mut h, language);
        let mut main = h.main_window();
        main.draw();
        main.update(|window, cx| view.update(cx, |v, cx| v.select_line(wait_line, window, cx)))
            .unwrap();
        main.draw();
        assert_painted(
            &mut main,
            &[short[index], WAIT_MARK[index]],
            &[short[1 - index], WAIT_MARK[1 - index]],
        );
    }
    drop(h);
    scratch.finish();
}
