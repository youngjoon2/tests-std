//! Contract 53 spelling and surface boundaries; no hardware and no codec-generated values.

use hbs_record::*;

macro_rules! table {
    ($ty:ident, [$($value:ident => $word:literal),+ $(,)?]) => {{
        for (value, word) in [$(($ty::$value, $word)),+] {
            assert_eq!(value.as_str(), word);
            assert_eq!($ty::parse(word), Some(value));
        }
        for unknown in ["", "future", "DECLARED", "verified", "development"] {
            assert_eq!($ty::parse(unknown), None);
        }
    }};
}

#[test]
fn stage_three_spelling_tables_keep_their_distinctions() {
    assert_eq!(
        VerificationLevel::ALL,
        [
            VerificationLevel::Declared,
            VerificationLevel::SelfSimulated
        ]
    );
    table!(VerificationLevel, [Declared => "declared", SelfSimulated => "self_simulated"]);
    table!(RunFlag, [Debug => "debug", ManualIntervention => "manual_intervention"]);
    table!(IdentityLabel, [Matched => "matched", NotDeclared => "not_declared", Unverifiable => "unverifiable", Mismatched => "mismatched"]);
    table!(ArmState, [Armed => "armed", Refused => "refused", Disarmed => "disarmed", Kept => "kept"]);
    table!(RevocationReason, [FingerprintChanged => "fingerprint_changed", SafetyRequested => "safety_requested", ConnectionLost => "connection_lost", AdapterRestarted => "adapter_restarted", IdleExpired => "idle_expired", PauseExpired => "pause_expired", Suspended => "suspended"]);
    table!(PauseAction, [Paused => "paused", Resumed => "resumed", Kept => "kept"]);
    table!(LadderStep, [Cancel => "cancel", WaitT1 => "wait_t1", EndAdapter => "end_adapter", RestartSafeOnly => "restart_safe_only", Safe => "safe", WaitT2 => "wait_t2", Unknown => "unknown"]);
    table!(ConnectionAction, [Unresponsive => "unresponsive", Lost => "lost", Restarted => "restarted", RestartFailed => "restart_failed", RestartedLate => "restarted_late", RestartFailedLate => "restart_failed_late", EndedLate => "ended_late", EndFailedLate => "end_failed_late"]);
    table!(ControlLoss, [Eof => "eof", HeartbeatExpired => "heartbeat_expired", OutputFailed => "output_failed"]);
    table!(StageThreeDetail, [ReceivedMessageLost => "received_message_lost", EmptySubscription => "empty_subscription"]);
    table!(NodePhase, [Wait => "wait", Repeat => "repeat", ForEach => "for_each", Teardown => "teardown"]);
    assert_eq!(RefusalStage::StaticCheck.as_str(), "static_check");
    assert_eq!(
        RefusalStage::parse("static_check"),
        Some(RefusalStage::StaticCheck)
    );
    assert_eq!(
        RefusalStage::parse("preflight"),
        Some(RefusalStage::Preflight)
    );
    assert_eq!(
        FaultKind::JournalWriteFailed.as_str(),
        "journal_write_failed"
    );
    assert_eq!(
        FaultKind::parse("journal_write_failed"),
        Some(FaultKind::JournalWriteFailed)
    );
    assert_eq!(StageThreeDetail::parse("reply_lost"), None);
}

#[test]
fn streaming_fold_shares_results_and_file_scopes_preserve_their_roots() {
    let events = fixtures::events_pass();
    let mut stream = RecordFold::new(&events[0]).unwrap();
    for event in &events[1..] {
        stream.push(event).unwrap();
    }
    assert_eq!(stream.finish(), fold(&events));
    let _: fn(&mut RecordFold, &Event) -> Result<(), FoldError> = RecordFold::push;
    let _: fn(RecordFold) -> Result<RunResult, FoldError> = RecordFold::finish;
    assert_eq!(RECORD_VERSION, 6);
    let events = fixtures::events_suite();
    let result = fold(&events).unwrap();
    assert!(!result.files.is_empty());
    assert!(
        result
            .files
            .iter()
            .all(|file| file.setup.is_some() && file.teardown.is_some())
    );
    assert_eq!(result, fixtures::result_suite());
    assert_eq!(exit_code(&result), fixtures::exit_suite());
}

/// ENG-LATE: the four late results of the ladder (`restarted_late`, `restart_failed_late`,
/// `ended_late`, `end_failed_late`) are the late ones and spellings of record version 5. In a
/// record of version 5 a `connection` line of each folds as a state fact after the channel's end
/// state: no verdict, no fault, the end state as it was. Before version 5 each line is
/// `Misplaced`, while the actions of before still fold there. The slips: a fold that refuses the
/// late lines in version 5, one that takes them in a record of before, and an `is_late` that
/// names an action of before.
#[test]
fn late_connection_lines_stand_only_from_version_5() {
    use crate::support::record::{end_state, header_version, numbered};
    let line = |action| {
        EventBody::Connection(ConnectionEvent {
            connection: "c1".to_owned(),
            action,
            at: hbs_schema::Nanos(7),
            clock: hbs_schema::ClockName::Engine,
            detail: None,
        })
    };
    let folded = |version, action| {
        fold(&numbered(vec![
            header_version(version),
            end_state("1", EndState::Unknown),
            line(action),
            EventBody::Tail,
        ]))
    };
    let late = [
        ConnectionAction::RestartedLate,
        ConnectionAction::RestartFailedLate,
        ConnectionAction::EndedLate,
        ConnectionAction::EndFailedLate,
    ];
    let before = [
        ConnectionAction::Unresponsive,
        ConnectionAction::Lost,
        ConnectionAction::Restarted,
        ConnectionAction::RestartFailed,
    ];
    assert!(late.iter().all(|action| action.is_late()));
    assert!(!before.iter().any(|action| action.is_late()));
    let unknown = folded(5, ConnectionAction::Lost).unwrap();
    for action in late {
        let result = folded(5, action).unwrap_or_else(|e| panic!("{action:?}: {e:?}"));
        assert_eq!(result, unknown, "{action:?}");
        assert_eq!(result.end_states.len(), 1);
        assert_eq!(result.end_states[0].state, EndState::Unknown);
        assert!(result.faults.is_empty() && result.tests.is_empty());
        for version in [1, 2, 3, 4] {
            assert_eq!(
                folded(version, action),
                Err(FoldError::Misplaced { n: 2 }),
                "{action:?} in version {version}"
            );
        }
    }
    for action in before {
        for version in [1, 2, 3, 4, 5] {
            assert!(folded(version, action).is_ok(), "{action:?} {version}");
        }
    }
}

#[test]
fn every_frozen_record_fits_below_the_line_ceiling() {
    assert_eq!(MAX_RECORD_LINES, 1_000_000);
    for (path, text) in references::RECORDS {
        let lines = text.lines().count() as u64;
        assert!(lines > 0 && lines < MAX_RECORD_LINES, "{path}: {lines}");
    }
}

mod references;
