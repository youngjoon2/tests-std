//! The places of a source tab: the subview buttons, the find bar, the tab strip and the
//! editor's menu and mark strip, in both languages and across a change of language.

use std::sync::Arc;

use gpui::{EntityInputHandler, TestAppContext};
use hbs_ui::editor::{EditorMenu, MenuItem, MenuPurpose};
use hbs_ui::icons::Icon;
use hbs_view_source::fixtures::widget::editor_of;
use hbs_workspace::{AnalysisEvent, DocumentId, Language, NavTarget};

use super::{assert_painted, hover, painted, set_language};
use crate::scenario::{caret_at, focus_view, open, press, start_scenario, view};
use crate::support::{AppHarness, ScratchApp};

/// Runs the registered command `id` in the main window and lets it settle.
fn run(h: &mut AppHarness, id: &str) {
    let shell = crate::scenario::shell(h);
    h.main_window()
        .update(|window, cx| shell.update(cx, |shell, cx| shell.run_command(id, window, cx)))
        .unwrap();
    h.settle();
}

/// Catches a subview button drawn in Korean only (`원문`, `단계`, `다이어그램`, `설정 항목`) or
/// one that does not follow a change of language while its tab is open.
#[gpui::test]
fn the_subview_buttons_are_drawn_in_the_window_language(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("lang-subviews");
    scratch.write_stage3_project();
    let mut h = start_scenario(cx, &scratch, None);
    scratch.write(
        &scratch.project_path("tests/lang.hbt"),
        b"test Boot\n  wait 1 s\n",
    );
    open(&mut h, &scratch, "tests/lang.hbt", NavTarget::Start);
    let script = [["Steps", "Diagram"], ["단계", "다이어그램"]];
    for (index, (language, _)) in super::LANGUAGES.into_iter().enumerate() {
        set_language(&mut h, language);
        let mut main = h.main_window();
        main.draw();
        // `.hbt` and `CSV` are names, the same in both languages.
        assert_painted(&mut main, &[".hbt", "CSV"], &[]);
        assert_painted(&mut main, &script[index], &script[1 - index]);
    }
    open(&mut h, &scratch, "duts/ecu_a.dut.toml", NavTarget::Start);
    let form = [["Source text", "Settings fields"], ["원문", "설정 항목"]];
    for (index, (language, _)) in super::LANGUAGES.into_iter().enumerate().rev() {
        set_language(&mut h, language);
        let mut main = h.main_window();
        main.draw();
        assert_painted(&mut main, &form[index], &form[1 - index]);
    }
    drop(h);
    scratch.finish();
}

/// The find bar's fixed words in one language: the two placeholders, the case button, the two
/// replace buttons and the reason of a disabled replace with an empty query.
const BAR: [[&str; 5]; 2] = [
    [
        "Find",
        "Replace",
        "Match case",
        "Replace all",
        "Unavailable (no search text)",
    ],
    [
        "찾기",
        "바꾸기",
        "대소문자 구분",
        "모두 바꾸기",
        "쓸 수 없음(검색어 없음)",
    ],
];

/// The tooltips of the previous, next and close buttons of the bar.
const BAR_TOOLTIPS: [[&str; 3]; 2] = [
    ["Previous match", "Next match", "Close"],
    ["이전 일치", "다음 일치", "닫기"],
];

/// The bar's status and replace reason while searching and after a search without a match.
const SEARCH: [[&str; 4]; 2] = [
    [
        "Searching",
        "Unavailable (searching)",
        "No matches",
        "Unavailable (no matches)",
    ],
    [
        "찾는 중",
        "쓸 수 없음(찾는 중)",
        "일치 없음",
        "쓸 수 없음(일치 없음)",
    ],
];

/// Puts `query` in place of the find bar's query in the view of `id` and paints one frame
/// without running pending work: the search runs on the background executor.
fn type_query(h: &mut AppHarness, id: DocumentId, query: &str) {
    let source = view(h, id);
    let input =
        h.cx.read(|cx| editor_of(source.read(cx)).read(cx).find_inputs()[0].clone());
    let len =
        h.cx.read(|cx| input.read(cx).value().encode_utf16().count());
    let mut main = h.main_window();
    main.update(|window, cx| {
        input.update(cx, |input, cx| {
            input.replace_text_in_range(Some(0..len), query, window, cx)
        })
    });
    main.draw_now();
}

/// Catches a word of the find bar drawn in Korean only, a tooltip of its buttons in Korean
/// only, and an open bar or an open tooltip that keeps the old language after a change.
#[gpui::test]
fn the_find_bar_is_drawn_in_the_window_language_and_follows_a_change(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("lang-find-bar");
    let mut h = start_scenario(cx, &scratch, None);
    scratch.write(
        &scratch.project_path("tests/find.hbt"),
        b"test Boot\n  wait 1 s\n",
    );
    let id = open(&mut h, &scratch, "tests/find.hbt", NavTarget::Start);
    focus_view(&mut h, id);
    run(&mut h, hbstudio::COMMAND_EDITOR_REPLACE);
    // The bar opens with the word at the caret as its query: an empty query shows the
    // placeholder and the reason of a disabled replace.
    type_query(&mut h, id, "");
    let mut main = h.main_window();
    main.draw();
    assert_painted(&mut main, &BAR[0], &BAR[1]);
    for (selector, tooltip) in [
        "editor-find-previous",
        "editor-find-next",
        "editor-find-close",
    ]
    .into_iter()
    .zip(BAR_TOOLTIPS[0])
    {
        hover(&mut main, selector);
        assert!(painted(&mut main, tooltip), "{tooltip}");
    }
    // The close tooltip is open: the change reaches it, the bar and its fields without the
    // pointer moving or the bar being opened again.
    drop(main);
    set_language(&mut h, Language::Korean);
    let mut main = h.main_window();
    main.draw();
    assert_painted(&mut main, &BAR[1], &BAR[0]);
    assert_painted(&mut main, &[BAR_TOOLTIPS[1][2]], &[BAR_TOOLTIPS[0][2]]);
    for (selector, tooltip) in ["editor-find-previous", "editor-find-next"]
        .into_iter()
        .zip(BAR_TOOLTIPS[1])
    {
        hover(&mut main, selector);
        assert!(painted(&mut main, tooltip), "{tooltip}");
    }
    drop(main);
    // The search's words in both languages; the query is the user's and stays as typed.
    for (index, (language, _)) in super::LANGUAGES.into_iter().enumerate() {
        set_language(&mut h, language);
        type_query(&mut h, id, &format!("zz{index}q"));
        let mut main = h.main_window();
        assert_painted(&mut main, &SEARCH[index][..2], &SEARCH[1 - index][..2]);
        main.draw();
        assert_painted(&mut main, &SEARCH[index][2..], &SEARCH[1 - index][2..]);
    }
    drop(h);
    scratch.finish();
}

/// Catches a tooltip of the tab strip (a tab's close mark, the two paging controls and the
/// line of a dirty tab beside them) drawn in Korean only, and an open tooltip that keeps the
/// old language after a change.
#[gpui::test]
fn the_tab_strip_tooltips_are_in_the_window_language_and_follow_a_change(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("lang-tab-strip");
    let mut h = start_scenario(cx, &scratch, None);
    let names: Vec<String> = (0..16).map(|i| format!("tests/strip{i:02}.hbt")).collect();
    let mut ids = Vec::new();
    for name in &names {
        scratch.write(&scratch.project_path(name), b"test Boot\n  wait 1 s\n");
        ids.push(open(&mut h, &scratch, name, NavTarget::Start));
    }
    // The first tab gets an unsaved edit: it lies before the visible page.
    let documents = h.read(|assembly, _| assembly.models().documents().clone());
    let revision = documents.read_with(&h.cx, |d, _| d.snapshot(ids[0]).unwrap().revision);
    documents
        .update(&mut h.cx, |d, cx| {
            d.edit(
                ids[0],
                revision,
                &[hbs_text::Patch {
                    range: hbs_text::ByteRange { start: 0, end: 0 },
                    text: "# note\n".into(),
                }],
                hbs_workspace::EditMerge::NewStep,
                cx,
            )
        })
        .unwrap();
    h.settle();
    let words = [
        ["Previous tab\nUnsaved", "Close"],
        ["이전 탭\n저장 안 됨", "닫기"],
    ];
    let last = "strip15.hbt";
    let mut main = h.main_window();
    main.draw();
    // The bottom region's strip has paging controls too: the center's previous control is
    // the one with the dirty mark.
    hover(&mut main, "tabs-previous-dirty");
    assert_painted(&mut main, &[words[0][0]], &[words[1][0]]);
    drop(main);
    // The paging tooltip is open: it follows the change without the pointer moving.
    set_language(&mut h, Language::Korean);
    let mut main = h.main_window();
    main.draw();
    assert_painted(&mut main, &[words[1][0]], &[words[0][0]]);
    let tab: &'static str = Box::leak(format!("tab:{last}").into_boxed_str());
    let close: &'static str = Box::leak(format!("tab-close:{last}").into_boxed_str());
    hover(&mut main, tab);
    hover(&mut main, close);
    assert_painted(&mut main, &[words[1][1]], &[words[0][1]]);
    drop(main);
    set_language(&mut h, Language::English);
    let mut main = h.main_window();
    main.draw();
    assert_painted(&mut main, &[words[0][1]], &[words[1][1]]);
    drop(main);
    drop(h);
    scratch.finish();
}

/// Publishes the analysis of `id` again with its first finding given a message of six
/// lines: the mark strip shows four of them and the count of the other two. Returns where the
/// finding starts.
fn publish_long_message(h: &mut AppHarness, id: DocumentId) -> usize {
    let service = h.read(|assembly, _| assembly.models().analysis().unwrap().clone());
    let published = h.cx.read(|cx| service.read(cx).snapshot(id)).unwrap();
    assert!(!published.findings.is_empty(), "the text has no finding");
    let mut replacement = (*published).clone();
    let findings = Arc::make_mut(&mut replacement.findings);
    findings[0]
        .diagnostic
        .reword(hbs_schema::language::LocalizedText::raw(
            "one\ntwo\nthree\nfour\nfive\nsix".to_owned(),
        ));
    let start = findings[0].diagnostic.range.start;
    service.update(&mut h.cx, |_, cx| {
        cx.emit(AnalysisEvent::Updated {
            id,
            analysis: Arc::new(replacement),
        })
    });
    h.settle();
    start
}

/// Catches the editor's menu line for left-out items, the mark strip's count of more lines
/// and its stale label drawn in Korean only, in the editor of a tab of the assembled window.
#[gpui::test]
fn the_menu_and_the_mark_strip_are_in_the_window_language(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("lang-menu-marks");
    let mut h = start_scenario(cx, &scratch, None);
    let content = "test Boot\n  wiat 1 s\n";
    scratch.write(&scratch.project_path("tests/marks.hbt"), content.as_bytes());
    let id = open(&mut h, &scratch, "tests/marks.hbt", NavTarget::Start);
    let start = publish_long_message(&mut h, id);
    let more = ["2 more lines", "외 2줄"];
    let stale = ["Stale", "낡음"];
    let left_out = ["More", "더 있음"];
    for (index, (language, _)) in super::LANGUAGES.into_iter().enumerate() {
        set_language(&mut h, language);
        publish_long_message(&mut h, id);
        focus_view(&mut h, id);
        caret_at(&mut h, id, start);
        let mut main = h.main_window();
        main.draw();
        assert_painted(&mut main, &[more[index]], &[more[1 - index]]);
        // The owner's menu with items it left out, at the caret.
        let source = view(&h, id);
        let editor = h.cx.read(|cx| editor_of(source.read(cx)).clone());
        let generation = h.cx.read(|cx| editor.read(cx).generation());
        let menu = EditorMenu {
            purpose: MenuPurpose::Completion,
            anchor: start,
            items: Arc::from(vec![MenuItem {
                label: "wait".into(),
                detail: None,
                help: None,
                note: None,
            }]),
            left_out: 3,
        };
        let shown = main.update(|window, cx| {
            editor.update(cx, |editor, cx| {
                editor.set_menu(generation, Some(menu), window, cx)
            })
        });
        assert_eq!(shown, Ok(true));
        main.draw();
        assert_painted(&mut main, &[left_out[index]], &[left_out[1 - index]]);
        let closed = main.update(|window, cx| {
            editor.update(cx, |editor, cx| {
                editor.set_menu(generation, None, window, cx)
            })
        });
        assert_eq!(closed, Ok(true));
    }
    // An edit after the mark, before the next analysis: the marks the widget draws are stale
    // and the strip of the mark under the caret says so.
    for (index, (language, _)) in super::LANGUAGES.into_iter().enumerate() {
        set_language(&mut h, language);
        focus_view(&mut h, id);
        let end = crate::scenario::text(&h, id).as_bytes().len();
        caret_at(&mut h, id, end);
        press(&mut h, "x");
        caret_at(&mut h, id, start);
        let mut main = h.main_window();
        main.draw_now();
        // The kit's status label carries its icon and its words.
        let mut label = |words: &str| {
            let selector = format!("status:{}:{words}", Icon::Refresh.file_name());
            let selector: &'static str = Box::leak(selector.into_boxed_str());
            main.cx.debug_bounds(selector).is_some()
        };
        assert!(label(stale[index]), "{}", stale[index]);
        assert!(!label(stale[1 - index]), "{}", stale[1 - index]);
        h.settle();
    }
    drop(h);
    scratch.finish();
}
