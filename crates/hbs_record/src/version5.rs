//! The new labels and values of record version 5 (contract change P2-C, ADR 0057-0059;
//! `hbs_record.md`, "기록 판 5"): the layer of a bench value, the header's suite, the line of a
//! suite's stop, and an entry of a computed value's inputs.
//!
//! The types are real; the layer of a value is `hbs_schema::BenchLayer` and the stop words are
//! `hbs_schema::StopOn` (one spelling table each, shared with the bench model).
//! [`RECORD_VERSION`](crate::RECORD_VERSION) was raised to 5 once, and the shares of the
//! packages stand in it together. Package CALC-N1 (merged first, it raised the version) added the
//! computed inputs of the `command_value`, `let` and verdict lines. Package LB-N added the inputs
//! `bench` and `bench_local` ([`InputKind`](crate::InputKind)) and the layers of a header device
//! ([`DeviceIdentity::layer`](crate::DeviceIdentity::layer)). Package SUITE-N1 added the suite's
//! share: [`Header::suite`](crate::Header::suite), [`EventBody::SuiteStop`](crate::EventBody),
//! the spellings `suite` and `suite_scope` of [`InputKind`](crate::InputKind), `suite_setup` and
//! `suite_teardown` of [`ScopeKind`](crate::ScopeKind), `suite_setup_failed` of
//! [`Flow`](crate::Flow) and `suite_stopped` of [`NotRunReason`](crate::NotRunReason), with the
//! fold's rules 1 to 3 and the exit code.

use hbs_schema::{
    BenchLayer, ClockName, Digest, Name, Nanos, Origin, StepRef, StopOn, VerdictKind,
};

/// The layers of one device's values (header `bench.devices[].layer`): the layer of each key
/// that has a value, in the order `address`, `unit`, `expect`, `settings`. `None`: neither
/// layer writes that key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DeviceLayers {
    pub address: Option<BenchLayer>,
    pub unit: Option<BenchLayer>,
    pub expect: Option<BenchLayer>,
    pub settings: Option<BenchLayer>,
}

/// The header member `suite` of a suite run: the suite's name, the digest of the suite file
/// (the same as its `suite` input) and its stop policy (an empty list is written `[]`).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SuiteHeader {
    pub name: Name,
    pub input: Digest,
    pub stop_on: Vec<StopOn>,
}

/// The line `suite_stop`: a test whose verdict the stop policy names has ended, right after
/// its `leave`. `verdict` is that test's verdict word without its reason (`fail`,
/// `inconclusive` or `error`: the line holds no reason, and a stop word names a verdict word
/// whatever its reason); `at` and `clock` are the engine's.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SuiteStopEvent {
    pub step: StepRef,
    pub verdict: VerdictKind,
    pub at: Nanos,
    pub clock: ClockName,
}

/// One entry of a computed value's inputs (`from` of a `command_value` line, `computed_from` of
/// a `let` or verdict line): an argument and an origin its value rests on. An argument whose
/// value is itself computed is listed with the origins that value rests on, so `origin` is
/// never the computed origin itself.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ComputedInput {
    pub arg: Name,
    pub origin: Origin,
    /// A value this entry stands for is a word its field declares "not known" (L5, judgment
    /// J132 4): a condition on the computed value is neither true nor false, as one on that
    /// value is. The member `weak` with its one spelling `not_known`, written only when true.
    pub not_known: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A device with no layered key has no layer, and a header member is a value of the
    /// contract's parts (`hbs_record.md`, record version 5). Catches a default that invents a
    /// layer for a key neither layer writes.
    #[test]
    fn the_spellings_of_version_5_are_the_contracts() {
        let nothing = DeviceLayers::default();
        assert_eq!(
            [
                nothing.address,
                nothing.unit,
                nothing.expect,
                nothing.settings
            ],
            [None; 4]
        );
        let local = DeviceLayers {
            address: Some(BenchLayer::Local),
            ..DeviceLayers::default()
        };
        assert_eq!(local.address.map(|layer| layer.as_str()), Some("local"));
        assert_eq!(local.expect, None);
        let stop: Vec<&str> = StopOn::ALL.iter().map(StopOn::as_str).collect();
        assert_eq!(stop, ["fail", "inconclusive", "error"]);
    }
}
