//! FX-UI2e: the hand records of every end and of FX-ENG4's lost port, read as a run folder is
//! read. The model keeps each `let` line with what it took its value from; the counts of the run
//! panel word every end; the record of the lost port exports to FX-ENG4's hand references.
use super::*;
use hbs_record::{LetSource, NotRunReason};
use hbs_runs::{ExportFormat, fixtures};
use hbs_schema::{Origin, Verdict};

fn folder_with(root: &Path, name: &str, record: &str) -> std::path::PathBuf {
    let folder = root.join(name);
    fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
    fs::write(folder.join("run.jsonl"), record).unwrap_or_else(|e| panic!("{e}"));
    folder
}

/// The record's `let` lines, in record order with their numbers, sources and origins: a copy of
/// a loop variable has no origin and none is made up. Catches a read that leaves the `let` lines
/// out (before FX-UI2e the model kept none), and one that gives a copy an origin.
#[test]
fn the_lets_of_a_record_keep_their_sources_and_origins() {
    let root = hbs_testkit::scratch_dir("runs-lets");
    let folder = folder_with(&root, "20260101T000000Z-00000004", fixtures::ENDS_RECORD);
    let record = fixtures::read_record(&folder).unwrap_or_else(|e| panic!("{e:?}"));
    let lets: Vec<_> = record
        .lets()
        .iter()
        .map(|line| {
            (
                line.number,
                line.event.name.as_str().to_owned(),
                line.event.source.clone(),
                line.event.origin,
            )
        })
        .collect();
    let name = |text: &str| hbs_schema::Name::new(text).unwrap_or_else(|| panic!("{text}"));
    assert_eq!(
        lets,
        [
            (
                2,
                "v".to_owned(),
                LetSource::Reading {
                    role: name("main"),
                    reading: name("voltage"),
                },
                Some(Origin::Measured),
            ),
            (
                3,
                "s".to_owned(),
                LetSource::Command {
                    command: "demo.spin_sample@1".to_owned(),
                    output: name("speed"),
                },
                Some(Origin::Acknowledged),
            ),
            (
                4,
                "w".to_owned(),
                LetSource::From(name("s")),
                Some(Origin::Acknowledged)
            ),
            (5, "l".to_owned(), LetSource::From(name("level")), None),
        ]
    );
    assert_eq!(record.let_line(4).map(|line| line.number), Some(4));
    assert_eq!(record.let_line(6), None);
    // The fold of the same record: every reason unrun, the cut test, the line the stop cut.
    let reasons: Vec<_> = record.result().not_run.iter().map(|t| t.reason).collect();
    assert_eq!(
        reasons,
        [
            NotRunReason::Stopped,
            NotRunReason::SafetyRequested,
            NotRunReason::ControlLost,
            NotRunReason::PortLost,
            NotRunReason::IdleExpired,
            NotRunReason::PauseExpired,
            NotRunReason::SafePlanUnstored,
            NotRunReason::Suspended,
            NotRunReason::IdentityMismatch,
            NotRunReason::RunError,
        ]
    );
    assert_eq!(record.result().tests[0].verdict, Verdict::Aborted);
    assert!(
        record.verdicts().iter().any(|v| v.judgement.verdict
            == Verdict::NotEvaluated(hbs_schema::NotEvaluatedReason::Stopped))
    );
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// The run panel's counts word every end in both languages, one count each. Catches the ends of
/// FX-ENG4 counted as `미평가(이 버전이 모르는 값 <철자>)`.
#[test]
fn the_counts_of_a_run_word_every_end() {
    use hbs_schema::language::Language::{English, Korean};
    let root = hbs_testkit::scratch_dir("runs-ends-counts");
    let folder = folder_with(&root, "20260101T000000Z-00000004", fixtures::ENDS_RECORD);
    let record = fixtures::read_record(&folder).unwrap_or_else(|e| panic!("{e:?}"));
    let words = |lang| {
        hbs_runs::verdict_counts_in(lang, record.result())
            .into_iter()
            .map(|c| (c.word, c.count))
            .collect::<Vec<_>>()
    };
    let korean: Vec<(String, usize)> = [
        "정지",
        "안전 상태로",
        "제어 상실",
        "포트 상실",
        "유휴 한계 만료",
        "일시 정지 한계 만료",
        "안전 계획 저장 안 됨",
        "절전",
        "신원 불일치",
        "실행 오류",
    ]
    .iter()
    .map(|end| (format!("미평가({end})"), 1))
    .chain([("중단(정지)".to_owned(), 1)])
    .collect();
    assert_eq!(words(Korean), korean);
    let english = words(English);
    assert_eq!(english[1], ("Not evaluated (Make safe)".to_owned(), 1));
    assert_eq!(english[9], ("Not evaluated (Run error)".to_owned(), 1));
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}

/// The hand record of FX-ENG4's lost port is that run's record: its export is the package's hand
/// references. Catches a hand record whose fold differs from the run's (another verdict, the
/// unrun test or the end state missing).
#[test]
fn the_record_of_the_lost_port_exports_to_fx_eng4s_references() {
    let root = hbs_testkit::scratch_dir("runs-port-lost");
    let folder = folder_with(
        &root,
        "20260101T000000Z-00000001",
        fixtures::PORT_LOST_RECORD,
    );
    let inputs = root.join("inputs");
    fs::create_dir_all(&inputs).unwrap_or_else(|e| panic!("{e}"));
    fs::write(
        inputs.join(fixtures::FIRST_STOP_INPUT_NAME),
        fixtures::FIRST_STOP_INPUT,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    let record = fixtures::read_record(&folder).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(
        record.export(ExportFormat::Csv),
        Ok(hbs_record::fixtures::export_v3_of_v2(include_str!(
            "../../../../fixtures/s7/ends/port-lost.csv"
        ))
        .to_owned())
    );
    assert_eq!(
        record.export(ExportFormat::Junit),
        Ok(hbs_record::fixtures::export_v3_of_v2(include_str!(
            "../../../../fixtures/s7/ends/port-lost.xml"
        ))
        .to_owned())
    );
    assert_eq!(
        hbs_record::exit_code(record.result()),
        hbs_record::ExitCode::Errored
    );
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}
