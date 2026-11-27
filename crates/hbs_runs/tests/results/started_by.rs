//! Contract 59, 8 (ADR 0045; package AIC-R): who started a run, as the results and the history
//! read it from the record header. The hand record `fixtures/s10/control/agent-started.run.jsonl`
//! (an AI operation started it) and its source `fixtures/s9/operator/answered.run.jsonl` (no
//! member) are put in run folders and read from disk.
use super::*;
use hbs_record::started_by::{AgentApproval, AgentName, StartedBy, StartedByRecord};

const AGENT: &str = include_str!("../../../../fixtures/s10/control/agent-started.run.jsonl");
const ANSWERED: &str = include_str!("../../../../fixtures/s9/operator/answered.run.jsonl");
/// The masked members of the hand headers as a run writes them, by hand.
const READABLE: &str = include_str!("../../../../fixtures/s9/operator/readable.cases");
/// The test file of both records, and the name of its copy in the record folders' `inputs` (the
/// hex digits of its digest, which the records' headers name).
const TEST: &[u8] = include_bytes!("../../../../fixtures/s9/operator/project/tests/answered.hbt");
const TEST_COPY: &str = "77ca94c01223050bc15055bb0a9d59796b48c8ffe00c5c97ef30e4fc0ba17fb7";

/// `record` with its masked members written as `READABLE` gives them, the run `run` started at
/// `started` (the folder's name says the same).
fn readable(record: &str, run: &str, started: &str) -> String {
    let mut lines = READABLE.lines();
    assert_eq!(lines.next(), Some("hbs-readable-header 1"));
    let record = lines.fold(record.to_owned(), |record, case| {
        let (masked, written) = case
            .split_once('\t')
            .unwrap_or_else(|| panic!("a case of two members: {case}"));
        assert!(record.contains(masked), "{masked}");
        record.replace(masked, written)
    });
    record
        .replacen("00000001", run, 1)
        .replacen("20260101T000000Z", started, 1)
}

fn folder_with(root: &Path, run: &str, started: &str, record: &str) -> std::path::PathBuf {
    let folder = root.join(format!("{started}-{run}"));
    fs::create_dir_all(&folder).unwrap_or_else(|e| panic!("{e}"));
    fs::write(
        folder.join("run.jsonl"),
        readable(record, run, started).as_bytes(),
    )
    .unwrap_or_else(|e| panic!("{e}"));
    folder
}

/// The results of the record an AI operation started say who started it, the agent and the
/// approval; those of its source say nobody (no member). Both export the same bytes, in every
/// format (contract 59, 8: no export carries who started the run). The history's entries say the
/// same, and an entry whose header could not be read does not know. The slips: the member lost on
/// the way from the record to the results or the history, a record without it given one, an
/// export that writes it or changes with it, an unreadable header taken for one that says
/// nobody.
#[gpui::test]
async fn the_results_and_the_history_say_who_started_a_run_from_its_header(
    cx: &mut TestAppContext,
) {
    let root = hbs_testkit::scratch_dir("runs-started-by");
    // Two run folders of the same name in two places, each with its input copies: the two
    // records differ by the member alone.
    let opened = |place: &str, record: &str| {
        let place = root.join(place);
        fs::create_dir_all(place.join("inputs")).unwrap_or_else(|e| panic!("{e}"));
        fs::write(place.join("inputs").join(TEST_COPY), TEST).unwrap_or_else(|e| panic!("{e}"));
        folder_with(&place, "00000001", "20260101T000000Z", record)
    };
    let agent = opened("agent", AGENT);
    let person = opened("person", ANSWERED);
    let by = StartedByRecord::Read(StartedBy::Agent {
        agent: AgentName::Claude,
        approval: AgentApproval::Asked,
    });
    let service = cx.new(Runs::new);
    let mut events = cx.events(&service);
    let results = open(&service, &agent, &mut events, cx).await;
    assert_eq!(results.started_by(), Some(&by));
    let source = open(&service, &person, &mut events, cx).await;
    assert_eq!(source.started_by(), None);
    assert_eq!(results.result(), source.result());
    for kind in [
        hbs_runs::ExportKind::from(hbs_runs::ExportFormat::Junit),
        hbs_runs::ExportFormat::Csv.into(),
        hbs_runs::ExportKind::Lines,
    ] {
        let bytes = results
            .export(kind)
            .unwrap_or_else(|error| panic!("{kind:?}: {error:?}"));
        assert_eq!(Ok(bytes), source.export(kind), "{kind:?}");
    }

    let history = root.join("history");
    let agent = folder_with(&history, "00000001", "20260101T000000Z", AGENT);
    let person = folder_with(&history, "00000002", "20260102T000000Z", ANSWERED);
    let torn = history.join("20260103T000000Z-00000003");
    fs::create_dir_all(&torn).unwrap_or_else(|e| panic!("{e}"));
    fs::write(torn.join("run.jsonl"), b"{\n").unwrap_or_else(|e| panic!("{e}"));
    service
        .update(cx, |s, cx| s.read_history(&history, cx))
        .unwrap_or_else(|error| panic!("{error:?}"));
    let entries = history_ready(&mut events).await;
    let said = |folder: &Path| {
        entries
            .iter()
            .find(|entry| entry.folder.as_ref() == folder)
            .unwrap_or_else(|| panic!("no entry of {}", folder.display()))
            .started_by()
            .map(|by| by.cloned())
    };
    assert_eq!(entries.len(), 3);
    assert_eq!(said(&agent), Some(Some(by)));
    assert_eq!(said(&person), Some(None));
    assert_eq!(said(&torn), None);
    fs::remove_dir_all(root).unwrap_or_else(|e| panic!("{e}"));
}
