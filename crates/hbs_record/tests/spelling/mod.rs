//! The closed spelling tables of the record core, against the spellings of the description
//! document (section 4) written out here by hand, and the text of a stream reference.

use hbs_record::fixtures::{
    TEXT_RUN_FOREIGN_SETPOINT, TEXT_VARIANTS, events_foreign_setpoint, line_variants,
};
use hbs_record::{
    ActionOutcome, EndState, Event, EventBody, FaultKind, Flow, InputKind, LimitRefusal, LimitRule,
    LineOutcome, Mode, PackPlace, PreconditionCause, ReadCause, RefusalError, RefusalStage,
    ResourceOp, ResourceOutcome, ScopeKind, StreamRef, VerdictNote,
};
use hbs_schema::fixtures::{limit_note, name, volts};
use hbs_schema::{EffectClass, Value};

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

const LIMIT_RULES: [(LimitRule, &str); 4] = [
    (LimitRule::AboveMax, "above_max"),
    (LimitRule::Negative, "negative"),
    (LimitRule::Incomparable, "incomparable"),
    (LimitRule::BelowRatingMin, "below_rating_min"),
];

#[test]
fn limit_rules() {
    table(&LIMIT_RULES, LimitRule::as_str, LimitRule::parse);
}

/// Each refused value tells the rule it broke by its variant, so a value below zero or one that
/// cannot be compared never comes with a bound it did not break.
#[test]
fn every_limit_refusal_tells_its_rule() {
    let note = limit_note(
        "rail.vbat.max",
        "voltage",
        volts(16, 0),
        volts(20, 0),
        "arg:voltage",
    );
    let refusals = [
        (LimitRefusal::AboveMax(note.into()), LimitRule::AboveMax),
        (
            LimitRefusal::Negative {
                limit_kind: name("voltage"),
                got: volts(-5, 0).into(),
                from: "arg:voltage".to_owned(),
            },
            LimitRule::Negative,
        ),
        (
            LimitRefusal::Incomparable {
                limit_kind: name("current"),
                got: Value::Quantity(volts(2, 0)).into(),
                from: "arg:limit".to_owned(),
            },
            LimitRule::Incomparable,
        ),
    ];
    for (refusal, rule) in refusals {
        assert_eq!(refusal.rule(), rule, "{refusal:?}");
    }
}

/// The refusals of one hand-written record, typed and in bytes: the line at the place of a
/// typed `limit_refused` line spells the rule of each refused value, in order.
fn limit_rules_in(events: &[Event], text: &str, skip: usize) -> Vec<LimitRule> {
    let lines: Vec<&str> = text.lines().skip(skip).collect();
    assert_eq!(lines.len(), events.len());
    let mut rules = Vec::new();
    for event in events {
        let EventBody::Action(action) = &event.body else {
            continue;
        };
        let ActionOutcome::Refused(RefusalError::LimitRefused(refused)) = &action.outcome else {
            continue;
        };
        let line = lines[event.n as usize];
        // Each quoted rule spelling of the line, in the order of the line.
        let mut found: Vec<(usize, &str)> = Vec::new();
        for (_, spelling) in LIMIT_RULES {
            let quoted = format!("\"{spelling}\"");
            found.extend(
                line.match_indices(quoted.as_str())
                    .map(|(at, _)| (at, spelling)),
            );
        }
        found.sort_unstable();
        let spelled: Vec<&str> = found.into_iter().map(|(_, spelling)| spelling).collect();
        let typed: Vec<&str> = refused.iter().map(|value| value.rule().as_str()).collect();
        assert_eq!(spelled, typed, "line {}", event.n);
        rules.extend(refused.iter().map(LimitRefusal::rule));
    }
    rules
}

/// Every rule is held by a reference line (a scenario record or `variants.lines`), in its typed
/// and its byte form alike, so the codec's tests meet each rule.
#[test]
fn every_limit_rule_is_in_the_hand_written_records() {
    let mut seen = limit_rules_in(&events_foreign_setpoint(), TEXT_RUN_FOREIGN_SETPOINT, 0);
    assert_eq!(seen, [LimitRule::AboveMax, LimitRule::AboveMax]);
    seen.extend(limit_rules_in(&line_variants(), TEXT_VARIANTS, 1));
    seen.extend(limit_rules_in(
        &hbs_record::fixtures::guard_refusals(),
        hbs_record::fixtures::TEXT_GUARD_REFUSALS,
        1,
    ));
    for (rule, _) in LIMIT_RULES {
        assert!(
            seen.contains(&rule),
            "no record line refuses a value by {rule:?}"
        );
    }
}

/// The tables contract 29c widened, whole: the stage-1 rows above and the rows it adds, so that
/// no added spelling repeats an old one.
#[test]
fn the_tables_contract_29c_widened_hold_each_spelling_once() {
    table(
        &[
            (InputKind::Test, "test"),
            (InputKind::Dut, "dut"),
            (InputKind::Sim, "sim"),
            (InputKind::Type, "type"),
            (InputKind::Import, "import"),
            (InputKind::Procedure, "procedure"),
            (InputKind::ListedDut, "listed_dut"),
            (InputKind::ManualSession, "manual_session"),
        ],
        InputKind::as_str,
        InputKind::parse,
    );
    table(
        &[
            (ScopeKind::Test, "test"),
            (ScopeKind::FileSetup, "file_setup"),
            (ScopeKind::FileTeardown, "file_teardown"),
            (ScopeKind::Step, "step"),
            (ScopeKind::Call, "call"),
            (ScopeKind::Iteration, "iteration"),
        ],
        ScopeKind::as_str,
        ScopeKind::parse,
    );
    table(
        &[
            (Flow::RanToEnd, "ran_to_end"),
            (Flow::StoppedOnFail, "stopped_on_fail"),
            (Flow::StoppedOnError, "stopped_on_error"),
            (Flow::PortLost, "port_lost"),
            (Flow::StoppedOnWatch, "stopped_on_watch"),
            (Flow::Skipped, "skipped"),
            (Flow::FileSetupFailed, "file_setup_failed"),
        ],
        Flow::as_str,
        Flow::parse,
    );
    table(
        &[
            (ReadCause::Line, "line"),
            (ReadCause::Window, "window"),
            (ReadCause::Precondition, "precondition"),
            (ReadCause::SafeConfirm, "safe_confirm"),
            (ReadCause::Watch, "watch"),
            (ReadCause::Let, "let"),
            (ReadCause::WaitUntil, "wait_until"),
        ],
        ReadCause::as_str,
        ReadCause::parse,
    );
    table(
        &[
            (Mode::Expect, "expect"),
            (Mode::Always, "always"),
            (Mode::Never, "never"),
            (Mode::WatchAlways, "watch_always"),
            (Mode::WatchNever, "watch_never"),
            (Mode::Let, "let"),
            (Mode::WaitUntil, "wait_until"),
        ],
        Mode::as_str,
        Mode::parse,
    );
}

/// The tables contract 29c added.
#[test]
fn the_tables_contract_29c_added() {
    table(
        &[
            (PackPlace::Product, "product"),
            (PackPlace::User, "user"),
            (PackPlace::Project, "project"),
        ],
        PackPlace::as_str,
        PackPlace::parse,
    );
    table(
        &[
            (ResourceOp::Start, "start"),
            (ResourceOp::Stop, "stop"),
            (ResourceOp::Attach, "attach"),
        ],
        ResourceOp::as_str,
        ResourceOp::parse,
    );
    table(
        &[
            (ResourceOutcome::Done, "done"),
            (ResourceOutcome::NotStarted, "not_started"),
            (ResourceOutcome::Failed, "failed"),
        ],
        ResourceOutcome::as_str,
        ResourceOutcome::parse,
    );
    table(
        &[(VerdictNote::StimulusUnconfirmed, "stimulus_unconfirmed")],
        VerdictNote::as_str,
        VerdictNote::parse,
    );
}

/// A stream reference is `s` and the engine's number in plain decimal, and nothing else reads
/// as one.
#[test]
fn a_stream_reference_is_s_and_its_number() {
    for (stream, text) in [
        (StreamRef(0), "s0"),
        (StreamRef(1), "s1"),
        (StreamRef(12), "s12"),
        (StreamRef(u32::MAX), "s4294967295"),
    ] {
        assert_eq!(stream.as_text(), text);
        assert_eq!(StreamRef::parse(text), Some(stream), "{text}");
    }
    for text in [
        "",
        "s",
        "S1",
        "s01",
        "s00",
        "s+1",
        "s-1",
        "s 1",
        "s1 ",
        " s1",
        "1",
        "s1.0",
        "s0x1",
        "stream1",
        "s4294967296",
        "ss1",
    ] {
        assert_eq!(StreamRef::parse(text), None, "{text:?}");
    }
}
