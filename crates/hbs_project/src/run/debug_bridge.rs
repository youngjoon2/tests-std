//! The sole T087 -> T088 translation boundary. P1/HC-231..235 remain unverified.
use hbs_debug as live;
use hbs_hilbench as io;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TranslationError {
    pub field: &'static str,
    pub token: String,
}

fn number(token: &str, field: &'static str) -> Result<live::Number, TranslationError> {
    live::Number::from_token(token).map_err(|_| TranslationError {
        field,
        token: token.to_owned(),
    })
}
fn optional(
    value: &Option<io::DebugNumber>,
    field: &'static str,
) -> Result<Option<live::Number>, TranslationError> {
    value
        .as_ref()
        .map(|n| number(n.as_str(), field))
        .transpose()
}
fn slot(value: &io::DebugSlot) -> Result<live::ObservedSlot, TranslationError> {
    Ok(live::ObservedSlot {
        tc: number(&value.tc, "slot.tc")?,
        sequence: number(&value.sequence, "slot.sequence")?,
    })
}
pub(super) fn snapshot(value: &io::DebugSnapshot) -> Result<live::LiveSnapshot, TranslationError> {
    Ok(live::LiveSnapshot {
        schema: value
            .schema
            .as_deref()
            .map(|n| number(n, "schema"))
            .transpose()?,
        state: value.state.as_ref().map(|s| match s {
            io::DebugState::Running => live::LiveState::Running,
            io::DebugState::Paused => live::LiveState::Paused,
            io::DebugState::Other(s) => live::LiveState::Other(s.clone()),
        }),
        pause_seq: number(value.pause_seq.as_str(), "pause_seq")?,
        reason: value.reason.as_ref().map(|s| match s {
            io::DebugReason::Entry => live::PauseReason::Entry,
            io::DebugReason::Breakpoint => live::PauseReason::Breakpoint,
            io::DebugReason::Step => live::PauseReason::Step,
            io::DebugReason::PauseRequest => live::PauseReason::PauseRequest,
            io::DebugReason::Other(s) => live::PauseReason::Other(s.clone()),
        }),
        next_slot: value.next_slot.as_ref().map(slot).transpose()?,
        paused_ms: optional(&value.paused_ms, "paused_ms")?,
        max_pause_ms: optional(&value.max_pause_ms, "max_pause_ms")?,
        pending_stop: value.pending_stop.as_ref().map(|s| match s {
            io::DebugStop::None => live::PendingStop::None,
            io::DebugStop::Slot => live::PendingStop::Slot,
            io::DebugStop::Tc => live::PendingStop::Tc,
            io::DebugStop::Other(s) => live::PendingStop::Other(s.clone()),
        }),
        breakpoints: value
            .breakpoints
            .as_ref()
            .map(|values| {
                values
                    .iter()
                    .map(|b| {
                        Ok(live::VerifiedBreakpoint {
                            slot: slot(&b.slot)?,
                            verified: b.verified,
                        })
                    })
                    .collect::<Result<_, TranslationError>>()
            })
            .transpose()?,
        last_event_seq: optional(&value.last_event_seq, "last_event_seq")?,
        raw: value.raw.as_str().to_owned(),
    })
}
pub(super) fn event(value: &io::DebugEvent) -> Result<live::LiveEvent, TranslationError> {
    // Only these optional P1 fields are inspected here, per T090 decision 3-1.
    // Strings, negative integers, decimals and missing fields remain raw, unlocated.
    let event_slot = value
        .fields
        .get("tc")
        .zip(value.fields.get("sequence"))
        .and_then(|(tc, sequence)| {
            Some(live::ObservedSlot {
                tc: live::Number::from_token(tc.as_str()).ok()?,
                sequence: live::Number::from_token(sequence.as_str()).ok()?,
            })
        });
    Ok(live::LiveEvent {
        seq: number(value.seq.as_str(), "event.seq")?,
        t_ms: number(value.t_ms.as_str(), "event.t_ms")?,
        kind: match &value.kind {
            io::DebugEventKind::SlotStarted => live::EventKind::SlotStarted,
            io::DebugEventKind::SlotFinished => live::EventKind::SlotFinished,
            io::DebugEventKind::CommandStarted => live::EventKind::CommandStarted,
            io::DebugEventKind::CommandFinished => live::EventKind::CommandFinished,
            io::DebugEventKind::EvidenceCaptured => live::EventKind::EvidenceCaptured,
            io::DebugEventKind::ResourceStarted => live::EventKind::ResourceStarted,
            io::DebugEventKind::ResourceStopped => live::EventKind::ResourceStopped,
            io::DebugEventKind::Paused => live::EventKind::Paused,
            io::DebugEventKind::Resumed => live::EventKind::Resumed,
            io::DebugEventKind::Other(s) => live::EventKind::Other(s.clone()),
        },
        slot: event_slot,
        fields: value
            .fields
            .iter()
            .map(|(name, raw)| live::EventField {
                name: name.clone(),
                raw: raw.as_str().to_owned(),
            })
            .collect(),
        source_line: value.source_line.as_ref().map(|r| r.as_str().to_owned()),
        raw: value.raw.as_str().to_owned(),
    })
}
pub(super) fn wire_number(value: &live::Number) -> Result<io::DebugNumber, TranslationError> {
    io::DebugNumber::from_token(value.as_str()).map_err(|_| TranslationError {
        field: "request number",
        token: value.as_str().to_owned(),
    })
}
pub(super) fn breakpoints(value: &live::SlotBreakpoints) -> Vec<io::DebugBreakpoint> {
    value
        .keys()
        .map(|key| io::DebugBreakpoint {
            tc: io::DebugNumber::new(key.tc),
            sequence: io::DebugNumber::new(key.sequence),
        })
        .collect()
}
pub(super) fn control(value: &live::Control) -> Result<io::DebugControl, TranslationError> {
    Ok(match value {
        live::Control::Continue { pause_seq } => io::DebugControl::Continue {
            pause_seq: wire_number(pause_seq)?,
        },
        live::Control::Step { pause_seq, unit } => io::DebugControl::Step {
            pause_seq: wire_number(pause_seq)?,
            unit: match unit {
                live::StepUnit::Slot => io::DebugStep::Slot,
                live::StepUnit::Tc => io::DebugStep::Tc,
            },
        },
        live::Control::Pause => io::DebugControl::Pause,
        live::Control::SetBreakpoints(keys) => io::DebugControl::SetBreakpoints(breakpoints(keys)),
    })
}
pub(super) fn outcome(value: &io::DebugControlOutcome, raw: &str) -> live::ControlOutcome {
    match value {
        io::DebugControlOutcome::Accepted(_) => live::ControlOutcome::Accepted { raw: raw.into() },
        io::DebugControlOutcome::Unknown(_) => live::ControlOutcome::Unknown { raw: raw.into() },
        io::DebugControlOutcome::Rejected(r) => {
            live::ControlOutcome::Rejected(live::ControlRejection {
                kind: match r.kind {
                    io::DebugRejectionKind::StalePause => live::RejectionKind::StalePause,
                    io::DebugRejectionKind::NotPaused => live::RejectionKind::NotPaused,
                    io::DebugRejectionKind::NotEnabled => live::RejectionKind::NotEnabled,
                    io::DebugRejectionKind::UnsupportedMode => live::RejectionKind::UnsupportedMode,
                    io::DebugRejectionKind::Other => live::RejectionKind::Other(r.code.clone()),
                },
                code: r.code.clone(),
                message: r.message.clone(),
                raw: raw.into(),
            })
        }
    }
}
