//! The record forms of contract 29c that package S2-C3 row j0 added (`hbs_record.md` 18): the
//! spellings of the new labels and refusals, and how the fold takes each new form (S2-N11
//! folds the identity read and the refused read). Each case is a hand-built line in an
//! otherwise stage-1 record.

use hbs_record::{
    ActionOutcome, EventBody, ExitCode, FaultKind, IdentityCause, IdentityNote, ImageCause,
    LineOutcome, PreconditionCause, PreflightRefusal, ReadCause, RefusalError, RefusalStage,
    Refused, RefusedPlace, RegionNote, SafeNothing, SafePlanEvent, UnfitArg, exit_code, fold,
};
use hbs_schema::fixtures::name;
use hbs_schema::{AddressRange, Value, Verdict};
use hbs_text::{ByteRange, Position};

use crate::support::record::{
    act, enter, fault, file, in_body, judged, leave, read, record, refusals,
};

/// One refusal of each kind row j0 added, in the order of `RefusalError`.
fn added_refusals() -> Vec<RefusalError> {
    vec![
        RefusalError::GroupNotOffered {
            group: name("flash"),
        },
        RefusalError::OutsideRegion(vec![RegionNote {
            from: "arg:image".to_owned(),
            range: AddressRange {
                first: 0x0810_0000,
                last: 0x0810_00FF,
            },
        }]),
        RefusalError::ImageUnavailable {
            from: "arg:image".to_owned(),
            image: Some(name("app")),
            cause: ImageCause::Missing,
        },
        RefusalError::IdentityMismatch(Box::new(IdentityNote {
            check: 1,
            field: name("read32"),
            expected: vec![Value::Int(0xEC0A_0001).into()],
            got: Value::Int(0xEC0A_0002).into(),
        })),
        RefusalError::IdentityUnverified {
            check: 1,
            cause: IdentityCause::NotKnown,
        },
    ]
}

/// The spelling of each refusal row j0 added is its own, and no refusal of the stage-1 table
/// shares it.
/// Catches: a new refusal spelled like another one (two refusals the record cannot tell
/// apart), a spelling that drifts from the document's table.
#[test]
fn each_added_refusal_has_its_own_spelling() {
    let spelled: Vec<&str> = added_refusals().iter().map(RefusalError::as_str).collect();
    assert_eq!(
        spelled,
        [
            "group_not_offered",
            "outside_region",
            "image_unavailable",
            "identity_mismatch",
            "identity_unverified",
        ]
    );
    let mut every: Vec<&str> = refusals().iter().map(RefusalError::as_str).collect();
    every.extend(spelled);
    let count = every.len();
    every.sort_unstable();
    every.dedup();
    assert_eq!(every.len(), count, "two refusals share a spelling");
}

/// The refusal of an address argument whose value is an integer.
fn unfit_argument() -> RefusalError {
    RefusalError::ArgUnfit(vec![UnfitArg {
        from: "arg:addr".to_owned(),
        got: Value::Int(5).into(),
    }])
}

/// The refusal decision 47's C9 added (`arg_unfit`, package S2-N14's fix round: an argument
/// whose value is not of its parameter's declared type or is outside its range) has its own
/// spelling, shared with no refusal before it.
/// Catches: the new refusal spelled like another one, a spelling that drifts from the table of
/// `hbs_record.md` 4.3.
#[test]
fn the_refusal_of_an_unfit_argument_has_its_own_spelling() {
    let unfit = unfit_argument();
    assert_eq!(unfit.as_str(), "arg_unfit");
    let (stage_one, added) = (refusals(), added_refusals());
    let mut every: Vec<&str> = stage_one
        .iter()
        .chain(&added)
        .map(RefusalError::as_str)
        .collect();
    assert!(!every.contains(&unfit.as_str()));
    every.push(unfit.as_str());
    let count = every.len();
    every.sort_unstable();
    every.dedup();
    assert_eq!(every.len(), count, "two refusals share a spelling");
}

/// The closed tables of row j0: each spelling reads back as its label, in the same letter case
/// only, and two labels never share one.
/// Catches: a dropped or misspelled row, `parse` that is not the inverse of `as_str`.
#[test]
fn the_tables_row_j0_added_are_closed() {
    let images = [
        (ImageCause::NoEntry, "no_entry"),
        (ImageCause::Missing, "missing"),
        (ImageCause::Unreadable, "unreadable"),
        (ImageCause::NoSegments, "no_segments"),
    ];
    for (label, spelling) in images {
        assert_eq!(label.as_str(), spelling);
        assert_eq!(ImageCause::parse(spelling), Some(label));
        assert_eq!(ImageCause::parse(&spelling.to_uppercase()), None);
    }
    let causes = [
        (IdentityCause::ReadFailed, "read_failed"),
        (IdentityCause::ReadRejected, "read_rejected"),
        (IdentityCause::ReadRefused, "read_refused"),
        (IdentityCause::ReadNotSent, "read_not_sent"),
        (IdentityCause::ReadUnknown, "read_unknown"),
        (IdentityCause::FieldMissing, "field_missing"),
        (IdentityCause::NotKnown, "not_known"),
        (IdentityCause::OriginWeak, "origin_weak"),
        (IdentityCause::ValueUnreadable, "value_unreadable"),
    ];
    for (label, spelling) in causes {
        assert_eq!(label.as_str(), spelling);
        assert_eq!(IdentityCause::parse(spelling), Some(label));
        assert_eq!(IdentityCause::parse(&spelling.to_uppercase()), None);
    }
    let mut spellings: Vec<&str> = causes.iter().map(|(_, spelling)| *spelling).collect();
    spellings.sort_unstable();
    spellings.dedup();
    assert_eq!(spellings.len(), causes.len());
    assert_eq!(ReadCause::Identity.as_str(), "identity");
    assert_eq!(ReadCause::parse("identity"), Some(ReadCause::Identity));
    assert_eq!(FaultKind::IdentityMismatch.as_str(), "identity_mismatch");
    assert_eq!(
        FaultKind::parse("identity_mismatch"),
        Some(FaultKind::IdentityMismatch)
    );
    assert_eq!(SafeNothing::Position(name("leave")).as_str(), "position");
    assert_eq!(SafeNothing::NoneDeclared.as_str(), "none_declared");
}

/// A read the guard refused is a cause of its own in both cause tables, spelled `read_refused`
/// (fix round of package S2-C3, F8): the guard refused it, not the device or the adapter, so
/// neither `read_rejected` nor `read_not_sent` says it. The precondition table holds it with
/// the seven stage-1 causes, each spelling once.
/// Catches: a dropped or misspelled `read_refused` row, one that shares a spelling with another
/// cause, or a table where the two tables spell it apart.
#[test]
fn a_read_the_guard_refused_is_a_cause_of_its_own() {
    let causes = [
        (PreconditionCause::ReadFailed, "read_failed"),
        (PreconditionCause::ReadRejected, "read_rejected"),
        (PreconditionCause::ReadRefused, "read_refused"),
        (PreconditionCause::ReadNotSent, "read_not_sent"),
        (PreconditionCause::ReadUnknown, "read_unknown"),
        (PreconditionCause::FieldMissing, "field_missing"),
        (PreconditionCause::ValueUnreadable, "value_unreadable"),
        (PreconditionCause::OriginLowered, "origin_lowered"),
    ];
    for (label, spelling) in causes {
        assert_eq!(label.as_str(), spelling);
        assert_eq!(PreconditionCause::parse(spelling), Some(label));
        assert_eq!(PreconditionCause::parse(&spelling.to_uppercase()), None);
    }
    let mut spellings: Vec<&str> = causes.iter().map(|(_, spelling)| *spelling).collect();
    spellings.sort_unstable();
    spellings.dedup();
    assert_eq!(spellings.len(), causes.len());
    assert_eq!(
        PreconditionCause::ReadRefused.as_str(),
        IdentityCause::ReadRefused.as_str()
    );
}

/// An identity read at `step` (the guard's read before a `destructive` call, its step the
/// call's) that ended with `outcome`.
fn identity_read(step: hbs_schema::StepRef, outcome: LineOutcome) -> EventBody {
    let EventBody::Read(mut line) = read(step, ReadCause::Line, outcome) else {
        panic!("read() gives a read line");
    };
    line.cause = ReadCause::Identity;
    EventBody::Read(line)
}

/// A read at `step` the guard refused: no request was written.
fn refused_read(step: hbs_schema::StepRef) -> EventBody {
    let EventBody::Read(mut line) = read(step, ReadCause::Precondition, LineOutcome::Done) else {
        panic!("read() gives a read line");
    };
    line.outcome = ActionOutcome::Refused(RefusalError::GroupNotOffered {
        group: name("protection"),
    });
    line.t = None;
    line.clock = None;
    EventBody::Read(line)
}

/// The test of one record with these lines between its `enter` and its `leave`.
fn the_test_of(lines: Vec<EventBody>) -> hbs_record::TestResult {
    let mut all = vec![enter(1)];
    all.extend(lines);
    all.push(leave(1, hbs_record::Flow::RanToEnd));
    let folded = fold(&record(all));
    let Ok(mut result) = folded else {
        panic!("{folded:?}");
    };
    result.tests.remove(0)
}

/// The identity read and a refused read fold as every read of their test (S2-N11,
/// `hbs_record.md` 18.2): one that ended `done` gives nothing, one that did not and one the
/// guard refused are an error of the test in the body, a failed setup in the setup and a
/// failed cleanup in the teardown. A refused read is no read that ended `done` (`hbs_engine.md`
/// 16.11, "읽기의 거부"), and the action whose precondition read the guard refused is refused
/// with the cause `read_refused`, an error like every refused action (19.3 item 1).
/// Catches: a fold that takes a refused read as done (a test passes whose read the guard
/// refused), that skips the identity read, that reads the identity read as a check, or that
/// refuses a record for either.
#[test]
fn the_identity_read_and_a_refused_read_fold_as_reads_of_their_test() {
    let passed = the_test_of(vec![
        identity_read(in_body(1, 2), LineOutcome::Done),
        judged(in_body(1, 3), Verdict::Pass),
    ]);
    assert_eq!(passed.verdict, Verdict::Pass);
    assert_eq!(passed.checks, 1);
    for outcome in crate::support::record::NOT_DONE {
        let test = the_test_of(vec![
            identity_read(in_body(1, 2), outcome),
            judged(in_body(1, 3), Verdict::Pass),
        ]);
        assert_eq!(test.verdict, Verdict::Error, "{outcome:?}");
        assert_eq!(test.checks, 1, "{outcome:?}");
    }
    let body = the_test_of(vec![
        refused_read(in_body(1, 2)),
        judged(in_body(1, 3), Verdict::Pass),
    ]);
    assert_eq!(body.verdict, Verdict::Error);
    assert!(!body.setup_failed && !body.cleanup_failed);
    let setup = the_test_of(vec![refused_read(crate::support::record::in_setup(1, 1))]);
    assert_eq!(setup.verdict, Verdict::Error);
    assert!(setup.setup_failed);
    let teardown = the_test_of(vec![
        judged(in_body(1, 2), Verdict::Pass),
        refused_read(crate::support::record::in_teardown(1, 5)),
    ]);
    assert_eq!(teardown.verdict, Verdict::Pass);
    assert!(teardown.cleanup_failed);
    let read_refused = the_test_of(vec![
        refused_read(in_body(1, 2)),
        act(
            in_body(1, 2),
            ActionOutcome::Refused(RefusalError::PreconditionUnverified {
                reading: name("setpoint"),
                cause: PreconditionCause::ReadRefused,
            }),
        ),
    ]);
    assert_eq!(read_refused.verdict, Verdict::Error);
    // Neither read is a verdict line.
    assert!(passed.lines.len() == 1 && read_refused.lines.is_empty());
}

/// An action refused with a refusal row j0 added, or with the `arg_unfit` of decision 47,
/// folds as every refused action: the test is an error and the run exits 2. The fold reads the
/// outcome, not the kind of the refusal.
/// Catches: a fold that passes a test whose call the guard refused, or that refuses a record
/// for the kind of its refusal.
#[test]
fn an_action_refused_by_a_check_of_stage_2_is_an_error_of_its_test() {
    for refusal in added_refusals().into_iter().chain([unfit_argument()]) {
        let lines = record(vec![
            enter(1),
            act(in_body(1, 2), ActionOutcome::Refused(refusal.clone())),
            leave(1, hbs_record::Flow::StoppedOnError),
        ]);
        let folded = fold(&lines);
        let Ok(result) = folded else {
            panic!("{refusal:?}: {folded:?}");
        };
        assert_eq!(result.tests.len(), 1);
        assert_eq!(result.tests[0].verdict, Verdict::Error, "{refusal:?}");
        assert_eq!(exit_code(&result), ExitCode::Errored, "{refusal:?}");
    }
}

/// The line that says a run stopped on an identity mismatch is a fault of the run: the fold
/// carries it and the run exits 2, even when the test before it passed.
/// Catches: a fold that drops the fault, a run that stopped on a wrong board and exits 0.
#[test]
fn a_run_stopped_on_an_identity_mismatch_is_a_fault_and_exits_2() {
    let lines = record(vec![
        enter(1),
        judged(in_body(1, 2), Verdict::Pass),
        leave(1, hbs_record::Flow::RanToEnd),
        fault(FaultKind::IdentityMismatch),
    ]);
    let folded = fold(&lines);
    let Ok(result) = folded else {
        panic!("{folded:?}");
    };
    assert_eq!(result.faults, vec![FaultKind::IdentityMismatch]);
    assert_eq!(exit_code(&result), ExitCode::Errored);
}

/// A run preflight refused is refused as a run its diagnostics refused: no test, exit 2. A
/// refusal of preflight may have no place.
/// Catches: a fold that treats the preflight list as a later form, or that reads an empty list
/// of diagnostics as "not refused".
#[test]
fn a_run_preflight_refused_folds_as_refused() {
    let line = EventBody::Refused(Refused {
        session: None,
        stage: RefusalStage::Preflight,
        diagnostics: Vec::new(),
        preflight: vec![
            PreflightRefusal {
                kind: "image-missing".to_owned(),
                subject: "app".to_owned(),
                place: None,
            },
            PreflightRefusal {
                kind: "cannot-simulate".to_owned(),
                subject: "probe.trace".to_owned(),
                place: Some(RefusedPlace {
                    input: file(),
                    position: Position { line: 9, column: 5 },
                    range: ByteRange {
                        start: 120,
                        end: 131,
                    },
                }),
            },
        ],
    });
    let folded = fold(&record(vec![line]));
    let Ok(result) = folded else {
        panic!("{folded:?}");
    };
    assert!(result.refused);
    assert!(result.tests.is_empty());
    assert_eq!(exit_code(&result), ExitCode::Errored);
}

/// A safe plan that sends nothing, with its reason, changes no result: the fold does not read
/// safe plans.
/// Catches: a fold that refuses a safe plan without an entry or with the new member.
#[test]
fn a_safe_plan_that_sends_nothing_changes_no_result() {
    for nothing in [
        SafeNothing::Position(name("leave")),
        SafeNothing::NoneDeclared,
    ] {
        let plan = EventBody::SafePlan(SafePlanEvent {
            role: name("probe"),
            revision: 1,
            plan: Vec::new(),
            outcome: LineOutcome::Done,
            detail: None,
            nothing: Some(nothing.clone()),
        });
        let lines = record(vec![
            plan,
            enter(1),
            judged(in_body(1, 2), Verdict::Pass),
            leave(1, hbs_record::Flow::RanToEnd),
        ]);
        let folded = fold(&lines);
        let Ok(result) = folded else {
            panic!("{nothing:?}: {folded:?}");
        };
        assert_eq!(result.tests[0].verdict, Verdict::Pass);
        assert_eq!(exit_code(&result), ExitCode::Clean);
    }
}
