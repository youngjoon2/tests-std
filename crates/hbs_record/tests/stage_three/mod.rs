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
    table!(ConnectionAction, [Unresponsive => "unresponsive", Lost => "lost", Restarted => "restarted", RestartFailed => "restart_failed"]);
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
    assert_eq!(RECORD_VERSION, 2);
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

#[test]
fn every_frozen_record_fits_below_the_line_ceiling() {
    assert_eq!(MAX_RECORD_LINES, 1_000_000);
    for (path, text) in references::RECORDS {
        let lines = text.lines().count() as u64;
        assert!(lines > 0 && lines < MAX_RECORD_LINES, "{path}: {lines}");
    }
}

mod references;
