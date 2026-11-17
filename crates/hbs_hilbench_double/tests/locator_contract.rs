//! P4 / HC-236..240 independent contract expectations against the real double exe.
#![allow(clippy::expect_used)]
#[path = "support/bounded.rs"]
mod bounded;
#[path = "support/directory.rs"]
mod directory;
use bounded::block_on;
use futures::{Future, Stream, StreamExt, future::poll_fn};
use hbs_hilbench::*;
use std::{fs, path::PathBuf, task::Poll};

struct Double {
    root: PathBuf,
    exe: PathBuf,
}
impl Double {
    fn new(scenario: &str) -> Self {
        let root = directory::new("locator-contract");
        let exe = root.join(format!("hbs_hilbench_double-{scenario}.exe"));
        fs::copy(env!("CARGO_BIN_EXE_hbs_hilbench_double"), &exe).expect("copy own double");
        Self { root, exe }
    }
    fn caps(&self) -> Capabilities {
        let Reply::Capabilities(caps) = block_on(
            Request::new(
                Some(self.exe.clone()),
                self.root.clone(),
                Query::Capabilities,
            )
            .expect("request")
            .execute(),
        )
        .expect("CLI capabilities") else {
            panic!()
        };
        caps
    }
    fn request(&self) -> SessionRequest {
        SessionRequest::new(Some(self.exe.clone()), self.root.clone()).expect("request")
    }
    fn input(&self) -> MockRun {
        MockRun {
            script: self.root.join("Fake.csv"),
            bench_config: None,
            elf_path: None,
            report: None,
        }
    }
}
impl Drop for Double {
    fn drop(&mut self) {
        if !std::thread::panicking() {
            fs::remove_dir_all(&self.root).expect("remove own completed fixture");
        }
    }
}
async fn drive<S: Stream + Unpin, F: Future>(events: &mut S, future: F) -> F::Output {
    futures::pin_mut!(future);
    poll_fn(|cx| {
        loop {
            if let Poll::Ready(value) = future.as_mut().poll(cx) {
                return Poll::Ready(value);
            }
            match events.poll_next_unpin(cx) {
                Poll::Ready(Some(_)) => {}
                _ => return Poll::Pending,
            }
        }
    })
    .await
}
fn id() -> JobId {
    JobId::from_saved("placeholder-job-id".into())
}
struct Observations {
    availability: SourceLocatorAvailability,
    inspect: InspectResponse,
    progress: Vec<JobResponse<JobRecord, GetJobOutcome>>,
    summary: JobResponse<SummaryRecord, SummaryOutcome>,
    events: JobResponse<DebugRecord, DebugEventsOutcome>,
}
fn observe(scenario: &str) -> Observations {
    let d = Double::new(scenario);
    let caps = d.caps();
    let availability = SourceLocatorAvailability::assess(&caps);
    let (mut session, mut events) = block_on(d.request().connect()).expect("connect");
    block_on(drive(&mut events, session.prepare())).expect("prepare");
    let inspect = block_on(drive(
        &mut events,
        session.inspect(d.root.join("Fake.csv")).expect("inspect"),
    ));
    let start = block_on(drive(
        &mut events,
        session.start_mock(d.input()).expect("start"),
    ));
    assert!(matches!(start.outcome, StartOutcome::Started(_)));
    let progress: Vec<_> = (0..3)
        .map(|_| block_on(drive(&mut events, session.get_job(id()).expect("get"))))
        .collect();
    let GetJobOutcome::Snapshot(terminal) = &progress[2].outcome else {
        panic!()
    };
    assert!(terminal.status.is_terminal());
    let summary = block_on(drive(
        &mut events,
        session.result_summary(terminal).expect("summary"),
    ));
    block_on(drive(&mut events, session.close())).expect("close regular process");

    let (mut session, mut stream) = block_on(d.request().connect()).expect("connect debug");
    block_on(drive(&mut stream, session.prepare())).expect("prepare debug");
    let start = block_on(drive(
        &mut stream,
        session
            .start_debug_mock(
                &caps,
                d.input(),
                DebugOptions {
                    pause_on_entry: false,
                    breakpoints: vec![],
                },
            )
            .expect("debug start"),
    ));
    assert!(matches!(start.outcome, StartOutcome::Started(_)));
    block_on(drive(
        &mut stream,
        session.get_job(id()).expect("advance one fake slot"),
    ));
    let events = block_on(drive(
        &mut stream,
        session
            .debug_events(
                &caps,
                id(),
                DebugEventsRequest {
                    after_seq: DebugNumber::new(0),
                    limit: None,
                    wait_ms: None,
                },
            )
            .expect("events"),
    ));
    block_on(drive(&mut stream, session.close())).expect("close debug process");
    Observations {
        availability,
        inspect,
        progress,
        summary,
        events,
    }
}
fn assert_hash(source: &SourceLocatorData) {
    assert_eq!(
        source.script_sha256.as_ref().expect("fake hash").as_str(),
        "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"
    );
}
fn assert_proposal(rows: &[Contract], specific: &str) {
    for id in ["HC-181", "HC-236", specific] {
        assert!(
            rows.iter()
                .any(|r| r.id == id && r.status == ContractStatus::ProposedUnverified)
        );
    }
}

#[test]
fn advertised_places_read_fixed_fake_values_from_actual_executable() {
    if bounded::supervise() {
        return;
    }
    for scenario in [
        "inspect-locator",
        "job-locator",
        "job-debug-locator",
        "locator-all",
    ] {
        let o = observe(scenario);
        let a = &o.availability;
        let inspect = a.read_inspection(o.inspect.response.as_ref().expect("inspect response"));
        let enabled = scenario == "inspect-locator" || scenario == "locator-all";
        assert_eq!(inspect.source.is_some(), enabled);
        if let Some(source) = inspect.source {
            assert_hash(&source);
            assert_eq!(source.source_lines[0], None);
            assert_eq!(source.source_lines[1].as_ref().expect("line").as_str(), "5");
            assert_proposal(&inspect.contracts, "HC-237");
            let InspectOutcome::Inspection(i) = inspect.outcome else {
                panic!()
            };
            let InspectDiagnostic::Location(l) = &i.errors[1] else {
                panic!()
            };
            assert_eq!(l.line.as_deref(), Some("7"));
        }
        for (index, response) in o.progress.iter().enumerate() {
            let read = a.read_progress(response.response.as_ref().expect("get response"), &id());
            assert_eq!(
                read.source.is_some(),
                scenario == "job-locator" || scenario == "locator-all"
            );
            if let Some(source) = read.source {
                assert_hash(&source);
                assert_eq!(
                    source.source_lines[0].as_ref().map(SourceLine::as_str),
                    [Some("11"), Some("12"), None][index]
                );
                assert_proposal(&read.contracts, "HC-238");
            }
        }
        let summary = a.read_summary(
            o.summary.response.as_ref().expect("summary response"),
            &o.summary.request.observed_job,
        );
        assert_hash(summary.source.as_ref().expect("results always advertised"));
        assert_proposal(&summary.contracts, "HC-240");
        let events = a.read_events(
            o.events.response.as_ref().expect("events response"),
            &DebugNumber::new(0),
        );
        assert_eq!(
            events.source.is_some(),
            scenario == "job-debug-locator" || scenario == "locator-all"
        );
        if let Some(source) = events.source {
            assert_hash(&source);
            assert_eq!(
                source
                    .source_lines
                    .iter()
                    .map(|l| l.as_ref().map(SourceLine::as_str))
                    .collect::<Vec<_>>(),
                [None, Some("21"), Some("21"), None]
            );
            assert_proposal(&events.contracts, "HC-239");
            let DebugEventsOutcome::Events(page) = events.outcome else {
                panic!()
            };
            assert_eq!(page.events[1].slot().expect("slot").sequence.as_str(), "1");
        }
    }
}

#[test]
fn capability_injections_disable_all_places_with_separate_reasons() {
    if bounded::supervise() {
        return;
    }
    for scenario in [
        "normal",
        "locator-not-object",
        "locator-missing",
        "locator-duplicate",
        "locator-type",
        "locator-schema",
    ] {
        let d = Double::new(scenario);
        let a = SourceLocatorAvailability::assess(&d.caps());
        match (scenario, a.result.as_ref().expect_err("unavailable")) {
            ("normal", SourceLocatorUnavailable::CapabilityAbsent)
            | ("locator-not-object", SourceLocatorUnavailable::NotObject)
            | ("locator-missing", SourceLocatorUnavailable::Missing(_))
            | ("locator-duplicate", SourceLocatorUnavailable::DuplicateKey(_))
            | ("locator-type", SourceLocatorUnavailable::WrongType { .. })
            | ("locator-schema", SourceLocatorUnavailable::UnknownSchema(_)) => {}
            other => panic!("{other:?}"),
        }
        for place in [
            SourceLocatorPlace::Inspect,
            SourceLocatorPlace::Progress,
            SourceLocatorPlace::Events,
            SourceLocatorPlace::Results,
        ] {
            assert!(a.at(place).is_err());
        }
        assert_eq!(a.raw.is_some(), scenario != "normal");
    }
}

#[test]
fn partial_advertisement_keeps_unadvertised_opaque_keys_and_legacy_results() {
    if bounded::supervise() {
        return;
    }
    let o = observe("locator-partial");
    let a = &o.availability;
    assert_eq!(
        a.result.as_ref().expect("partial").attached,
        ["inspect", "placeholder-future"]
    );
    assert!(
        a.read_inspection(o.inspect.response.as_ref().expect("inspect"))
            .source
            .is_some()
    );
    let m = o.progress[0].response.as_ref().expect("progress");
    let read = a.read_progress(m, &id());
    assert!(read.source.is_none());
    assert_eq!(
        format!("{:?}", read.outcome),
        format!("{:?}", o.progress[0].outcome)
    );
    assert_eq!(read.response.raw(), m.raw());
    let GetJobOutcome::Snapshot(snapshot) = read.outcome else {
        panic!()
    };
    assert!(
        snapshot
            .data
            .as_str()
            .contains(r#""source_line":{"placeholder-row":null}"#)
    );
    assert_eq!(snapshot.progress.row_reference(), Some(("007", "3")));
    let m = o.events.response.as_ref().expect("events");
    let read = a.read_events(m, &DebugNumber::new(0));
    assert!(read.source.is_none());
    assert_eq!(
        format!("{:?}", read.outcome),
        format!("{:?}", o.events.outcome)
    );
    let DebugEventsOutcome::Events(page) = read.outcome else {
        panic!()
    };
    assert_eq!(
        page.events[1]
            .source_line
            .as_ref()
            .expect("opaque")
            .as_str(),
        r#"{"placeholder-row":null}"#
    );
    let read = a.read_summary(
        o.summary.response.as_ref().expect("summary"),
        &o.summary.request.observed_job,
    );
    assert!(read.source.is_none());
    assert_eq!(
        format!("{:?}", read.outcome),
        format!("{:?}", o.summary.outcome)
    );
    let SummaryOutcome::Summary(summary) = read.outcome else {
        panic!()
    };
    assert!(
        summary
            .facts
            .data
            .as_str()
            .contains(r#""script_sha256":{"placeholder-hash":null}"#)
    );
}

#[test]
fn malformed_value_injections_fail_whole_responses_and_preserve_originals() {
    if bounded::supervise() {
        return;
    }
    for scenario in [
        "locator-line-zero",
        "locator-line-negative",
        "locator-line-string",
        "locator-hash-uppercase",
        "locator-hash-short",
    ] {
        let o = observe(scenario);
        let a = &o.availability;
        let m = o.inspect.response.as_ref().expect("inspect");
        let read = a.read_inspection(m);
        assert!(matches!(
            read.outcome,
            InspectOutcome::Invalid(ErrorKind::Shape { .. })
        ));
        assert!(read.source.is_none());
        assert_eq!(read.response.raw(), m.raw());
        assert_proposal(&read.contracts, "HC-237");
        let read = a.read_progress(o.progress[0].response.as_ref().expect("progress"), &id());
        assert!(matches!(
            read.outcome,
            GetJobOutcome::Failed(JobFailure::Invalid(ErrorKind::Shape { .. }))
        ));
        assert!(read.source.is_none());
        assert_proposal(&read.contracts, "HC-238");
        let read = a.read_events(
            o.events.response.as_ref().expect("events"),
            &DebugNumber::new(0),
        );
        assert!(matches!(
            read.outcome,
            DebugEventsOutcome::Failed(JobFailure::Invalid(ErrorKind::Shape { .. }))
        ));
        assert!(read.source.is_none());
        assert_proposal(&read.contracts, "HC-239");
        let read = a.read_summary(
            o.summary.response.as_ref().expect("summary"),
            &o.summary.request.observed_job,
        );
        assert_proposal(&read.contracts, "HC-240");
        if scenario.contains("hash") {
            assert!(matches!(
                read.outcome,
                SummaryOutcome::Failed(JobFailure::Invalid(ErrorKind::Shape { .. }))
            ));
            assert!(read.source.is_none());
        } else {
            assert_hash(read.source.as_ref().expect("hash valid"));
        }
    }
}
