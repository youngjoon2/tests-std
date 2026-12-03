//! FX-MEAS2 (judgment 99, GEN-R-17 screen; FX-MEAS requests 1 and 6): the model's share of the
//! results screen's line export. The read of a record gathers its judging and measurement lines
//! as `hbs export` does, so the screen's line report is the bytes of `hbs export --format
//! csv-lines` (`hbs_record::export_report`, the one entry of both); and the report of version 2
//! of a test whose deciding line is in a pack's group file is written, not refused.
use super::*;
use hbs_runs::{ExportFailure, ExportFormat, ExportKind, fixtures};

/// The run folder `<root>\<name>` holding `record`, and in `<root>\inputs` the copy `bytes` of
/// the input named by the hex digits `hex`.
fn folder_with(
    root: &Path,
    name: &str,
    record: &str,
    hex: &str,
    bytes: &[u8],
) -> std::path::PathBuf {
    let folder = root.join(name);
    fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
    fs::write(folder.join("run.jsonl"), record).unwrap_or_else(|e| panic!("{e}"));
    let inputs = root.join("inputs");
    fs::create_dir_all(&inputs).unwrap_or_else(|e| panic!("{e}"));
    fs::write(inputs.join(hex), bytes).unwrap_or_else(|e| panic!("{e}"));
    folder
}

/// Acceptance 1 (the model): the line report of a record read from its folder is the hand line
/// report of `hbs export --format csv-lines`, for record version 1 (`suite`) and 3 (`rails`);
/// the reports of version 2 of the same read stay theirs. Catches: lines the read does not
/// gather (a report of the header row alone), a line report made otherwise than by the record
/// crate (a column, an order or a row of its own), a kind turned into the other report.
#[test]
fn the_line_report_of_a_read_record_is_the_hand_report_of_hbs_export() {
    let root = hbs_testkit::scratch_dir("runs-line-report");
    let cases = [
        (
            "20260101T000000Z-00000001",
            fixtures::RAILS_RECORD,
            fixtures::RAILS_INPUT_NAME,
            fixtures::RAILS_INPUT,
            fixtures::rails_lines(),
        ),
        (
            "20260101T000000Z-00000002",
            include_str!("../../../../fixtures/s2/runs/suite.run.jsonl"),
            "c5df6e40b9c880d5b10bc9723c612221bae45086bdbd5caf806008a3f2b1f5c2",
            include_bytes!("../../../../fixtures/s2/example/tests/suite.hbt").as_slice(),
            hbs_record::fixtures::line_export_v2_of_v1(
                hbs_record::fixtures::LINES_SUITE,
                &[(27, "stimulus_unconfirmed")],
            ),
        ),
    ];
    for (name, record, hex, test, expected) in cases {
        let folder = folder_with(&root, name, record, hex, test);
        let read = fixtures::read_record(&folder).unwrap_or_else(|e| panic!("{e:?}"));
        assert!(read.record_lines().is_some(), "{name}");
        assert_eq!(read.export(ExportKind::Lines), Ok(expected), "{name}");
        let csv = read
            .export(ExportFormat::Csv)
            .unwrap_or_else(|e| panic!("{name}: {e:?}"));
        assert!(
            csv.starts_with("export_version,kind,source,rehearsal,file,line,"),
            "{name}: {csv}"
        );
        assert_eq!(
            read.export(ExportKind::Report(ExportFormat::Csv)),
            Ok(csv),
            "{name}"
        );
    }
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// FX-MEAS request 6 through the screen's model: the hand record `group_fail`, whose failed test
/// decided in line 10 of the pack `lab`'s `commands/check.hbt` (a file the header does not list),
/// exports the hand reports of version 2 from its read, with an empty `expected`. Catches: an
/// export of that record that fails as a whole (before FX-MEAS2 the screen said `내보내기 실패 ·
/// 입력 sha256:65e3… · 기록의 입력에 없음`).
#[test]
fn a_test_that_failed_in_a_packs_group_file_is_exported_from_the_screen() {
    let root = hbs_testkit::scratch_dir("runs-group-file");
    let folder = folder_with(
        &root,
        "20260101T000000Z-00000001",
        hbs_record::fixtures::TEXT_RUN_GROUP_FAIL,
        hbs_record::fixtures::GROUP_FAIL_TEST_HEX,
        hbs_record::fixtures::TEXT_GROUP_FAIL_TEST.as_bytes(),
    );
    let read = fixtures::read_record(&folder).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(
        read.export(ExportFormat::Csv),
        Ok(hbs_record::fixtures::export_v3_of_v2(
            hbs_record::fixtures::GROUP_FAIL_CSV
        ))
    );
    assert_eq!(
        read.export(ExportFormat::Junit),
        Ok(hbs_record::fixtures::export_v3_of_v2(
            hbs_record::fixtures::GROUP_FAIL_JUNIT
        ))
    );
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// A record built here without a read has no gathered lines: its line report is refused with
/// that cause in both languages, never the header row alone. Catches: a line report that says a
/// record has no judging or measurement line when its lines were only not read.
#[test]
fn a_record_built_without_a_read_has_no_line_report() {
    use hbs_schema::language::Language::{English, Korean};
    let built = fixtures::pass_results();
    assert!(built.record_lines().is_none());
    let refused = built.export(ExportKind::Lines);
    assert_eq!(refused, Err(ExportFailure::LinesNotRead));
    assert_eq!(
        ExportFailure::LinesNotRead.message_in(English),
        "Export failed · the record's lines were not read"
    );
    assert_eq!(
        ExportFailure::LinesNotRead.message_in(Korean),
        "내보내기 실패 · 기록의 줄을 읽지 않음"
    );
}

/// The file the screen writes for the line report is the hand line report, made on the
/// background executor as the other exports are. Catches: a write of another kind's bytes, a
/// line export that the model's writing does not take.
#[gpui::test]
async fn the_line_report_is_written_to_the_chosen_file(cx: &mut TestAppContext) {
    let root = hbs_testkit::scratch_dir("runs-line-report-file");
    let folder = folder_with(
        &root,
        "20260101T000000Z-00000001",
        fixtures::RAILS_RECORD,
        fixtures::RAILS_INPUT_NAME,
        fixtures::RAILS_INPUT,
    );
    let record = fixtures::read_record(&folder).unwrap_or_else(|e| panic!("{e:?}"));
    let service = cx.new(Runs::new);
    let target: Arc<Path> = root.join("줄 단위.csv").into();
    service
        .update(cx, |runs, cx| {
            runs.export_record(
                folder.clone().into(),
                record,
                ExportKind::Lines,
                target.clone(),
                None,
                cx,
            )
        })
        .await
        .unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(
        fs::read(&target).unwrap_or_default(),
        fixtures::rails_lines().into_bytes()
    );
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}
