//! The closed spelling tables and the verdict functions.
//!
//! The expected spellings are written here by hand from contract 14 (plan section 3.2):
//! effect classes from design 2, origins and sources from design 1, clock names from
//! design 1, verdict words and reasons from design 6.5 and 6.7.

use std::collections::HashSet;

use hbs_schema::{
    ClockName, EffectClass, InconclusiveReason, NotEvaluatedReason, Origin, SkipReason, Source,
    Verdict, VerdictKind,
};

/// Texts that are near a spelling and are not one.
const NOT_SPELLINGS: [&str; 6] = ["", " ", "Pass", "PASS", "pass ", "de-energize"];

#[test]
fn effect_classes_have_their_spellings() {
    let table = [
        (EffectClass::Observe, "observe"),
        (EffectClass::Setpoint, "setpoint"),
        (EffectClass::Stimulate, "stimulate"),
        (EffectClass::Energize, "energize"),
        (EffectClass::DeEnergize, "de_energize"),
        (EffectClass::Destructive, "destructive"),
        (EffectClass::Unguarded, "unguarded"),
    ];
    for (label, spelling) in table {
        assert_eq!(label.as_str(), spelling);
        assert_eq!(EffectClass::parse(spelling), Some(label));
    }
    for text in NOT_SPELLINGS
        .into_iter()
        .chain(["Observe", "deenergize", "de_energise"])
    {
        assert_eq!(EffectClass::parse(text), None, "{text:?}");
    }
}

#[test]
fn origins_have_their_spellings() {
    let table = [
        (Origin::Commanded, "commanded"),
        (Origin::Acknowledged, "acknowledged"),
        (Origin::CommandedUnconfirmed, "commanded_unconfirmed"),
        (Origin::SetpointReadback, "setpoint_readback"),
        (Origin::Measured, "measured"),
        (Origin::Unknown, "unknown"),
        (Origin::Computed, "computed"),
    ];
    for (label, spelling) in table {
        assert_eq!(label.as_str(), spelling);
        assert_eq!(Origin::parse(spelling), Some(label));
    }
    // The table of all origins is the spelling table, in its order (record version 5 orders
    // the origins of one argument by it).
    let all: Vec<Origin> = table.iter().map(|(label, _)| *label).collect();
    assert_eq!(Origin::ALL.to_vec(), all);
    for (place, label) in Origin::ALL.iter().enumerate() {
        assert_eq!(usize::from(label.table_place()), place, "{label:?}");
    }
    for text in NOT_SPELLINGS
        .into_iter()
        .chain(["Measured", "readback", "commanded (unconfirmed)"])
    {
        assert_eq!(Origin::parse(text), None, "{text:?}");
    }
}

#[test]
fn the_origin_order_rises_from_unknown_to_measured() {
    // unknown < commanded_unconfirmed < commanded < acknowledged < setpoint_readback < measured
    let rising = [
        Origin::Unknown,
        Origin::CommandedUnconfirmed,
        Origin::Commanded,
        Origin::Acknowledged,
        Origin::SetpointReadback,
        Origin::Measured,
    ];
    let ranks: Vec<Option<u8>> = rising.iter().map(Origin::rank).collect();
    assert_eq!(ranks, [0, 1, 2, 3, 4, 5].map(Some));
    for (place, origin) in rising.iter().enumerate() {
        for (other, ceiling) in rising.iter().enumerate() {
            assert_eq!(
                origin.at_most(ceiling),
                place <= other,
                "{origin:?} {ceiling:?}"
            );
        }
    }
}

/// ADR 0059: a computed value stands off the ladder. It has no rank, it is allowed only under a
/// computed ceiling, and no origin of the ladder is allowed under a computed ceiling. The slips:
/// a rank given to it (a computed output passing a measured ceiling, or the reverse), or a
/// computed value refused under its own declaration.
#[test]
fn a_computed_origin_is_off_the_ladder_and_matches_only_itself() {
    assert_eq!(Origin::Computed.rank(), None);
    assert!(Origin::Computed.at_most(&Origin::Computed));
    assert!(!Origin::Computed.is_weak());
    for origin in Origin::ALL {
        if origin != Origin::Computed {
            assert!(!Origin::Computed.at_most(&origin), "{origin:?}");
            assert!(!origin.at_most(&Origin::Computed), "{origin:?}");
        }
    }
}

#[test]
fn only_unknown_and_commanded_unconfirmed_are_weak() {
    assert!(Origin::Unknown.is_weak());
    assert!(Origin::CommandedUnconfirmed.is_weak());
    assert!(!Origin::Commanded.is_weak());
    assert!(!Origin::Acknowledged.is_weak());
    assert!(!Origin::SetpointReadback.is_weak());
    assert!(!Origin::Measured.is_weak());
}

#[test]
fn sources_have_their_spellings() {
    let table = [(Source::Simulated, "simulated"), (Source::Bench, "bench")];
    for (label, spelling) in table {
        assert_eq!(label.as_str(), spelling);
        assert_eq!(Source::parse(spelling), Some(label));
    }
    for text in NOT_SPELLINGS
        .into_iter()
        .chain(["Simulated", "simulation", "sim"])
    {
        assert_eq!(Source::parse(text), None, "{text:?}");
    }
}

#[test]
fn clock_names_have_their_spellings() {
    let table = [
        (ClockName::Engine, "engine"),
        (ClockName::Adapter, "adapter"),
        (ClockName::Device, "device"),
        (ClockName::Virtual, "virtual"),
    ];
    for (label, spelling) in table {
        assert_eq!(label.as_str(), spelling);
        assert_eq!(ClockName::parse(spelling), Some(label));
    }
    for text in NOT_SPELLINGS.into_iter().chain(["Engine", "host", "wall"]) {
        assert_eq!(ClockName::parse(text), None, "{text:?}");
    }
}

#[test]
fn verdict_words_have_their_spellings() {
    let table = [
        (VerdictKind::Pass, "pass"),
        (VerdictKind::Fail, "fail"),
        (VerdictKind::Inconclusive, "inconclusive"),
        (VerdictKind::NotEvaluated, "not_evaluated"),
        (VerdictKind::Error, "error"),
        (VerdictKind::Skipped, "skipped"),
        (VerdictKind::Aborted, "aborted"),
        (VerdictKind::NoVerdict, "no_verdict"),
    ];
    for (label, spelling) in table {
        assert_eq!(label.as_str(), spelling);
        assert_eq!(VerdictKind::parse(spelling), Some(label));
    }
    for text in NOT_SPELLINGS
        .into_iter()
        .chain(["passed", "not evaluated", "noverdict"])
    {
        assert_eq!(VerdictKind::parse(text), None, "{text:?}");
    }
}

#[test]
fn reasons_have_their_spellings() {
    let inconclusive = [
        (InconclusiveReason::PausedInWindow, "paused_in_window"),
        (InconclusiveReason::NoSample, "no_sample"),
        (InconclusiveReason::EdgeStraddle, "edge_straddle"),
        (InconclusiveReason::ObservationGap, "observation_gap"),
        (InconclusiveReason::TooFewSamples, "too_few_samples"),
        (InconclusiveReason::WeakOrigin, "weak_origin"),
        (InconclusiveReason::NoOperator, "no_operator"),
        (InconclusiveReason::OperatorTimeout, "operator_timeout"),
        (InconclusiveReason::SamplesLost, "samples_lost"),
    ];
    for (label, spelling) in inconclusive {
        assert_eq!(label.as_str(), spelling);
        assert_eq!(InconclusiveReason::parse(spelling), Some(label));
    }
    let not_evaluated = [
        (NotEvaluatedReason::EarlierFailure, "earlier_failure"),
        (NotEvaluatedReason::EarlierError, "earlier_error"),
        (NotEvaluatedReason::Stopped, "stopped"),
        (NotEvaluatedReason::SafetyRequested, "safety_requested"),
        (NotEvaluatedReason::ControlLost, "control_lost"),
        (NotEvaluatedReason::PortLost, "port_lost"),
        (NotEvaluatedReason::IdleExpired, "idle_expired"),
        (NotEvaluatedReason::PauseExpired, "pause_expired"),
        (NotEvaluatedReason::SafePlanUnstored, "safe_plan_unstored"),
        (NotEvaluatedReason::Suspended, "suspended"),
        (NotEvaluatedReason::IdentityMismatch, "identity_mismatch"),
        (NotEvaluatedReason::RunError, "run_error"),
        (NotEvaluatedReason::NoOperator, "no_operator"),
        (NotEvaluatedReason::OperatorTimeout, "operator_timeout"),
    ];
    for (label, spelling) in not_evaluated {
        assert_eq!(label.as_str(), spelling);
        assert_eq!(NotEvaluatedReason::parse(spelling), Some(label));
    }
    let skipped = [
        (SkipReason::NotApplicable, "not_applicable"),
        (SkipReason::FeatureMissing, "feature_missing"),
    ];
    for (label, spelling) in skipped {
        assert_eq!(label.as_str(), spelling);
        assert_eq!(SkipReason::parse(spelling), Some(label));
    }

    // A reason of one verdict is not a reason of another.
    assert_eq!(InconclusiveReason::parse("earlier_failure"), None);
    assert_eq!(NotEvaluatedReason::parse("weak_origin"), None);
    assert_eq!(SkipReason::parse("no_sample"), None);
    for text in NOT_SPELLINGS {
        assert_eq!(InconclusiveReason::parse(text), None, "{text:?}");
        assert_eq!(NotEvaluatedReason::parse(text), None, "{text:?}");
        assert_eq!(SkipReason::parse(text), None, "{text:?}");
    }
}

/// Every verdict with its word and the spelling of its reason.
fn verdicts() -> [(Verdict, VerdictKind, Option<&'static str>); 30] {
    [
        (Verdict::Pass, VerdictKind::Pass, None),
        (Verdict::Fail, VerdictKind::Fail, None),
        (
            Verdict::Inconclusive(InconclusiveReason::PausedInWindow),
            VerdictKind::Inconclusive,
            Some("paused_in_window"),
        ),
        (
            Verdict::Inconclusive(InconclusiveReason::NoSample),
            VerdictKind::Inconclusive,
            Some("no_sample"),
        ),
        (
            Verdict::Inconclusive(InconclusiveReason::EdgeStraddle),
            VerdictKind::Inconclusive,
            Some("edge_straddle"),
        ),
        (
            Verdict::Inconclusive(InconclusiveReason::ObservationGap),
            VerdictKind::Inconclusive,
            Some("observation_gap"),
        ),
        (
            Verdict::Inconclusive(InconclusiveReason::TooFewSamples),
            VerdictKind::Inconclusive,
            Some("too_few_samples"),
        ),
        (
            Verdict::Inconclusive(InconclusiveReason::WeakOrigin),
            VerdictKind::Inconclusive,
            Some("weak_origin"),
        ),
        (
            Verdict::Inconclusive(InconclusiveReason::NoOperator),
            VerdictKind::Inconclusive,
            Some("no_operator"),
        ),
        (
            Verdict::Inconclusive(InconclusiveReason::OperatorTimeout),
            VerdictKind::Inconclusive,
            Some("operator_timeout"),
        ),
        (
            Verdict::Inconclusive(InconclusiveReason::SamplesLost),
            VerdictKind::Inconclusive,
            Some("samples_lost"),
        ),
        (
            Verdict::NotEvaluated(NotEvaluatedReason::EarlierFailure),
            VerdictKind::NotEvaluated,
            Some("earlier_failure"),
        ),
        (
            Verdict::NotEvaluated(NotEvaluatedReason::EarlierError),
            VerdictKind::NotEvaluated,
            Some("earlier_error"),
        ),
        (
            Verdict::NotEvaluated(NotEvaluatedReason::Stopped),
            VerdictKind::NotEvaluated,
            Some("stopped"),
        ),
        (
            Verdict::NotEvaluated(NotEvaluatedReason::SafetyRequested),
            VerdictKind::NotEvaluated,
            Some("safety_requested"),
        ),
        (
            Verdict::NotEvaluated(NotEvaluatedReason::ControlLost),
            VerdictKind::NotEvaluated,
            Some("control_lost"),
        ),
        (
            Verdict::NotEvaluated(NotEvaluatedReason::PortLost),
            VerdictKind::NotEvaluated,
            Some("port_lost"),
        ),
        (
            Verdict::NotEvaluated(NotEvaluatedReason::IdleExpired),
            VerdictKind::NotEvaluated,
            Some("idle_expired"),
        ),
        (
            Verdict::NotEvaluated(NotEvaluatedReason::PauseExpired),
            VerdictKind::NotEvaluated,
            Some("pause_expired"),
        ),
        (
            Verdict::NotEvaluated(NotEvaluatedReason::SafePlanUnstored),
            VerdictKind::NotEvaluated,
            Some("safe_plan_unstored"),
        ),
        (
            Verdict::NotEvaluated(NotEvaluatedReason::Suspended),
            VerdictKind::NotEvaluated,
            Some("suspended"),
        ),
        (
            Verdict::NotEvaluated(NotEvaluatedReason::IdentityMismatch),
            VerdictKind::NotEvaluated,
            Some("identity_mismatch"),
        ),
        (
            Verdict::NotEvaluated(NotEvaluatedReason::RunError),
            VerdictKind::NotEvaluated,
            Some("run_error"),
        ),
        (
            Verdict::NotEvaluated(NotEvaluatedReason::NoOperator),
            VerdictKind::NotEvaluated,
            Some("no_operator"),
        ),
        (
            Verdict::NotEvaluated(NotEvaluatedReason::OperatorTimeout),
            VerdictKind::NotEvaluated,
            Some("operator_timeout"),
        ),
        (Verdict::Error, VerdictKind::Error, None),
        (
            Verdict::Skipped(SkipReason::NotApplicable),
            VerdictKind::Skipped,
            Some("not_applicable"),
        ),
        (
            Verdict::Skipped(SkipReason::FeatureMissing),
            VerdictKind::Skipped,
            Some("feature_missing"),
        ),
        (Verdict::Aborted, VerdictKind::Aborted, None),
        (Verdict::NoVerdict, VerdictKind::NoVerdict, None),
    ]
}

#[test]
fn a_verdict_gives_its_word_and_its_reason() {
    for (verdict, kind, reason) in verdicts() {
        assert_eq!(verdict.kind(), kind, "{verdict:?}");
        assert_eq!(verdict.reason(), reason, "{verdict:?}");
    }
}

#[test]
fn a_verdict_is_made_again_from_its_word_and_its_reason() {
    for (verdict, kind, reason) in verdicts() {
        assert_eq!(Verdict::from_parts(kind, reason), Some(verdict));
    }
}

#[test]
fn a_word_that_carries_a_reason_is_no_verdict_without_one_of_its_own() {
    for kind in [
        VerdictKind::Inconclusive,
        VerdictKind::NotEvaluated,
        VerdictKind::Skipped,
    ] {
        assert_eq!(Verdict::from_parts(kind, None), None, "{kind:?}");
        assert_eq!(Verdict::from_parts(kind, Some("")), None, "{kind:?}");
        assert_eq!(Verdict::from_parts(kind, Some("because")), None, "{kind:?}");
    }
    // The reason of another word.
    assert_eq!(
        Verdict::from_parts(VerdictKind::Inconclusive, Some("earlier_failure")),
        None
    );
    assert_eq!(
        Verdict::from_parts(VerdictKind::NotEvaluated, Some("not_applicable")),
        None
    );
    assert_eq!(
        Verdict::from_parts(VerdictKind::Skipped, Some("weak_origin")),
        None
    );
}

#[test]
fn a_word_that_carries_no_reason_is_no_verdict_with_one() {
    for kind in [
        VerdictKind::Pass,
        VerdictKind::Fail,
        VerdictKind::Error,
        VerdictKind::Aborted,
        VerdictKind::NoVerdict,
    ] {
        // Not even with a spelling that is a reason elsewhere: the reason is not dropped.
        assert_eq!(
            Verdict::from_parts(kind, Some("weak_origin")),
            None,
            "{kind:?}"
        );
        assert_eq!(Verdict::from_parts(kind, Some("")), None, "{kind:?}");
    }
}

#[test]
fn a_verdict_is_a_key_with_its_reason_and_a_copy_is_the_same_verdict() {
    // Twenty-nine verdicts, twenty-nine keys: two reasons of one word are two keys, so a hash or
    // an equality that looked at the word alone would merge them (`no_operator` of 판정 불가 and
    // of 미평가 among them).
    let keys: HashSet<Verdict> = verdicts()
        .into_iter()
        .map(|(verdict, _, _)| verdict)
        .collect();
    assert_eq!(keys.len(), 30);
    for (verdict, _, _) in verdicts() {
        let copy = verdict;
        assert_eq!(copy, verdict);
        assert!(keys.contains(&copy), "{copy:?}");
    }
}

#[test]
fn the_weights_order_aborted_error_fail_inconclusive_pass() {
    let weight = |verdict: Verdict| verdict.weight();
    let pass = weight(Verdict::Pass);
    let inconclusive = weight(Verdict::Inconclusive(InconclusiveReason::WeakOrigin));
    let fail = weight(Verdict::Fail);
    let error = weight(Verdict::Error);
    let aborted = weight(Verdict::Aborted);
    assert_eq!(
        [pass, inconclusive, fail, error, aborted],
        [Some(1), Some(2), Some(3), Some(4), Some(5)]
    );
    // The reason does not change the weight.
    for (verdict, kind, _) in verdicts() {
        if kind == VerdictKind::Inconclusive {
            assert_eq!(verdict.weight(), inconclusive, "{verdict:?}");
        }
    }
}

#[test]
fn not_evaluated_skipped_and_no_verdict_carry_no_weight() {
    for (verdict, kind, _) in verdicts() {
        let weightless = matches!(
            kind,
            VerdictKind::NotEvaluated | VerdictKind::Skipped | VerdictKind::NoVerdict
        );
        assert_eq!(verdict.weight().is_none(), weightless, "{verdict:?}");
    }
    // No verdict is never a pass: not the same value, not the same word, no weight to win with.
    assert_ne!(Verdict::NoVerdict, Verdict::Pass);
    assert_ne!(Verdict::NoVerdict.kind(), Verdict::Pass.kind());
    assert_eq!(Verdict::NoVerdict.weight(), None);
}
