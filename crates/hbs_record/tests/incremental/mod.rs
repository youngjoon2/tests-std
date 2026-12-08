//! Contract 53: one fold, finite input, state observations and no retained event payload.

mod memory;
use crate::support::record::*;
use hbs_record::*;
use hbs_schema::{ClockName, Detail, Nanos, Source, Verdict};

fn streamed(events: &[Event]) -> Result<RunResult, FoldError> {
    let (first, rest) = events.split_first().ok_or(FoldError::NoHeader)?;
    let mut folder = RecordFold::new(first)?;
    for event in rest {
        folder.push(event)?;
    }
    folder.finish()
}

/// Catches an incremental path dropping facts or handling EOF/errors differently from slices.
#[test]
fn every_reference_and_every_prefix_has_the_same_streamed_result() {
    let mut records: Vec<_> = crate::support::scenarios()
        .into_iter()
        .map(|s| (s.events)())
        .collect();
    records.extend([
        fixtures::events_s1_boot(),
        fixtures::events_s2_flash(),
        fixtures::events_s3_cycle(),
        fixtures::events_suite(),
        fixtures::events_pair(),
        fixtures::events_stream_faults(),
        fixtures::events_demo_fan(),
        fixtures::events_demo_fan_limit(),
        fixtures::events_s3_limit_static(),
        fixtures::events_s3_demo_fan_limit(),
        fixtures::events_truncated(),
    ]);
    for events in records {
        for end in 0..=events.len() {
            assert_eq!(streamed(&events[..end]), fold(&events[..end]));
        }
    }
    // Fixed seeds also include malformed order/source/placement, not just completed records.
    for mut seed in [0u64, 1, u64::MAX, 0xa0b8_c9d7_e6f5_4102] {
        for _ in 0..256 {
            let mut events = vec![fixtures::events_pass().remove(0)];
            let mut variants = fixtures::line_variants_c();
            for n in 1..20 {
                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                let mut event = variants[(seed as usize) % variants.len()].clone();
                event.n = if seed & 31 == 0 { n + 1 } else { n };
                events.push(event);
            }
            variants.clear();
            assert_eq!(streamed(&events), fold(&events));
        }
    }
}

/// Catches a state observation becoming a verdict, failed metadata becoming a refusal,
/// or journal faults being ignored.
#[test]
fn stage_three_facts_and_old_refusals_keep_their_declared_effects() {
    let baseline = fold(&fixtures::events_pass()).unwrap();
    for variant in fixtures::line_variants_c() {
        let mut events = fixtures::events_pass();
        let mut expected = baseline.clone();
        match variant.body {
            EventBody::Header(mut header) => {
                header.target = Source::Simulated;
                expected.rehearsal = header.arming.as_ref().is_some_and(|arm| arm.rehearsal);
                events[0].body = EventBody::Header(header);
            }
            EventBody::Arm(_)
            | EventBody::Pause(_)
            | EventBody::Ladder(_)
            | EventBody::Connection(_)
            | EventBody::ControlLost(ControlLostEvent {
                step: None,
                engine_release: None,
                ..
            })
            | EventBody::JournalFailure(_)
            | EventBody::Safe(_)
            | EventBody::Stream(_) => {
                expected.control_lost = matches!(variant.body, EventBody::ControlLost(_));
                events.insert(
                    1,
                    Event {
                        n: 0,
                        source: Source::Simulated,
                        body: variant.body,
                        redacted: None,
                    },
                );
            }
            _ => continue,
        }
        for (n, event) in events.iter_mut().enumerate() {
            event.n = n as u64;
        }
        assert_eq!(fold(&events).unwrap(), expected);
        assert_eq!(streamed(&events).unwrap(), expected);
        if expected.control_lost {
            assert_eq!(exit_code(&expected), ExitCode::Errored);
        }
    }
    for events in [
        fixtures::events_s3_limit_static(),
        fixtures::events_limit_static(),
    ] {
        let result = streamed(&events).unwrap();
        assert!(result.refused);
        assert_eq!(exit_code(&result), ExitCode::Errored);
    }
    let events = record(vec![fault(FaultKind::JournalWriteFailed)]);
    assert_eq!(
        streamed(&events).unwrap().faults,
        [FaultKind::JournalWriteFailed]
    );
}

/// Catches missing node errors, fake verdict lines/checks and teardown errors promoted to body.
#[test]
fn node_errors_change_their_scope_without_fabricating_checks() {
    for (step, phase, verdict, setup_failed, cleanup_failed) in [
        (in_body(1, 1), NodePhase::Wait, Verdict::Error, false, false),
        (
            in_setup(1, 1),
            NodePhase::Repeat,
            Verdict::Error,
            true,
            false,
        ),
        (
            in_teardown(1, 1),
            NodePhase::Teardown,
            Verdict::NoVerdict,
            false,
            true,
        ),
    ] {
        let error = EventBody::NodeError(NodeErrorEvent {
            step,
            phase,
            cause: Detail {
                kind: "example".into(),
                text: Some("kept".into()),
            },
            value: None,
        });
        let events = record(vec![
            enter(1),
            error.clone(),
            leave(1, Flow::StoppedOnError),
        ]);
        let result = streamed(&events).unwrap();
        let test = &result.tests[0];
        assert_eq!(
            (
                test.verdict,
                test.checks,
                test.setup_failed,
                test.cleanup_failed
            ),
            (verdict, 0, setup_failed, cleanup_failed)
        );
        assert!(test.lines.is_empty());
        assert_eq!(
            streamed(&record(vec![error])),
            Err(FoldError::Misplaced { n: 1 })
        );
    }
}

#[test]
fn a_failed_capture_start_keeps_the_setup_or_teardown_position_and_cause() {
    use hbs_schema::fixtures::name;
    for (step, verdict, exit, cleanup) in [
        (in_setup(1, 1), Verdict::Error, ExitCode::Errored, false),
        (in_teardown(1, 1), Verdict::NoVerdict, ExitCode::Clean, true),
    ] {
        let start = EventBody::Resource(ResourceEvent {
            step: Some(step.clone()),
            op: ResourceOp::Start,
            handle: name("log"),
            reading: Some((name("uart"), name("capture"))),
            outcome: ResourceOutcome::Failed,
            engine_release: false,
            path: None,
            items: None,
            detail: Some(Detail {
                kind: "capture_refused".into(),
                text: Some("hand refusal".into()),
            }),
            session: None,
        });
        let result = streamed(&record(vec![
            enter(1),
            start,
            leave(1, Flow::StoppedOnError),
        ]))
        .unwrap();
        let test = &result.tests[0];
        assert_eq!(
            (
                test.verdict,
                test.checks,
                test.setup_failed,
                test.cleanup_failed
            ),
            (verdict, 0, !cleanup, cleanup)
        );
        assert_eq!(exit_code(&result), exit);
        if cleanup {
            assert_eq!(result.cleanup_failures.len(), 1);
            let reason = &result.cleanup_failures[0];
            assert_eq!(
                (reason.step.as_ref(), reason.kind.as_str(), reason.n),
                (Some(&step), "capture_refused", 2)
            );
        } else {
            assert!(result.cleanup_failures.is_empty());
        }
    }
}

/// Catches dropping file-root children/lines, passing an unfinished root or overwriting a root.
#[test]
fn file_roots_keep_nested_results_and_cannot_be_silently_replaced() {
    let mut source = fixtures::events_suite();
    let opening = source
        .iter()
        .find_map(|event| match &event.body {
            EventBody::Enter(enter) if enter.scope == ScopeKind::FileSetup => Some(enter.clone()),
            _ => None,
        })
        .unwrap();
    let mut child = opening.clone();
    child.scope = ScopeKind::Step;
    child.title = Some("example".into());
    child.step.path.push(hbs_schema::ScopeSeg::Step(1));
    let end = |entered: &Enter| {
        EventBody::Leave(Leave {
            step: entered.step.clone(),
            scope: entered.scope,
            flow: Flow::RanToEnd,
            at: Nanos(0),
            clock: ClockName::Virtual,
            reason: None,
        })
    };
    let events = record(vec![
        EventBody::Enter(opening.clone()),
        judged(opening.step.clone(), Verdict::Pass),
        EventBody::Enter(child.clone()),
        EventBody::NodeError(NodeErrorEvent {
            step: child.step.clone(),
            phase: NodePhase::ForEach,
            cause: Detail {
                kind: "example".into(),
                text: None,
            },
            value: None,
        }),
        end(&child),
        end(&opening),
    ]);
    let result = streamed(&events).unwrap();
    let root = result.files[0].setup.as_ref().unwrap();
    assert_eq!(root.verdict, Verdict::Error);
    assert_eq!(root.lines.len(), 1);
    assert_eq!(root.children.len(), 1);
    assert_eq!(root.children[0].verdict, Verdict::Error);
    assert!(root.children[0].lines.is_empty());
    assert!(result.files[0].setup_failed);
    assert!(result.files[0].teardown.is_none());
    assert!(result.tests.is_empty());
    let duplicate = record(vec![
        EventBody::Enter(opening.clone()),
        end(&opening),
        EventBody::Enter(opening.clone()),
    ]);
    let repeated = streamed(&duplicate).unwrap().files;
    assert_eq!(repeated.len(), 2);
    assert_eq!(
        repeated[0].setup.as_ref().unwrap().verdict,
        Verdict::NoVerdict
    );
    assert_eq!(repeated[1].setup.as_ref().unwrap().verdict, Verdict::Error);
    let nested = record(vec![
        EventBody::Enter(opening.clone()),
        EventBody::Enter(opening.clone()),
    ]);
    assert_eq!(streamed(&nested), Err(FoldError::Misplaced { n: 2 }));
    source.truncate(1);
    source.push(Event {
        n: 1,
        source: Source::Simulated,
        body: EventBody::Enter(opening),
        redacted: None,
    });
    let incomplete = streamed(&source).unwrap();
    assert!(!incomplete.complete);
    assert_eq!(
        incomplete.files[0].setup.as_ref().unwrap().verdict,
        Verdict::Error
    );
}

/// Catches giving a refusal priority over an unconfirmed end on either source.
#[test]
fn unconfirmed_end_states_take_priority_over_all_other_exit_causes() {
    for state in [
        EndState::Confirmed,
        EndState::Commanded,
        EndState::Failed,
        EndState::Unknown,
    ] {
        for (source, rehearsal) in [
            (Source::Bench, false),
            (Source::Simulated, false),
            (Source::Simulated, true),
        ] {
            let mut result = fixtures::result_pass();
            result.source = source;
            result.rehearsal = rehearsal;
            result.end_states[0].state = state;
            for refused in [false, true] {
                result.refused = refused;
                let expected =
                    if state != EndState::Confirmed && (source == Source::Bench || rehearsal) {
                        ExitCode::Unconfirmed
                    } else if refused || state != EndState::Confirmed {
                        ExitCode::Errored
                    } else {
                        ExitCode::Clean
                    };
                assert_eq!(exit_code(&result), expected);
            }
        }
    }
}

/// Catches off-by-one limits and recovery after a bad line that fabricates a valid partial result.
#[test]
fn the_millionth_line_is_allowed_and_any_error_is_terminal() {
    let header = fixtures::events_pass().remove(0);
    let mut stream = RecordFold::new(&header).unwrap();
    let mut event = Event {
        n: 0,
        source: Source::Simulated,
        body: EventBody::ControlLost(ControlLostEvent {
            engine_release: None,
            reason: ControlLoss::Eof,
            step: None,
            at: Nanos(0),
            clock: ClockName::Engine,
        }),
        redacted: None,
    };
    for n in 1..MAX_RECORD_LINES {
        event.n = n;
        stream.push(&event).unwrap();
    }
    event.n = MAX_RECORD_LINES;
    let expected = FoldError::TooManyLines {
        n: event.n,
        limit: MAX_RECORD_LINES,
    };
    assert_eq!(stream.push(&event), Err(expected.clone()));
    event.n = 1;
    assert_eq!(stream.push(&event), Err(expected.clone()));
    assert_eq!(stream.finish(), Err(expected));
    let mut stream = RecordFold::new(&header).unwrap();
    event.n = 7;
    assert_eq!(stream.push(&event), Err(FoldError::OutOfOrder { n: 7 }));
    event.n = 1;
    assert_eq!(stream.push(&event), Err(FoldError::OutOfOrder { n: 7 }));
    assert_eq!(stream.finish(), Err(FoldError::OutOfOrder { n: 7 }));
}
