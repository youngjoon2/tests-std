//! Package UXR-W3K (contract change UXR-C4, `ux.md` 7.2 「기록 걷기」, ACC-7.45): the record walk
//! opens and closes in the results view, the record's row of each step is selected, `여기서 기록
//! 걷기` opens it at a row's line, and the host's words of the line follow the walk's place. The
//! source's following is the assembly's (`hbstudio`'s `tests/uxr_w3k/`).
use super::*;
use hbs_view_results::{RecordAction, WalkTarget};
use std::path::PathBuf;

const KO: hbs_ui::UiLanguage = hbs_ui::UiLanguage::Korean;

/// `root\<name>` holding the hand record `record`.
fn run_folder(root: &Path, name: &str, record: &str) -> PathBuf {
    let folder = root.join(name);
    fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
    fs::write(folder.join("run.jsonl"), record).unwrap_or_else(|e| panic!("{e}"));
    folder
}

/// Opens the record of `folder` as choosing it in the history does, and waits for its rows.
fn open_record(
    v: &mut VisualTestContext,
    services: &hbs_view_results::ResultsServices,
    folder: &Path,
) {
    v.update(|_, cx| {
        services
            .runs()
            .update(cx, |r, cx| r.open_record(folder, cx))
    })
    .unwrap_or_else(|e| panic!("{e:?}"));
    draw(v);
    draw(v);
}

fn perform(v: &mut VisualTestContext, view: &gpui::Entity<ResultsView>, action: RecordAction) {
    let done = v.update(|_, cx| view.update(cx, |r, cx| r.perform(action, cx)));
    draw(v);
    done.unwrap_or_else(|e| panic!("{}", e.text_in(KO)));
}

/// The record line the walk stands at.
fn line(v: &mut VisualTestContext, view: &gpui::Entity<ResultsView>) -> Option<u32> {
    v.update(|_, cx| {
        view.read(cx)
            .frame()
            .position
            .and_then(|p| p.step.map(|s| s.line))
    })
}

/// The label of the selected record row, as drawn.
fn selected(v: &mut VisualTestContext, view: &gpui::Entity<ResultsView>) -> Option<String> {
    v.update(|_, cx| {
        view.read(cx)
            .frame()
            .visible_rows
            .iter()
            .find(|row| row.selected)
            .and_then(|row| row.label.as_ref().map(|l| l.to_string()))
    })
}

fn walking(v: &mut VisualTestContext, view: &gpui::Entity<ResultsView>) -> (bool, bool) {
    v.update(|_, cx| {
        let view = view.read(cx);
        (view.walk_open(), view.frame().walking)
    })
}

fn position_words(v: &mut VisualTestContext, view: &gpui::Entity<ResultsView>) -> String {
    v.update(|_, cx| {
        view.read(cx)
            .frame()
            .position_words
            .map(|w| w.to_string())
            .unwrap_or_default()
    })
}

fn target(v: &mut VisualTestContext, view: &gpui::Entity<ResultsView>) -> Option<WalkTarget> {
    v.update(|_, cx| view.read(cx).walk_target())
}

/// `ux.md` 7.2: a walk move of the view opens the walk, and each step selects the record's row
/// of its line (the test row at a test's line, the verdict row at a judging line); the walk's
/// target names the step's line or why it cannot be compared (a record outside a project has no
/// absolute path for its file: never a line made up); the host's words of the line are said for
/// the place they were given for only; `Shift+F5`'s close keeps the place; the selected row's
/// menu item `여기서 기록 걷기` opens it there again; another record closes it. Catches a walk that
/// never opens (the keys would follow the focus again, U7), a row that does not follow, a target
/// with a path the record does not settle, words kept after the walk moved, a close that loses
/// the place and a walk left open on another record.
#[gpui::test]
fn the_walk_opens_its_rows_follow_and_another_record_closes_it(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-uxr-w3k");
    // The same hand record in two folders of the history: two records.
    let first = run_folder(
        &root.join("a"),
        "20260101T000000Z-00000001",
        hbs_runs::fixtures::MIXED_RECORD,
    );
    let second = run_folder(
        &root.join("b"),
        "20260101T000000Z-00000001",
        hbs_runs::fixtures::MIXED_RECORD,
    );
    let (mut v, view, services) = crate::support::open(cx);
    open_record(&mut v, &services, &first);
    assert_eq!(walking(&mut v, &view), (false, false), "opening a record");
    assert_eq!(target(&mut v, &view), None);
    assert_eq!(line(&mut v, &view), Some(3));

    // Step In: the walk opens at the verdict line of `Passes`, whose row is selected.
    perform(&mut v, &view, RecordAction::StepIn);
    assert_eq!(walking(&mut v, &view), (true, true));
    assert_eq!(line(&mut v, &view), Some(4));
    let at_pass = selected(&mut v, &view);
    assert!(at_pass.is_some(), "a row is selected at line 4");
    let Some(WalkTarget { moves, line: found }) = target(&mut v, &view) else {
        panic!("the open walk has no target");
    };
    let Some(Err(reason)) = found else {
        panic!("a record outside a project names no absolute file: {found:?}");
    };
    assert_eq!(reason.korean, "쓸 수 없음(기록의 원본 경로 없음)");

    // The host's word of the line: said at this place, dropped for an older one.
    let gone = hbs_schema::language::LocalizedText {
        english: "Gone".to_owned(),
        korean: "사라짐".to_owned(),
    };
    v.update(|_, cx| {
        view.update(cx, |r, cx| {
            r.set_walk_link(moves - 1, Some(gone.clone()), cx)
        })
    });
    assert!(!position_words(&mut v, &view).contains("사라짐"));
    v.update(|_, cx| view.update(cx, |r, cx| r.set_walk_link(moves, Some(gone.clone()), cx)));
    let words = position_words(&mut v, &view);
    assert!(
        words.starts_with("기록 · ") && words.ends_with(" · 사라짐"),
        "{words}"
    );

    // Step In: the test `Fails`; its row is selected and the old word is gone.
    perform(&mut v, &view, RecordAction::StepIn);
    assert_eq!(line(&mut v, &view), Some(6));
    let at_fails = selected(&mut v, &view);
    assert!(at_fails.is_some() && at_fails != at_pass, "{at_fails:?}");
    assert!(!position_words(&mut v, &view).contains("사라짐"));
    perform(&mut v, &view, RecordAction::StepIn);
    assert_eq!(line(&mut v, &view), Some(7));
    let at_failed_line = selected(&mut v, &view);
    assert!(at_failed_line != at_fails, "{at_failed_line:?}");

    // Closed (the host's `Shift+F5`): the place stays, the target is gone.
    v.update(|_, cx| view.update(cx, |r, cx| r.close_walk(cx)));
    draw(&mut v);
    assert_eq!(walking(&mut v, &view), (false, false));
    assert_eq!(target(&mut v, &view), None);
    assert_eq!(line(&mut v, &view), Some(7));

    // The selected verdict row's menu opens the walk at its line again; from the test row of
    // `Passes`, at that test's line.
    let labels = v.update(|_, cx| view.read(cx).row_menu_labels());
    assert_eq!(
        labels
            .iter()
            .map(|(label, off)| (label.to_string(), off.clone()))
            .collect::<Vec<_>>(),
        [("여기서 기록 걷기".to_owned(), None)]
    );
    perform(&mut v, &view, RecordAction::Start);
    assert_eq!(line(&mut v, &view), Some(3));
    v.update(|_, cx| view.update(cx, |r, cx| r.close_walk(cx)));
    v.update(|_, cx| {
        view.update(cx, |r, cx| {
            r.reveal(first.as_path().into(), Some("Fails".into()), cx)
        })
    })
    .unwrap_or_else(|e| panic!("{}", e.text_in(KO)));
    draw(&mut v);
    assert_eq!(selected(&mut v, &view), at_fails);
    v.update(|_, cx| view.update(cx, |r, cx| r.row_menu_chosen(0, cx)));
    draw(&mut v);
    assert_eq!(walking(&mut v, &view), (true, true));
    assert_eq!(
        line(&mut v, &view),
        Some(6),
        "the walk opened at the row's line"
    );
    assert_eq!(selected(&mut v, &view), at_fails, "the row stays selected");

    // Another record: the walk is closed, and with no row selected the item is off.
    v.update(|_, cx| view.update(cx, |r, cx| r.reveal(second.as_path().into(), None, cx)))
        .unwrap_or_else(|e| panic!("{}", e.text_in(KO)));
    draw(&mut v);
    draw(&mut v);
    assert_eq!(walking(&mut v, &view), (false, false), "another record");
    let labels = v.update(|_, cx| view.read(cx).row_menu_labels());
    assert_eq!(
        labels[0].1.as_ref().map(|off| off.to_string()).as_deref(),
        Some("쓸 수 없음(고른 행 없음)")
    );
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}
