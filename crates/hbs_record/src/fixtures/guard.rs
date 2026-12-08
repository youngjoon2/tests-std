//! Independent hand values for the stage-3 guard's newly distinguishable refusals.

use crate::{
    ActionEvent, ActionOutcome, Event, EventBody, LimitRefusal, RefusalError, WriteSpanCause,
};
use hbs_schema::fixtures::{digest, name, step, volts};
use hbs_schema::{LimitNote, ScopeSeg, Source, Value};

pub const TEXT_GUARD_REFUSALS: &str =
    include_str!("../../../../fixtures/s3/runs/guard-refusals.lines");

pub fn guard_refusals() -> Vec<Event> {
    let errors = [
        RefusalError::LimitRefused(vec![LimitRefusal::BelowRatingMin(
            LimitNote {
                limit: "rating".to_owned(),
                limit_kind: name("voltage"),
                bound: volts(5, 0),
                got: volts(4, 0),
                from: "arg:voltage".to_owned(),
            }
            .into(),
        )]),
        RefusalError::SpanUnavailable {
            from: "arg:addr".to_owned(),
            got: Box::new(Value::Address(0x08000000).into()),
            cause: WriteSpanCause::Missing,
        },
        RefusalError::SpanUnavailable {
            from: "arg:addr".to_owned(),
            got: Box::new(Value::Address(0x08000000).into()),
            cause: WriteSpanCause::Zero,
        },
        RefusalError::SpanUnavailable {
            from: "arg:addr".to_owned(),
            got: Box::new(Value::Address(u64::MAX).into()),
            cause: WriteSpanCause::Overflow,
        },
    ];
    errors
        .into_iter()
        .enumerate()
        .map(|(n, error)| Event {
            n: n as u64,
            source: Source::Simulated,
            body: EventBody::Action(ActionEvent {
                step: step(&digest('a'), 4, &[ScopeSeg::File, ScopeSeg::Test(1)]),
                role: name(if n == 0 { "main" } else { "probe" }),
                verb: name(if n == 0 { "set" } else { "write32" }),
                args: Vec::new(),
                t: None,
                clock: None,
                outcome: ActionOutcome::Refused(error),
                below_min: Vec::new(),
                detail: None,
                engine_release: false,
            }),
            redacted: None,
        })
        .collect()
}
