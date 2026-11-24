use hbs_record::{EventBody, ExitCode, fixtures as record};
use hbs_runs::{
    AcceptedStops, EndCause, EntryState, FrameKind, HistoryState, Known, Phase, ResultsError,
    fixtures,
};
use std::fs;

#[test]
fn every_snapshot_distinguishes_acknowledgement_from_results_and_uncertainty() {
    let ready = fixtures::starting().current.expect("starting");
    assert_eq!(ready.phase, Phase::Starting);
    assert!(ready.folder.is_none() && ready.frames.is_empty() && ready.outcome.is_none());
    let running = fixtures::running().current.expect("running");
    let stopped = fixtures::stop_requested().current.expect("stop requested");
    assert_eq!(running.phase, Phase::Running);
    assert_eq!(stopped.phase, Phase::StopRequested);
    assert!(stopped.outcome.is_none());
    assert_eq!(stopped.frames, running.frames);
    // The phase is the same after the first and the second accepted stop; the stops tell them
    // apart.
    let skipping = fixtures::second_stop_requested()
        .current
        .expect("second stop requested");
    assert_eq!(
        [running.stops, stopped.stops, skipping.stops],
        [
            AcceptedStops::None,
            AcceptedStops::Cleanup,
            AcceptedStops::SkippingCleanup
        ]
    );
    assert_eq!(skipping.phase, Phase::StopRequested);
    assert_eq!(skipping.frames, running.frames);
    assert_eq!(
        running.frames.iter().map(|f| &f.kind).collect::<Vec<_>>(),
        [
            &Known::Known(FrameKind::Test),
            &Known::Known(FrameKind::Group),
            &Known::Known(FrameKind::Step)
        ]
    );
    let end = fixtures::ended()
        .current
        .expect("finished")
        .outcome
        .clone()
        .expect("outcome");
    assert_eq!(end.exit, Some(ExitCode::Clean));
    assert_eq!(
        end.results.as_deref().expect("record").result(),
        &record::result_pass()
    );
    let unknown = fixtures::outcome_unknown().current.expect("unknown");
    let outcome = unknown.outcome.as_ref().expect("outcome");
    assert!(unknown.folder.is_none() && outcome.exit.is_none());
    assert!(matches!(outcome.cause, EndCause::OutcomeUnknown(_)));
    assert_eq!(outcome.results, Err(ResultsError::NoRecord));
    let HistoryState::Ready(entries) = fixtures::history().history else {
        panic!("history")
    };
    assert!(matches!(
        entries[0].state,
        EntryState::Recorded {
            complete: true,
            exit: ExitCode::Clean
        }
    ));
    assert!(matches!(entries[1].state, EntryState::Unreadable(_)));
}
#[test]
fn hand_record_retains_every_verdict_field_and_the_record_line_source() {
    let result = fixtures::pass_results();
    let reference = record::events_pass();
    let expected = reference
        .iter()
        .filter_map(|event| match &event.body {
            EventBody::Verdict(v) => Some((event.n, event.source, v)),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert!(!expected.is_empty());
    assert_eq!(
        result
            .verdicts()
            .iter()
            .map(|v| (v.number, v.source, &v.judgement))
            .collect::<Vec<_>>(),
        expected
    );
    let ends = reference
        .iter()
        .filter_map(|event| match &event.body {
            EventBody::EndState(channel) => Some((event.n, event.source, channel)),
            _ => None,
        })
        .collect::<Vec<_>>();
    assert!(!ends.is_empty());
    assert_eq!(
        result
            .end_states()
            .iter()
            .map(|v| (v.number, v.source, &v.channel))
            .collect::<Vec<_>>(),
        ends
    );
    assert!(result.attachments().is_empty());
}
#[test]
fn frozen_aggregates_and_incomplete_record_are_independent_of_the_reader() {
    let scratch = hbs_testkit::scratch_dir("results-hand");
    let record_path = scratch.join("run.jsonl");
    let repo = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for (name, expected) in fixtures::REFERENCE_RESULTS {
        let (group, stem) = name.split_once('/').expect("case and name");
        let dir = match group {
            "s1" => "fixtures/s1/runs",
            "s2" => "fixtures/s2/runs",
            "demo" => "fixtures/s2/demo/runs",
            other => panic!("unknown case group {other}"),
        };
        fs::copy(
            repo.join(dir).join(format!("{stem}.run.jsonl")),
            &record_path,
        )
        .expect("frozen record");
        let folded = hbs_run_store::fold_run(&scratch).expect("folded reference");
        assert_eq!(folded.result, expected(), "{name}");
    }
    fs::write(&record_path, fixtures::INCOMPLETE_RECORD).expect("write header only");
    let folded = hbs_run_store::fold_run(&scratch).expect("partial header");
    assert!(!folded.result.complete);
    assert_eq!(hbs_record::exit_code(&folded.result), ExitCode::Unconfirmed);
    assert_eq!(folded.header.run, "example-incomplete");
    fs::remove_dir_all(scratch).expect("remove scratch record");
}
#[test]
fn hand_attachment_has_bad_number_and_source_despite_six_readable_bodies() {
    let lines = fixtures::MISMATCH_ATTACHMENT.lines().collect::<Vec<_>>();
    assert_eq!(lines.len(), 6);
    let first = hbs_wire::record::decode_line(lines[0], &hbs_schema::UnitTable::product())
        .expect("annotated line");
    assert_eq!(first.value.n, 7);
    assert_eq!(first.value.source, hbs_schema::Source::Bench);
    assert!(matches!(first.value.body, EventBody::Stream(_)));
    assert_ne!(first.value.source, hbs_schema::Source::Simulated);
}

#[gpui::test]
async fn publishing_a_fixture_notifies_subscribers_with_the_entity_snapshot(
    cx: &mut gpui::TestAppContext,
) {
    use futures::StreamExt;
    use gpui::AppContext;
    use hbs_runs::{Runs, RunsEvent};
    use std::sync::Arc;
    let runs = cx.new(Runs::new);
    let mut events = cx.events(&runs);
    runs.update(cx, |s, cx| fixtures::publish(s, fixtures::running(), cx));
    let Some(RunsEvent::Changed(published)) = events.next().await else {
        panic!("no run change")
    };
    assert!(Arc::ptr_eq(
        &published,
        &runs.read_with(cx, |s, _| s.snapshot())
    ));
    assert_eq!(published.as_ref(), &fixtures::running());
}
