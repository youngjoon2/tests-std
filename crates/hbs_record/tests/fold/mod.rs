//! `fold` on whole records: every scenario record against its hand-made result and exit,
//! every cut of a record before its tail, and one case of each error of section 6.1 of the
//! description document, the first problem from the start being the answer.

use hbs_record::fixtures::{events_pass, events_truncated, line_variants, result_truncated};
use hbs_record::{
    EndState, Event, EventBody, ExitCode, FaultKind, Flow, FoldError, LineOutcome, RECORD_VERSION,
    RECORD_VERSIONS_READ, ReadCause, exit_code, fold,
};
use hbs_schema::fixtures::{digest, step};
use hbs_schema::{ScopeSeg, Source, Verdict};

use crate::support::record::{
    confirm, done, end_state, enter, fault, file, header, header_of, header_version, in_body,
    in_setup, in_teardown, judged, leave, numbered, numbered_as, read, read_without_step, record,
    safe, wait,
};
use crate::support::scenarios;

/// FX-STOP raised the record version to 2, FX-GEN2 to 3 (judgment D-22: the header names every
/// procedure file the run used), FX-ASK1 to 4 (the person lines), 5 once for contract change P2-C
/// (CALC-N1: the origin `computed` and its inputs; LB-N: the bench layers of a bench run), 6 for
/// contract change SLOT-C (package SLOT-N2: a step's slot, ADR 0067), 7 for contract change P3-C2
/// (package P3-N3R: sessions, artifacts, secrets, ADR 0061 and 0062), and the fold reads versions
/// 1 to 6 as before. The slips it catches: a writer of an old version, a fold that no longer
/// reads the records of version 1 to 6, and a fold that reads a version it does not know.
#[test]
fn the_record_version_is_7_and_versions_1_to_6_are_still_read() {
    assert_eq!(RECORD_VERSION, 7);
    assert_eq!(RECORD_VERSIONS_READ, [1, 2, 3, 4, 5, 6, 7]);
    for version in RECORD_VERSIONS_READ {
        let folded = fold(&numbered(vec![header_version(version), EventBody::Tail])).unwrap();
        assert!(folded.complete && folded.tests.is_empty());
    }
    assert_eq!(
        fold(&numbered(vec![header_version(8), EventBody::Tail])),
        Err(FoldError::UnknownRecordVersion { record: 8 })
    );
}

/// Record version 5 (package LB-N, ADR 0057): a header names a bench run's shared and local bench
/// layers among its inputs and the layer of each device value; a header of version 1 to 4 has no
/// place for either (`Misplaced` at the header), and the same header without them folds as
/// before. Neither changes the result. The slips: a fold that refuses them in version 5, one that
/// takes them in a header of before, and one whose result depends on them.
#[test]
fn only_a_header_of_version_5_names_the_bench_layers() {
    use hbs_record::version5::DeviceLayers;
    use hbs_schema::BenchLayer;
    let with = |version: u32, inputs: &[hbs_record::InputKind], layer: bool| {
        let EventBody::Header(mut header) = header_version(version) else {
            panic!("header_version gives a header");
        };
        for (kind, letter) in inputs.iter().zip(['1', '2']) {
            header.inputs.push(hbs_record::InputRef {
                kind: *kind,
                path: format!("benches/{letter}.toml"),
                input: digest(letter),
            });
        }
        header.bench = Some(Box::new(hbs_record::BenchHeader {
            devices: vec![hbs_record::DeviceIdentity {
                device: "psu1".into(),
                state: hbs_record::IdentityLabel::NotDeclared,
                expected: Vec::new(),
                reported: hbs_record::IdentityReport::NoQuery,
                layer: layer.then_some(DeviceLayers {
                    address: Some(BenchLayer::Local),
                    ..DeviceLayers::default()
                }),
            }],
        }));
        numbered(vec![EventBody::Header(header), EventBody::Tail])
    };
    use hbs_record::InputKind::{Bench, BenchLocal};
    let plain = fold(&with(5, &[], false)).unwrap();
    for (inputs, layer) in [
        (&[Bench][..], false),
        (&[Bench, BenchLocal][..], false),
        (&[][..], true),
        (&[Bench, BenchLocal][..], true),
    ] {
        assert_eq!(fold(&with(5, inputs, layer)).unwrap(), plain);
        for version in [1, 2, 3, 4] {
            assert_eq!(
                fold(&with(version, inputs, layer)),
                Err(FoldError::Misplaced { n: 0 }),
                "{version} {inputs:?} {layer}"
            );
        }
    }
    for version in [1, 2, 3, 4] {
        assert!(fold(&with(version, &[], false)).is_ok(), "{version}");
    }
}

/// Judgment D-22: a header of version 3 names every procedure file the run used, so two or
/// more `procedure` inputs fold; a header of version 1 or 2 names at most the nearest layer's
/// one, so a second has no place in it (`Misplaced` at the header). The slips: a fold that
/// refuses the procedure files of version 3, and one that takes a version-2 header whose
/// procedure inputs a reader of that version would misread.
#[test]
fn only_a_header_of_version_3_names_more_than_one_procedure_file() {
    let with_procedures = |version: u32, count: usize| {
        let EventBody::Header(mut header) = header_version(version) else {
            panic!("header_version gives a header");
        };
        for letter in ['1', '2', '3'].into_iter().take(count) {
            header.inputs.push(hbs_record::InputRef {
                kind: hbs_record::InputKind::Procedure,
                path: format!("duts/{letter}.proc.hbt"),
                input: digest(letter),
            });
        }
        numbered(vec![EventBody::Header(header), EventBody::Tail])
    };
    for version in RECORD_VERSIONS_READ {
        for count in [0, 1] {
            assert!(
                fold(&with_procedures(version, count)).is_ok(),
                "{version} {count}"
            );
        }
    }
    assert!(fold(&with_procedures(3, 3)).unwrap().complete);
    for version in [1, 2] {
        assert_eq!(
            fold(&with_procedures(version, 2)),
            Err(FoldError::Misplaced { n: 0 }),
            "{version}"
        );
    }
}

/// FX-CLI5: a header of version 3 may say what each input's path is (`path_kinds`, read by
/// `Header::path_kind`); a header of version 1 or 2 has no such member, so one kind there is
/// `Misplaced` at the header, and the same header without it folds as before. An input without
/// a kind, or past the end of the list, has none. The slips: a fold that refuses the kinds of
/// version 3, one that takes them in a header of before (whose paths are all as received), and
/// a reader that gives one input's kind for another.
#[test]
fn only_a_header_of_version_3_says_what_its_paths_are() {
    use hbs_record::PathKind::{AsReceived, FromRoot};
    let with_kinds = |version: u32, kinds: Vec<Option<hbs_record::PathKind>>| {
        let EventBody::Header(mut header) = header_version(version) else {
            panic!("header_version gives a header");
        };
        header.inputs = ["tests/a.hbt", r"C:\EXAMPLE\b.toml", "tests/c.hbt"]
            .into_iter()
            .zip(['1', '2', '3'])
            .map(|(path, letter)| hbs_record::InputRef {
                kind: hbs_record::InputKind::Test,
                path: path.to_owned(),
                input: digest(letter),
            })
            .collect();
        header.path_kinds = kinds;
        header
    };
    let header = with_kinds(3, vec![Some(FromRoot), Some(AsReceived), None]);
    assert_eq!(header.path_kind(0), Some(FromRoot));
    assert_eq!(header.path_kind(1), Some(AsReceived));
    assert_eq!(header.path_kind(2), None);
    assert_eq!(header.path_kind(3), None);
    assert!(
        fold(&numbered(vec![EventBody::Header(header), EventBody::Tail]))
            .unwrap()
            .complete
    );
    for version in [1, 2] {
        for kind in [FromRoot, AsReceived] {
            let header = with_kinds(version, vec![None, Some(kind), None]);
            assert_eq!(
                fold(&numbered(vec![EventBody::Header(header), EventBody::Tail])),
                Err(FoldError::Misplaced { n: 0 }),
                "{version} {kind:?}"
            );
        }
        for kinds in [Vec::new(), vec![None, None, None]] {
            let header = with_kinds(version, kinds);
            assert!(
                fold(&numbered(vec![EventBody::Header(header), EventBody::Tail])).is_ok(),
                "{version}"
            );
        }
    }
}

/// Contract 59, 8 (package AIC-R): a header of version 4 may say who started the run
/// (`started_by`), a value this version reads or one kept as the member's text, and the fold
/// gives the same result and exit code with it as without it. A header of version 1 to 3 has no
/// such member: there it is `Misplaced` at the header whatever it holds, and the same header
/// without it folds as before. The slips: a fold that refuses the member of version 4, one that
/// takes it in a header of before, one whose verdicts, end or exit code change with it.
#[test]
fn only_a_header_of_version_4_says_who_started_the_run() {
    use hbs_record::started_by::{AgentApproval, AgentName, StartedBy, StartedByRecord};
    let read = StartedByRecord::Read(StartedBy::Agent {
        agent: AgentName::Claude,
        approval: AgentApproval::Asked,
    });
    let kept =
        StartedByRecord::Unrecognized("the text of a member this version does not read".into());
    let with = |version: u32, by: Option<StartedByRecord>| {
        let mut events = events_pass();
        let EventBody::Header(header) = &mut events[0].body else {
            panic!("a record starts with its header");
        };
        header.record = version;
        header.started_by = by;
        events
    };
    let plain = fold(&with(4, None)).unwrap();
    for by in [read, kept] {
        let folded = fold(&with(4, Some(by.clone()))).unwrap();
        assert_eq!(folded, plain, "{by:?}");
        assert_eq!(exit_code(&folded), exit_code(&plain), "{by:?}");
        for version in [1, 2, 3] {
            assert_eq!(
                fold(&with(version, Some(by.clone()))),
                Err(FoldError::Misplaced { n: 0 }),
                "{version} {by:?}"
            );
            assert_eq!(fold(&with(version, None)).as_ref(), Ok(&plain), "{version}");
        }
    }
}

#[test]
fn every_scenario_record_folds_to_its_result_and_exit() {
    for scenario in scenarios() {
        let folded = fold(&(scenario.events)());
        assert_eq!(folded, Ok((scenario.result)()), "{}", scenario.id);
        let Ok(result) = folded else {
            continue;
        };
        assert_eq!(exit_code(&result), (scenario.exit)(), "{}", scenario.id);
    }
}

#[test]
fn the_record_cut_before_its_tail_is_incomplete_and_4() {
    let folded = fold(&events_truncated());
    assert_eq!(folded, Ok(result_truncated()));
    let Ok(result) = folded else {
        return;
    };
    assert!(!result.complete);
    assert_eq!(exit_code(&result), ExitCode::Unconfirmed);
}

#[test]
fn every_cut_of_every_record_is_incomplete_and_4() {
    for scenario in scenarios() {
        let events = (scenario.events)();
        for cut in 1..events.len() {
            let kept = &events[..cut];
            let folded = fold(kept);
            let Ok(result) = folded else {
                panic!("{} cut at {cut}: {folded:?}", scenario.id);
            };
            assert!(!result.complete, "{} cut at {cut}", scenario.id);
            assert_eq!(
                exit_code(&result),
                ExitCode::Unconfirmed,
                "{} cut at {cut}",
                scenario.id
            );
            // A test entered and not left before the cut was never left: an error.
            let entered = kept
                .iter()
                .filter(|event| matches!(event.body, EventBody::Enter(_)))
                .count();
            let left = kept
                .iter()
                .filter(|event| matches!(event.body, EventBody::Leave(_)))
                .count();
            assert_eq!(result.tests.len(), entered, "{} cut at {cut}", scenario.id);
            if entered > left {
                let last = result.tests.last().map(|test| test.verdict);
                assert_eq!(last, Some(Verdict::Error), "{} cut at {cut}", scenario.id);
            }
        }
    }
}

/// The lines of `pass` with `change` applied to the line at `place`.
fn pass_with(place: usize, change: impl FnOnce(&mut Event)) -> Vec<Event> {
    let mut events = events_pass();
    change(&mut events[place]);
    events
}

#[test]
fn no_line_or_a_first_line_that_is_no_header_is_no_header() {
    assert_eq!(fold(&[]), Err(FoldError::NoHeader));
    // `pass` without its header, numbered again from 0.
    let bodies: Vec<EventBody> = events_pass()
        .into_iter()
        .skip(1)
        .map(|event| event.body)
        .collect();
    assert_eq!(fold(&numbered(bodies)), Err(FoldError::NoHeader));
    assert_eq!(
        fold(&numbered(vec![EventBody::Tail])),
        Err(FoldError::NoHeader)
    );
    // A header that is not first.
    assert_eq!(
        fold(&numbered(vec![enter(1), header(), EventBody::Tail])),
        Err(FoldError::NoHeader)
    );
}

#[test]
fn a_header_of_another_record_version_is_refused() {
    for version in [0, 8, u32::MAX] {
        assert_eq!(
            fold(&numbered(vec![header_version(version), EventBody::Tail])),
            Err(FoldError::UnknownRecordVersion { record: version })
        );
    }
    // Nothing else of such a record is read: not its numbers.
    let mut events = numbered(vec![header_version(8), EventBody::Tail]);
    events[0].n = 9;
    assert_eq!(
        fold(&events),
        Err(FoldError::UnknownRecordVersion { record: 8 })
    );
}

#[test]
fn a_line_without_the_number_of_its_place_is_out_of_order() {
    // A gap: line 7 is gone, so place 7 holds n 8.
    let mut gap = events_pass();
    gap.remove(7);
    assert_eq!(fold(&gap), Err(FoldError::OutOfOrder { n: 8 }));
    // Two lines swapped: place 3 holds n 4.
    let mut swapped = events_pass();
    swapped.swap(3, 4);
    assert_eq!(fold(&swapped), Err(FoldError::OutOfOrder { n: 4 }));
    // A number twice: place 6 holds n 5 again.
    let mut twice = events_pass();
    let again = twice[5].clone();
    twice.insert(6, again);
    assert_eq!(fold(&twice), Err(FoldError::OutOfOrder { n: 5 }));
    // The header's own number.
    assert_eq!(
        fold(&pass_with(0, |event| event.n = 1)),
        Err(FoldError::OutOfOrder { n: 1 })
    );
    // The last line.
    let last = events_pass().len() - 1;
    assert_eq!(
        fold(&pass_with(last, |event| event.n = 99)),
        Err(FoldError::OutOfOrder { n: 99 })
    );
}

#[test]
fn a_line_of_another_source_is_mixed_source() {
    let count = events_pass().len();
    for place in 0..count {
        assert_eq!(
            fold(&pass_with(place, |event| event.source = Source::Bench)),
            Err(FoldError::MixedSource { n: place as u64 }),
            "line {place}"
        );
    }
    // The header's target is the record's source: a bench header over simulated lines fails
    // on the header line itself.
    assert_eq!(
        fold(&numbered(vec![header_of(Source::Bench), EventBody::Tail])),
        Err(FoldError::MixedSource { n: 0 })
    );
    // Lines that all carry the target fold, whatever the target.
    let bench = fold(&numbered_as(
        Source::Bench,
        vec![header_of(Source::Bench), EventBody::Tail],
    ));
    assert_eq!(bench.map(|result| result.source), Ok(Source::Bench));
}

#[test]
fn a_line_after_the_tail_is_after_tail() {
    let mut extra = events_pass();
    let n = extra.len() as u64;
    extra.push(Event {
        n,
        source: Source::Simulated,
        body: end_state("1", EndState::Confirmed),
        redacted: None,
    });
    assert_eq!(fold(&extra), Err(FoldError::AfterTail { n }));
    let mut second_tail = events_pass();
    second_tail.push(Event {
        n,
        source: Source::Simulated,
        body: EventBody::Tail,
        redacted: None,
    });
    assert_eq!(fold(&second_tail), Err(FoldError::AfterTail { n }));
    // A tail in the middle.
    assert_eq!(
        fold(&numbered(vec![
            header(),
            EventBody::Tail,
            enter(1),
            leave(1, Flow::RanToEnd),
        ])),
        Err(FoldError::AfterTail { n: 2 })
    );
}

/// The place of the misplaced line when `lines` stand between the header and the tail, or
/// `None` when the record folds.
fn misplaced_at(lines: Vec<EventBody>) -> Option<u64> {
    match fold(&record(lines)) {
        Ok(_) => None,
        Err(FoldError::Misplaced { n }) => Some(n),
        Err(other) => panic!("not a placement error: {other:?}"),
    }
}

#[test]
fn a_second_header_is_misplaced() {
    assert_eq!(misplaced_at(vec![header()]), Some(1));
    assert_eq!(
        misplaced_at(vec![enter(1), leave(1, Flow::RanToEnd), header()]),
        Some(3)
    );
}

#[test]
fn an_enter_while_a_test_is_open_is_misplaced() {
    assert_eq!(misplaced_at(vec![enter(1), enter(2)]), Some(2));
    assert_eq!(misplaced_at(vec![enter(1), enter(1)]), Some(2));
    // After the leave the next test may enter.
    assert_eq!(
        misplaced_at(vec![
            enter(1),
            leave(1, Flow::RanToEnd),
            enter(2),
            leave(2, Flow::RanToEnd),
        ]),
        None
    );
}

#[test]
fn a_leave_without_its_open_test_is_misplaced() {
    assert_eq!(misplaced_at(vec![leave(1, Flow::RanToEnd)]), Some(1));
    assert_eq!(
        misplaced_at(vec![enter(1), leave(2, Flow::RanToEnd)]),
        Some(2)
    );
    assert_eq!(
        misplaced_at(vec![
            enter(1),
            leave(1, Flow::RanToEnd),
            leave(1, Flow::RanToEnd),
        ]),
        Some(3)
    );
    // A leave whose step names the same test line in another file.
    let EventBody::Leave(mut other_file) = leave(1, Flow::RanToEnd) else {
        panic!("leave() gives a leave line");
    };
    other_file.step.input = digest('8');
    assert_eq!(
        misplaced_at(vec![enter(1), EventBody::Leave(other_file)]),
        Some(2)
    );
}

/// One line of each kind that has a step, at `step`.
fn stepped_lines(step: hbs_schema::StepRef) -> Vec<EventBody> {
    vec![
        done(step.clone()),
        read(step.clone(), ReadCause::Line, LineOutcome::Done),
        read(step.clone(), ReadCause::Window, LineOutcome::Done),
        read(step.clone(), ReadCause::Precondition, LineOutcome::Done),
        wait(step.clone(), 0),
        judged(step, Verdict::Pass),
    ]
}

#[test]
fn a_line_with_a_step_outside_the_open_test_is_misplaced() {
    for line in stepped_lines(in_body(1, 1)) {
        // No test is open yet, or any more.
        assert_eq!(misplaced_at(vec![line.clone()]), Some(1), "{line:?}");
        assert_eq!(
            misplaced_at(vec![enter(1), leave(1, Flow::RanToEnd), line.clone()]),
            Some(3),
            "{line:?}"
        );
        // Inside its own test it has its place.
        assert_eq!(
            misplaced_at(vec![enter(1), line.clone(), leave(1, Flow::RanToEnd)]),
            None,
            "{line:?}"
        );
    }
    let foreign_steps = [
        // Another test of the file: its body, its setup, its teardown.
        in_body(2, 1),
        in_setup(2, 1),
        in_teardown(2, 1),
        // The same path in another file.
        step(&digest('8'), 11, &[ScopeSeg::File, ScopeSeg::Test(1)]),
        // Paths that are not the test's path followed by nothing, `setup` or `teardown`.
        step(&file(), 11, &[ScopeSeg::File]),
        step(&file(), 11, &[ScopeSeg::Test(1)]),
        step(
            &file(),
            11,
            &[
                ScopeSeg::File,
                ScopeSeg::Test(1),
                ScopeSeg::Setup,
                ScopeSeg::Setup,
            ],
        ),
        step(
            &file(),
            11,
            &[
                ScopeSeg::File,
                ScopeSeg::Test(1),
                ScopeSeg::Teardown,
                ScopeSeg::Setup,
            ],
        ),
        step(
            &file(),
            11,
            &[ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::File],
        ),
    ];
    for foreign in foreign_steps {
        for line in stepped_lines(foreign.clone()) {
            assert_eq!(
                misplaced_at(vec![enter(1), line.clone(), leave(1, Flow::RanToEnd)]),
                Some(2),
                "{foreign:?}: {line:?}"
            );
        }
    }
}

#[test]
fn a_read_without_a_step_is_only_the_confirm_read() {
    for cause in [ReadCause::Line, ReadCause::Window, ReadCause::Precondition] {
        let line = read_without_step(cause, LineOutcome::Done);
        assert_eq!(misplaced_at(vec![line.clone()]), Some(1), "{cause:?}");
        assert_eq!(
            misplaced_at(vec![enter(1), line, leave(1, Flow::RanToEnd)]),
            Some(2),
            "{cause:?}"
        );
    }
    // The confirm read with a step, inside or outside a test.
    let stepped = read(in_body(1, 1), ReadCause::SafeConfirm, LineOutcome::Done);
    assert_eq!(misplaced_at(vec![stepped.clone()]), Some(1));
    assert_eq!(
        misplaced_at(vec![enter(1), stepped, leave(1, Flow::RanToEnd)]),
        Some(2)
    );
    assert_eq!(misplaced_at(vec![confirm(LineOutcome::Done)]), None);
}

#[test]
fn the_lines_of_the_run_have_a_place_anywhere_after_the_header() {
    let run_lines = || {
        vec![
            fault(FaultKind::OpenFailed),
            safe(LineOutcome::Done),
            confirm(LineOutcome::Done),
            end_state("1", EndState::Confirmed),
        ]
    };
    let mut inside = vec![enter(1)];
    inside.extend(run_lines());
    inside.push(leave(1, Flow::RanToEnd));
    assert_eq!(misplaced_at(inside), None);
    assert_eq!(misplaced_at(run_lines()), None);
}

#[test]
fn the_variant_lines_are_no_record() {
    // Each variant line stands alone: line 9 is an action while no test is open.
    assert_eq!(fold(&line_variants()), Err(FoldError::Misplaced { n: 9 }));
}

#[test]
fn the_first_problem_from_the_start_is_the_answer() {
    // A wrong source at 5 before a wrong number at 10.
    let mut events = events_pass();
    events[5].source = Source::Bench;
    events[10].n = 77;
    assert_eq!(fold(&events), Err(FoldError::MixedSource { n: 5 }));
    // A misplaced line at 1 before a wrong source at 3.
    let mut events = record(vec![wait(in_body(1, 1), 0), enter(1), enter(2)]);
    events[3].source = Source::Bench;
    assert_eq!(fold(&events), Err(FoldError::Misplaced { n: 1 }));
    // On one line the checks go in the order of the table of section 6.1: number, source,
    // tail, place.
    let mut events = record(vec![wait(in_body(1, 1), 0)]);
    events[1].n = 5;
    events[1].source = Source::Bench;
    assert_eq!(fold(&events), Err(FoldError::OutOfOrder { n: 5 }));
    let mut events = record(vec![wait(in_body(1, 1), 0)]);
    events[1].source = Source::Bench;
    assert_eq!(fold(&events), Err(FoldError::MixedSource { n: 1 }));
    let mut after = events_pass();
    let n = after.len() as u64;
    after.push(Event {
        n,
        source: Source::Bench,
        body: wait(in_body(1, 1), 0),
        redacted: None,
    });
    assert_eq!(fold(&after), Err(FoldError::MixedSource { n }));
    after[n as usize].source = Source::Simulated;
    assert_eq!(fold(&after), Err(FoldError::AfterTail { n }));
}
