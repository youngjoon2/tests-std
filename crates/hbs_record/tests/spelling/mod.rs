//! The closed spelling tables of the record core, against the spellings of the description
//! document (section 4) written out here by hand.

use hbs_record::{
    ActionOutcome, EndState, FaultKind, Flow, InputKind, LineOutcome, Mode, PreconditionCause,
    ReadCause, RefusalError, RefusalStage, ScopeKind,
};
use hbs_schema::EffectClass;
use hbs_schema::fixtures::name;

/// Checks one table: each label has the written spelling, `parse` gives the label back, and a
/// spelling in another letter case or with a space is no label.
fn table<L: Copy + PartialEq + std::fmt::Debug>(
    rows: &[(L, &str)],
    as_str: fn(&L) -> &'static str,
    parse: fn(&str) -> Option<L>,
) {
    for (label, spelling) in rows {
        assert_eq!(as_str(label), *spelling, "{label:?}");
        assert_eq!(parse(spelling), Some(*label), "{spelling}");
        assert_eq!(
            parse(&spelling.to_uppercase()),
            None,
            "{spelling} in capitals"
        );
        assert_eq!(
            parse(&format!("{spelling} ")),
            None,
            "{spelling} with a space"
        );
    }
    let mut spellings: Vec<&str> = rows.iter().map(|(_, spelling)| *spelling).collect();
    spellings.sort_unstable();
    spellings.dedup();
    assert_eq!(spellings.len(), rows.len(), "two labels share a spelling");
    assert_eq!(parse(""), None);
}

#[test]
fn input_kinds() {
    table(
        &[
            (InputKind::Test, "test"),
            (InputKind::Dut, "dut"),
            (InputKind::Sim, "sim"),
            (InputKind::Type, "type"),
        ],
        InputKind::as_str,
        InputKind::parse,
    );
}

#[test]
fn refusal_stage_and_scope_kind() {
    table(
        &[(RefusalStage::Preflight, "preflight")],
        RefusalStage::as_str,
        RefusalStage::parse,
    );
    table(
        &[(ScopeKind::Test, "test")],
        ScopeKind::as_str,
        ScopeKind::parse,
    );
}

#[test]
fn fault_kinds() {
    table(
        &[
            (FaultKind::LaunchFailed, "launch_failed"),
            (FaultKind::HandshakeFailed, "handshake_failed"),
            (FaultKind::OpenFailed, "open_failed"),
            (FaultKind::PortLost, "port_lost"),
            (FaultKind::SimNotExited, "sim_not_exited"),
        ],
        FaultKind::as_str,
        FaultKind::parse,
    );
}

#[test]
fn line_outcomes() {
    table(
        &[
            (LineOutcome::Done, "done"),
            (LineOutcome::DeviceRejected, "device_rejected"),
            (LineOutcome::AdapterRejected, "adapter_rejected"),
            (LineOutcome::Failed, "failed"),
            (LineOutcome::Unknown, "unknown"),
            (LineOutcome::NotSent, "not_sent"),
        ],
        LineOutcome::as_str,
        LineOutcome::parse,
    );
}

#[test]
fn flows() {
    table(
        &[
            (Flow::RanToEnd, "ran_to_end"),
            (Flow::StoppedOnFail, "stopped_on_fail"),
            (Flow::StoppedOnError, "stopped_on_error"),
            (Flow::PortLost, "port_lost"),
        ],
        Flow::as_str,
        Flow::parse,
    );
}

#[test]
fn precondition_causes() {
    table(
        &[
            (PreconditionCause::ReadFailed, "read_failed"),
            (PreconditionCause::ReadRejected, "read_rejected"),
            (PreconditionCause::ReadNotSent, "read_not_sent"),
            (PreconditionCause::ReadUnknown, "read_unknown"),
            (PreconditionCause::FieldMissing, "field_missing"),
            (PreconditionCause::ValueUnreadable, "value_unreadable"),
            (PreconditionCause::OriginLowered, "origin_lowered"),
        ],
        PreconditionCause::as_str,
        PreconditionCause::parse,
    );
}

#[test]
fn read_causes_modes_and_end_states() {
    table(
        &[
            (ReadCause::Line, "line"),
            (ReadCause::Window, "window"),
            (ReadCause::Precondition, "precondition"),
            (ReadCause::SafeConfirm, "safe_confirm"),
        ],
        ReadCause::as_str,
        ReadCause::parse,
    );
    table(
        &[(Mode::Expect, "expect"), (Mode::Always, "always")],
        Mode::as_str,
        Mode::parse,
    );
    table(
        &[
            (EndState::Confirmed, "confirmed"),
            (EndState::Commanded, "commanded"),
            (EndState::Failed, "failed"),
            (EndState::Unknown, "unknown"),
        ],
        EndState::as_str,
        EndState::parse,
    );
}

#[test]
fn refusals_and_action_outcomes() {
    let refusals = [
        (RefusalError::LimitRefused(Vec::new()), "limit_refused"),
        (RefusalError::LimitUnbound(Vec::new()), "limit_unbound"),
        (
            RefusalError::PreconditionUnverified {
                reading: name("setpoint"),
                cause: PreconditionCause::ReadFailed,
            },
            "precondition_unverified",
        ),
        (
            RefusalError::EffectRefused {
                effect: EffectClass::Destructive,
            },
            "effect_refused",
        ),
    ];
    for (refusal, spelling) in &refusals {
        assert_eq!(refusal.as_str(), *spelling);
        // A refused action's outcome is `refused`, whatever the refusal.
        assert_eq!(ActionOutcome::Refused(refusal.clone()).as_str(), "refused");
    }
    // An issued call's outcome is the spelling of how it ended.
    for outcome in [
        LineOutcome::Done,
        LineOutcome::DeviceRejected,
        LineOutcome::AdapterRejected,
        LineOutcome::Failed,
        LineOutcome::Unknown,
        LineOutcome::NotSent,
    ] {
        assert_eq!(ActionOutcome::Issued(outcome).as_str(), outcome.as_str());
    }
    // `refused` is no outcome of an exchange: a read cannot carry it.
    assert_eq!(LineOutcome::parse("refused"), None);
}
