//! Package FX-UI2e through the assembly: the steps view's [n줄로 가기] shows the line in the
//! source subview (FX-LANE request 3), and the two screens that word a record's verdicts keep no
//! copy of the words (FX-RES request 2): they are `hbs_runs`'s one table.

use gpui::{Modifiers, TestAppContext};
use hbs_view_steps::MoveDirection;
use hbs_workspace::{DocumentId, NavTarget};
use std::path::{Path, PathBuf};

use crate::scenario::{caret, frame, line_id, line_start, open, run_title, start_scenario, text};
use crate::support::{AppHarness, ScratchApp};

fn subview(h: &AppHarness, id: DocumentId) -> Option<String> {
    h.read(|a, cx| {
        let tab = a.tab_of(id)?;
        a.shell()?
            .read(cx)
            .subview(&tab)
            .map(|view| view.as_str().to_owned())
    })
}

/// Acceptance 5: after a move that changes the owner of a comment, the steps view's [4줄로 가기]
/// switches the tab to its source subview and the source shows that line, its caret at the line's
/// start. Catches the button of FX-LANE, which moved only the shared selection: the tab stayed on
/// the steps subview until a person chose `보기: 원문`.
#[gpui::test]
fn go_to_line_of_the_steps_view_shows_the_line_in_the_source(cx: &mut TestAppContext) {
    let scratch = ScratchApp::new("fx-ui2e-go-to-line");
    scratch.write(&scratch.settings_file(), b"language = 'ko'\n");
    let mut h = start_scenario(cx, &scratch, None);
    let file = "tests/sweep.hbt";
    // A comment indented by two tabs comes to stand over the tab line `\t\twait 3 s` when the
    // step leaves from between them (FX-LANE's case).
    let original = "test Sweep\n  repeat 2\n    wait 1 s\n\t\t# remains\n    step Check\n      wait 2 s\n\t\twait 3 s\n  wait 4 s\n";
    scratch.write(&scratch.project_path(file), original.as_bytes());
    let id = open(&mut h, &scratch, file, NavTarget::Start);
    let before = text(&h, id);
    run_title(&mut h, "보기: 단계");
    h.settle();
    assert_eq!(subview(&h, id).as_deref(), Some(hbstudio::SUBVIEW_STEPS));
    let view = h.read(|a, _| a.steps_view(&a.tab_of(id).unwrap()).unwrap());
    let mut main = h.main_window();
    main.update(|window, cx| {
        view.update(cx, |v, cx| {
            v.move_card(line_id(&before, 5), MoveDirection::Down, window, cx)
        })
    })
    .unwrap();
    h.settle();
    main.draw();
    let moved = text(&h, id);
    let Some(go) = main.cx.debug_bounds("text:4줄로 가기") else {
        panic!("no button goes to line 4")
    };
    main.cx.simulate_click(go.center(), Modifiers::none());
    main.draw();
    h.settle();
    drop(main);
    h.main_window().draw();
    assert_eq!(subview(&h, id).as_deref(), Some(hbstudio::SUBVIEW_SOURCE));
    let comment = line_id(&moved, 4);
    assert_eq!(frame(&h, id).followed_line(), Some(comment));
    assert_eq!(caret(&h, id), line_start(&moved, 4));
    drop(h);
    scratch.finish();
}

/// The verdict words and their reasons, and the words of the ends that leave a test unrun, of
/// `hbs_cli.md` 7.2 and 7.6: the screens' one table holds them. The Korean words stand for the
/// pairs: a table holds each beside its English (`lang.label("Weak evidence", "약한 근거")`), and
/// some English words were other labels' too (FX-RES's button `Previous failure` / `이전 실패`
/// before FX-UI3 made it `Previous failure row`).
const TABLE_WORDS: [&str; 20] = [
    "판정 불가",
    "미평가",
    "건너뜀",
    "창 안에서 일시 정지",
    "표본 없음",
    "가장자리에 걸침",
    "관측 공백",
    "표본 부족",
    "약한 근거",
    "앞의 실패",
    "앞의 오류",
    "해당 없음",
    "필요한 기능 없음",
    "안전 상태로",
    "포트 상실",
    "유휴 한계 만료",
    "일시 정지 한계 만료",
    "안전 계획 저장 안 됨",
    "절전",
    "실행 오류",
];

fn crates_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("the crates folder")
        .to_path_buf()
}

/// The text of every `.rs` file under `dir`.
fn sources(dir: &Path, out: &mut Vec<(PathBuf, String)>) {
    let mut entries: Vec<PathBuf> = std::fs::read_dir(dir)
        .unwrap_or_else(|e| panic!("{}: {e}", dir.display()))
        .map(|entry| entry.expect("a folder entry").path())
        .collect();
    entries.sort();
    for path in entries {
        if path.is_dir() {
            sources(&path, out);
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            let text = std::fs::read_to_string(&path)
                .unwrap_or_else(|e| panic!("{}: {e}", path.display()));
            out.push((path, text));
        }
    }
}

/// How many times `word` is a whole string literal (`"word"`) in `texts`.
fn literal_count(texts: &[(PathBuf, String)], word: &str) -> usize {
    let literal = format!("\"{word}\"");
    texts
        .iter()
        .map(|(_, text)| text.matches(&literal).count())
        .sum()
}

/// Acceptance 2 (FX-RES request 2): the results view and the run panel word verdicts and ends
/// with `hbs_runs`'s table and keep no copy of it. Each word of the table is a literal of the
/// product source of `hbs_runs` exactly once, in its words module, and none of the product
/// source of `hbs_view_results` or `hbs_view_run`. Catches the copy `words.rs` of the results
/// view kept before FX-UI2e (a reason added to one table read `이 버전이 모르는 값` in the other
/// screen), and a second table made anew in either view. The tests of each view hold that their
/// rows' words equal the table's (`hbs_view_results` `words::tests`, the FX-UI2e tests).
#[test]
fn the_results_view_and_the_run_panel_keep_no_copy_of_the_verdict_words() {
    let root = crates_dir();
    let read = |name: &str| {
        let mut out = Vec::new();
        sources(&root.join(name).join("src"), &mut out);
        out
    };
    let runs = read("hbs_runs");
    let views = [read("hbs_view_results"), read("hbs_view_run")];
    for word in TABLE_WORDS {
        assert_eq!(literal_count(&runs, word), 1, "hbs_runs: {word}");
        let holder = runs
            .iter()
            .find(|(_, text)| text.contains(&format!("\"{word}\"")))
            .map(|(path, _)| path.clone())
            .unwrap_or_default();
        assert!(holder.ends_with("words.rs"), "{word}: {}", holder.display());
        for view in &views {
            assert_eq!(literal_count(view, word), 0, "a copy of {word}");
        }
    }
}
