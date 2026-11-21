//! The record forms of contract 29c that package S2-C3 row j0 added (`hbs_record.md` 18): the
//! spellings of the new labels and refusals, and how the fold of this stage takes each new
//! form. Each case is a hand-built line in an otherwise stage-1 record.

use hbs_record::{
    ActionOutcome, EventBody, ExitCode, FaultKind, FoldError, IdentityCause, IdentityNote,
    ImageCause, LineOutcome, PreconditionCause, PreflightRefusal, ReadCause, RefusalError,
    RefusalStage, Refused, RefusedPlace, RegionNote, SafeNothing, SafePlanEvent, exit_code, fold,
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

/// The closed tables of row j0: each spelling reads back as its label, in the same letter case
/// only, and two labels never share one.
/// Catches: a dropped or misspelled row, `parse` that is not the inverse of `as_str`.
#[test]
fn the_tables_row_j0_added_are_closed() {
    let images = [
        (ImageCause::NoEntry, "no_entry"),
        (ImageCause::Missing, "missing"),
        (ImageCause::Unreadable, "unreadable"),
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

/// The identity read and a refused read are later forms: the fold of this stage answers
/// `NotInThisStage` at their number (S2-N11 folds them).
/// Catches: a fold that takes the identity read as a line read of the test, or that takes a
/// refused read as a read that did not end `done` (an error of the test the record does not
/// say yet).
#[test]
fn the_identity_read_and_a_refused_read_are_not_in_this_stage() {
    let EventBody::Read(mut identity) = read(in_body(1, 3), ReadCause::Line, LineOutcome::Done)
    else {
        panic!("read() gives a read line");
    };
    identity.cause = ReadCause::Identity;
    let EventBody::Read(mut refused) = read(in_body(1, 3), ReadCause::Line, LineOutcome::Done)
    else {
        panic!("read() gives a read line");
    };
    refused.outcome = ActionOutcome::Refused(RefusalError::GroupNotOffered {
        group: name("protection"),
    });
    refused.t = None;
    refused.clock = None;
    for line in [EventBody::Read(identity), EventBody::Read(refused)] {
        // header 0, enter 1, the line 2, leave 3, tail 4
        let lines = record(vec![enter(1), line, leave(1, hbs_record::Flow::RanToEnd)]);
        assert_eq!(fold(&lines), Err(FoldError::NotInThisStage { n: 2 }));
    }
}

/// An action refused with a refusal row j0 added folds as every refused action: the test is
/// an error and the run exits 2. The fold reads the outcome, not the kind of the refusal.
/// Catches: a fold that passes a test whose call the guard refused, or that refuses a record
/// for the kind of its refusal.
#[test]
fn an_action_refused_by_a_check_of_stage_2_is_an_error_of_its_test() {
    for refusal in added_refusals() {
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
