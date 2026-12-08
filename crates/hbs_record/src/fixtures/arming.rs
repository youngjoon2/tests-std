//! Hand-written pair for the S3-C1b e addition to contract 53's open Detail.

use hbs_schema::{ClockName, Detail, Nanos, Source};

use crate::{ArmEvent, ArmState, Event, EventBody};

pub const TEXT_ARMING_CHECKS: &str =
    include_str!("../../../../fixtures/s3/runs/arming_checks.lines");

pub fn arming_checks() -> Event {
    Event {
        n: 0,
        source: Source::Simulated,
        body: EventBody::Arm(ArmEvent {
            state: ArmState::Armed,
            reason: Some(Detail {
                kind: "arming_checks".to_owned(),
                text: Some("example_device: worst_safe_ms=9000; nominal_lower_bound=not_checked; without_watchdog=true".to_owned()),
            }),
            at: Nanos(1000),
            clock: ClockName::Engine,
        }),
        redacted: None,
    }
}
