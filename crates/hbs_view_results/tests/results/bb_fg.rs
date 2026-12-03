//! BB-X-2, the screen's share (FR judgment 「BB-X」; `hbs_view_results.md`, the export): the
//! export of a record that did not end says so. A record without its tail (whole lines, then
//! nothing) and one whose last line is torn are exported with the bytes `hbs export` makes, and
//! the line after the export names the fact with the words the record's rows show: `기록 미완`,
//! and for a torn line its row `찢긴 마지막 줄 · …`, with the Warning icon.
use super::*;
use hbs_view_results::RecordAction;

/// The run folder `root\<name>` holding `record`, with the input copy of the hand record `rails`.
fn run_folder(root: &Path, name: &str, record: &[u8]) -> std::path::PathBuf {
    let folder = root.join(name);
    fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
    fs::write(folder.join("run.jsonl"), record).unwrap_or_else(|e| panic!("{e}"));
    let copies = root.join("inputs");
    fs::create_dir_all(&copies).unwrap_or_else(|e| panic!("{e}"));
    fs::write(
        copies.join(fixtures::RAILS_INPUT_NAME),
        fixtures::RAILS_INPUT,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    folder
}

fn message(v: &mut VisualTestContext, view: &gpui::Entity<ResultsView>) -> String {
    v.update(|_, cx| view.read(cx).frame().message.map(|m| m.to_string()))
        .unwrap_or_default()
}

/// The last line of the hand record `rails` (version 3): its tail, the 32nd line.
fn tail_line() -> &'static str {
    let record = fixtures::RAILS_RECORD;
    let last = record
        .trim_end_matches('\n')
        .rfind('\n')
        .unwrap_or_else(|| panic!("the hand record has one line"))
        + 1;
    assert_eq!(record[..last].lines().count(), 31);
    &record[last..]
}

/// The hand record `rails` up to its last line, the tail, then `tail` bytes of that line.
fn without_tail(tail: usize) -> Vec<u8> {
    let record = fixtures::RAILS_RECORD;
    let mut bytes = record.as_bytes()[..record.len() - tail_line().len()].to_vec();
    bytes.extend_from_slice(&tail_line().as_bytes()[..tail]);
    bytes
}

/// Catches an export of a record that did not end said as that of a record that did
/// (`내보냄 · <형식> · <경로>` alone, Info): the line CSV of such a record is byte for byte that
/// of the ended record (it carries judging and measurement lines only), so before BB-FG nothing
/// on screen said the run did not end. For the record without its tail and for the one whose
/// tail is torn after 7 bytes, each of the three exports writes its bytes (the line CSV the
/// hand `rails` report, unchanged) and its line is `내보냄 · <형식> · <경로> · 기록 미완`, then
/// for the torn record the torn line's row, with the Warning icon; the English window says it
/// in its words.
#[gpui::test]
fn the_export_of_a_record_that_did_not_end_says_so(cx: &mut TestAppContext) {
    use hbs_ui::UiLanguage::{English, Korean};
    let root = hbs_testkit::scratch_dir("results-export-untailed");
    let untailed = run_folder(&root, "20260101T000000Z-00000001", &without_tail(0));
    let torn = run_folder(&root, "20260101T000000Z-00000002", &without_tail(7));
    // The torn line's 7 bytes are printable text: its row shows them as they are.
    let shown = &tail_line()[..7];
    let torn_ko = format!(
        " · 기록 미완 · 찢긴 마지막 줄 · {} · 32행 · 7바이트 · {shown}",
        torn.join("run.jsonl").display()
    );
    let torn_en = format!(
        " · Incomplete record · Torn last line · {} · line 32 · 7 bytes · {shown}",
        torn.join("run.jsonl").display()
    );
    let out = root.join("내보낸 기록");
    fs::create_dir_all(&out).unwrap_or_else(|e| panic!("{e}"));
    let cases = [
        (Korean, &untailed, " · 기록 미완".to_owned(), "untailed"),
        (Korean, &torn, torn_ko, "torn"),
        (
            English,
            &untailed,
            " · Incomplete record".to_owned(),
            "untailed-en",
        ),
        (English, &torn, torn_en, "torn-en"),
    ];
    for (lang, folder, said, name) in cases {
        let (mut v, view, services) = crate::support::open_in(cx, lang);
        v.update(|_, cx| {
            services
                .runs()
                .update(cx, |r, cx| r.open_record(folder, cx))
        })
        .unwrap_or_else(|e| panic!("{e:?}"));
        draw(&mut v);
        draw(&mut v);
        for (action, format, end) in [
            (
                RecordAction::ExportLines,
                ["줄 단위 CSV", "line CSV"],
                "-lines.csv",
            ),
            (RecordAction::ExportCsv, ["CSV", "CSV"], ".csv"),
            (
                RecordAction::ExportJunit,
                ["JUnit XML", "JUnit XML"],
                ".xml",
            ),
        ] {
            v.update(|_, cx| view.update(cx, |r, cx| r.perform(action, cx)))
                .unwrap_or_else(|e| panic!("{}", e.text_in(lang)));
            draw(&mut v);
            let target = out.join(format!("{name}{end}"));
            let chosen = target.clone();
            v.simulate_new_path_selection(move |_| Some(chosen));
            draw(&mut v);
            let bytes = fs::read(&target).unwrap_or_default();
            assert!(!bytes.is_empty(), "{name}{end} was not written");
            if action == RecordAction::ExportLines {
                assert_eq!(bytes, fixtures::rails_lines().into_bytes(), "{name}");
            }
            let format = lang.select(format[1], format[0]);
            let exported = lang.label("Exported", "내보냄");
            let expected = format!("{exported} · {format} · {}{said}", target.display());
            assert_eq!(message(&mut v, &view), expected);
            let warned = format!("status:triangle-alert.svg:{expected}");
            let warned: &'static str = Box::leak(warned.into_boxed_str());
            assert!(
                v.debug_bounds(warned).is_some(),
                "{expected}: not a warning"
            );
        }
    }
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}
