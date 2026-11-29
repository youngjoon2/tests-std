//! FX-UI2c (judgment 96, D-11 and D-12): the results panel reads the history and the record
//! the way the store now can. A record whose last line is torn opens as `기록 미완` with the
//! results of its whole lines and its torn line; a folder of the record folder that is not a
//! run's is one row with its reason, and the other runs stay listed.
use super::*;

fn history_labels(v: &mut VisualTestContext, view: &gpui::Entity<ResultsView>) -> Vec<String> {
    v.update(|_, cx| {
        view.read(cx)
            .frame()
            .history_rows
            .iter()
            .filter_map(|r| {
                view.read(cx)
                    .history_tooltip(r.index)
                    .or_else(|| r.label.clone())
                    .map(|s| s.to_string())
            })
            .collect()
    })
}
fn record_labels(v: &mut VisualTestContext, view: &gpui::Entity<ResultsView>) -> Vec<String> {
    v.update(|_, cx| {
        view.read(cx)
            .frame()
            .visible_rows
            .iter()
            .filter_map(|r| r.label.as_ref().map(|l| l.to_string()))
            .collect()
    })
}
const PASS: &str = include_str!("../../../../fixtures/s1/runs/pass.run.jsonl");
/// The start of the hand record's 15th line: the line being written when the writer stopped.
fn torn() -> &'static str {
    let next = PASS
        .split_inclusive('\n')
        .nth(14)
        .unwrap_or_else(|| panic!("the hand record is shorter than 15 lines"));
    &next[..30]
}
/// The hand record of a passing run up to its first verdict (event 13, line 9 of the test, its
/// 14th line), then [`torn`] without its LF.
fn torn_record(folder: &Path) -> std::path::PathBuf {
    fs::create_dir_all(folder).unwrap_or_else(|e| panic!("{e}"));
    let mut bytes = PASS
        .split_inclusive('\n')
        .take(14)
        .collect::<String>()
        .into_bytes();
    bytes.extend_from_slice(torn().as_bytes());
    let path = folder.join("run.jsonl");
    fs::write(&path, bytes).unwrap_or_else(|e| panic!("{e}"));
    path
}

/// Acceptance 2: opening a record whose last line is torn shows `기록 미완`, the result of its
/// whole lines and the torn line's number. Catches the record that was only `쓸 수 없음(… · 15행
/// · 끝 LF 없음 …)` with none of its results (the strict fold before D-11), and a torn line
/// that is dropped instead of shown.
#[gpui::test]
fn a_record_with_a_torn_last_line_shows_its_whole_lines_as_incomplete_and_the_torn_line(
    cx: &mut TestAppContext,
) {
    let root = hbs_testkit::scratch_dir("results-torn");
    let folder = root.join("20260101T000000Z-00000001");
    let path = torn_record(&folder);
    let (mut v, view, services) = crate::support::open(cx);
    v.update(|_, cx| {
        services
            .runs()
            .update(cx, |r, cx| r.read_history(&root, cx))
    })
    .unwrap_or_else(|e| panic!("{e:?}"));
    draw(&mut v);
    let history = history_labels(&mut v, &view);
    assert_eq!(history.len(), 1, "{history:?}");
    assert!(
        history[0].contains("기록 미완 · 종료 코드 "),
        "the history row of a torn record is an incomplete record: {history:?}"
    );
    v.update(|_, cx| {
        services
            .runs()
            .update(cx, |r, cx| r.open_record(&folder, cx))
    })
    .unwrap_or_else(|e| panic!("{e:?}"));
    draw(&mut v);
    draw(&mut v);
    let rows = record_labels(&mut v, &view);
    assert!(rows.iter().any(|r| r == "기록 미완"), "{rows:?}");
    let torn = format!(
        "찢긴 마지막 줄 · {} · 15행 · {}바이트 · {}",
        path.display(),
        torn().len(),
        torn()
    );
    assert!(rows.contains(&torn), "{torn}: {rows:?}");
    // The verdict of the whole lines (event 13, line 9) is there.
    assert!(
        rows.iter().any(|r| r == "시뮬레이션 실행 · 통과 · 줄 9"),
        "{rows:?}"
    );
    let shown = v.update(|_, cx| view.read(cx).frame().shown);
    let shown = shown.unwrap_or_else(|| panic!("the torn record was not shown"));
    assert!(
        shown.notices.iter().any(|n| n.as_ref() == torn),
        "{:?}",
        shown.notices
    );
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// The torn line's row in English, and a torn line longer than the row shows: its whole byte
/// count and the start of its bytes, in hex when they are not UTF-8. Catches a row that writes
/// the 4 MiB line out or claims to show it all.
#[gpui::test]
fn a_long_torn_line_is_counted_and_shown_by_its_start(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("results-torn-long");
    let folder = root.join("run");
    fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
    let mut bytes = fixtures::INCOMPLETE_RECORD.as_bytes().to_vec();
    bytes.extend_from_slice(&[0xff; 200]);
    let path = folder.join("run.jsonl");
    fs::write(&path, bytes).unwrap_or_else(|e| panic!("{e}"));
    let (mut v, view, services) = crate::support::open_in(cx, hbs_ui::UiLanguage::English);
    v.update(|_, cx| {
        services
            .runs()
            .update(cx, |r, cx| r.open_record(&folder, cx))
    })
    .unwrap_or_else(|e| panic!("{e:?}"));
    draw(&mut v);
    draw(&mut v);
    let rows = record_labels(&mut v, &view);
    let hex = vec!["ff"; 96].join(" ");
    let expected = format!(
        "Torn last line · {} · line 2 · 200 bytes · first 96 bytes · {hex}",
        path.display()
    );
    assert!(rows.contains(&expected), "{expected}: {rows:?}");
    assert!(rows.iter().any(|r| r == "Incomplete record"), "{rows:?}");
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// Acceptance 1: in a record folder that holds a folder whose name is not a run folder's, the
/// history shows the other runs, and that folder is one row with its reason. Catches the whole
/// history as one `쓸 수 없음(… 실행 기록 이름 오류 · old)` row (before D-12).
#[gpui::test]
fn a_misnamed_folder_is_one_row_with_its_reason_and_the_runs_stay_in_the_history(
    cx: &mut TestAppContext,
) {
    let root = hbs_testkit::scratch_dir("results-misnamed");
    torn_record(&root.join("20260101T000000Z-00000001"));
    torn_record(&root.join("20260102T000000Z-00000002"));
    let odd = root.join("old");
    fs::create_dir(&odd).unwrap_or_else(|e| panic!("{e}"));
    let (mut v, view, services) = crate::support::open(cx);
    v.update(|_, cx| {
        services
            .runs()
            .update(cx, |r, cx| r.read_history(&root, cx))
    })
    .unwrap_or_else(|e| panic!("{e:?}"));
    draw(&mut v);
    draw(&mut v);
    let rows = history_labels(&mut v, &view);
    assert_eq!(rows.len(), 3, "{rows:?}");
    for (row, start) in rows[..2]
        .iter()
        .zip(["20260101T000000Z", "20260102T000000Z"])
    {
        assert!(
            row.starts_with(&format!("기록 · {start} UTC · ")),
            "{rows:?}"
        );
    }
    assert_eq!(
        rows[2],
        format!(
            "기록 · 쓸 수 없음({}: 실행 기록 이름 오류 · old)",
            odd.display()
        )
    );
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}
