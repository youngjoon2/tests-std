//! The fixed labels: effect class, origin, source, clock name and verdict.
//!
//! Every label has one spelling. The spelling tables are closed: `parse` knows exactly the
//! spellings `as_str` gives, with the same letter case, and nothing near them. A spelling
//! this version does not know is the caller's to keep as written; no label stands in for it.

/// Gives a label its spelling table: `as_str` and its inverse `parse`, from one list.
macro_rules! spellings {
    ($label:ident { $($variant:ident => $spelling:literal),+ $(,)? }) => {
        impl $label {
            /// The spelling of this label.
            pub fn as_str(&self) -> &'static str {
                match self {
                    $(Self::$variant => $spelling,)+
                }
            }

            /// The label with exactly this spelling. `None` for every other text.
            pub fn parse(text: &str) -> Option<Self> {
                match text {
                    $($spelling => Some(Self::$variant),)+
                    _ => None,
                }
            }
        }
    };
}
pub(crate) use spellings;

/// What a verb does to the device under test, as its type declares it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum EffectClass {
    Observe,
    Setpoint,
    Stimulate,
    Energize,
    DeEnergize,
    Destructive,
    Unguarded,
}

spellings!(EffectClass {
    Observe => "observe",
    Setpoint => "setpoint",
    Stimulate => "stimulate",
    Energize => "energize",
    DeEnergize => "de_energize",
    Destructive => "destructive",
    Unguarded => "unguarded",
});

/// How a value is known. The type definition sets the ceiling; an adapter may only report
/// a lower one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Origin {
    /// The value that was sent. The device's answer was not looked at.
    Commanded,
    /// The device answered that it took the value.
    Acknowledged,
    /// Sent, with no way to confirm.
    CommandedUnconfirmed,
    /// The setting read back from the device.
    SetpointReadback,
    /// Measured by the device.
    Measured,
    Unknown,
    /// Computed by a code command from its arguments (ADR 0059, package CALC-N1). No device
    /// gave it: the origins of its inputs travel with it (`hbs_record`'s list of inputs). It
    /// stands off the ladder of [`Origin::rank`].
    Computed,
}

spellings!(Origin {
    Commanded => "commanded",
    Acknowledged => "acknowledged",
    CommandedUnconfirmed => "commanded_unconfirmed",
    SetpointReadback => "setpoint_readback",
    Measured => "measured",
    Unknown => "unknown",
    Computed => "computed",
});

impl Origin {
    /// Every origin in the order of the spelling table (`hbs_schema.md` 7): the order of the
    /// origins of one argument in a list of inputs (`hbs_record.md`, record version 5).
    pub const ALL: [Origin; 7] = [
        Origin::Commanded,
        Origin::Acknowledged,
        Origin::CommandedUnconfirmed,
        Origin::SetpointReadback,
        Origin::Measured,
        Origin::Unknown,
        Origin::Computed,
    ];

    /// Whether a condition on a value of this origin is neither true nor false: `Unknown`
    /// and `CommandedUnconfirmed`. A computed value is weak by its inputs, which this label
    /// does not hold (`hbs_engine.md`, "계산 코드 명령").
    pub fn is_weak(&self) -> bool {
        matches!(self, Origin::Unknown | Origin::CommandedUnconfirmed)
    }

    /// The place in the order used for "an adapter may only lower", from 0 for `Unknown` to
    /// 5 for `Measured`: `Unknown`, `CommandedUnconfirmed`, `Commanded`, `Acknowledged`,
    /// `SetpointReadback`, `Measured`. An origin is above another when its rank is greater.
    /// `None` for `Computed`, which is not on the ladder: it is held against no other origin
    /// (ADR 0059).
    pub fn rank(&self) -> Option<u8> {
        match self {
            Origin::Unknown => Some(0),
            Origin::CommandedUnconfirmed => Some(1),
            Origin::Commanded => Some(2),
            Origin::Acknowledged => Some(3),
            Origin::SetpointReadback => Some(4),
            Origin::Measured => Some(5),
            Origin::Computed => None,
        }
    }

    /// Whether this origin may stand where `ceiling` is the highest allowed: at or below it on
    /// the ladder of [`Origin::rank`]. An origin off the ladder (`Computed`) is allowed only
    /// where the ceiling is itself, and no origin of the ladder is allowed under it: a computed
    /// value is held against its declaration by equality (ADR 0059).
    pub fn at_most(&self, ceiling: &Origin) -> bool {
        match (self.rank(), ceiling.rank()) {
            (Some(rank), Some(highest)) => rank <= highest,
            _ => self == ceiling,
        }
    }

    /// The place of this origin in [`Origin::ALL`], the order of the spelling table.
    pub fn table_place(&self) -> u8 {
        match self {
            Origin::Commanded => 0,
            Origin::Acknowledged => 1,
            Origin::CommandedUnconfirmed => 2,
            Origin::SetpointReadback => 3,
            Origin::Measured => 4,
            Origin::Unknown => 5,
            Origin::Computed => 6,
        }
    }
}

/// What produced a value or a record line. Only the host writes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Source {
    Simulated,
    Bench,
}

spellings!(Source {
    Simulated => "simulated",
    Bench => "bench",
});

/// The clock a time value belongs to. Every time value travels with one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ClockName {
    Engine,
    Adapter,
    Device,
    Virtual,
}

spellings!(ClockName {
    Engine => "engine",
    Adapter => "adapter",
    Device => "device",
    Virtual => "virtual",
});

/// Why a judging line could say neither pass nor fail.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum InconclusiveReason {
    PausedInWindow,
    NoSample,
    EdgeStraddle,
    ObservationGap,
    TooFewSamples,
    WeakOrigin,
    /// An `ask` the run had no person to ask (record version 4, package FX-ASK1): 운영자 없음 /
    /// No operator.
    NoOperator,
    /// An `ask` no person answered within the limit (record version 4): 운영자 응답 시간 넘김 /
    /// Operator did not answer in time.
    OperatorTimeout,
    /// An aggregate reading whose basis lost samples or does not cover its window (record version
    /// 7, ADR 0061 decision 8): 표본 잃음 / Samples lost.
    SamplesLost,
}

spellings!(InconclusiveReason {
    PausedInWindow => "paused_in_window",
    NoSample => "no_sample",
    EdgeStraddle => "edge_straddle",
    ObservationGap => "observation_gap",
    TooFewSamples => "too_few_samples",
    WeakOrigin => "weak_origin",
    NoOperator => "no_operator",
    OperatorTimeout => "operator_timeout",
    SamplesLost => "samples_lost",
});

/// Why a judging line was not evaluated.
///
/// Besides the failure or the error before it, the reason is the end of the run that cut the
/// line when nothing failed before it: a person's stop (record version 2), or another end
/// (record version 3, FX-ENG5). The spelling of an end is the one of `hbs_record`'s
/// `NotRunReason`, and its word is that end's: 미평가(안전 상태로) / Not evaluated (Make safe).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum NotEvaluatedReason {
    EarlierFailure,
    EarlierError,
    /// A person's stop cut the line: no failure and no error came before it (record version 2,
    /// FR judgment D-1). Its word is the stop's: 미평가(정지) / Not evaluated (Stop).
    Stopped,
    /// A person's "make safe" cut the line (record version 3, FX-ENG5).
    SafetyRequested,
    /// The lost control side cut the line (record version 3, FX-ENG5).
    ControlLost,
    /// The lost port or connection cut the line (record version 3, FX-ENG5).
    PortLost,
    /// The expired idle limit cut the line (record version 3, FX-ENG5).
    IdleExpired,
    /// The expired pause limit cut the line (record version 3, FX-ENG5).
    PauseExpired,
    /// A safe plan that was not stored cut the line (record version 3, FX-ENG5).
    SafePlanUnstored,
    /// The host's suspend cut the line (record version 3, FX-ENG5).
    Suspended,
    /// An identity mismatch cut the line (record version 3, FX-ENG5).
    IdentityMismatch,
    /// Another error that ended the run cut the line (record version 3, FX-ENG5).
    RunError,
    /// An `operator` line the run had no person to ask cut the line's test (record version 4,
    /// package FX-ASK1). Its word is the cut's: 미평가(운영자 없음) / Not evaluated (No operator).
    NoOperator,
    /// An `operator` line no person confirmed within the limit cut the line's test (record
    /// version 4): 미평가(운영자 응답 시간 넘김).
    OperatorTimeout,
}

spellings!(NotEvaluatedReason {
    EarlierFailure => "earlier_failure",
    EarlierError => "earlier_error",
    Stopped => "stopped",
    SafetyRequested => "safety_requested",
    ControlLost => "control_lost",
    PortLost => "port_lost",
    IdleExpired => "idle_expired",
    PauseExpired => "pause_expired",
    SafePlanUnstored => "safe_plan_unstored",
    Suspended => "suspended",
    IdentityMismatch => "identity_mismatch",
    RunError => "run_error",
    NoOperator => "no_operator",
    OperatorTimeout => "operator_timeout",
});

/// Why a test was skipped.
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SkipReason {
    NotApplicable,
    FeatureMissing,
}

spellings!(SkipReason {
    NotApplicable => "not_applicable",
    FeatureMissing => "feature_missing",
});

/// A verdict with its reason. `NoVerdict` is the verdict of a test that ran to its end
/// without a judging line; it is never a pass.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Verdict {
    Pass,
    Fail,
    Inconclusive(InconclusiveReason),
    NotEvaluated(NotEvaluatedReason),
    Error,
    Skipped(SkipReason),
    Aborted,
    NoVerdict,
}

/// The eight verdict words without their reasons.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VerdictKind {
    Pass,
    Fail,
    Inconclusive,
    NotEvaluated,
    Error,
    Skipped,
    Aborted,
    NoVerdict,
}

spellings!(VerdictKind {
    Pass => "pass",
    Fail => "fail",
    Inconclusive => "inconclusive",
    NotEvaluated => "not_evaluated",
    Error => "error",
    Skipped => "skipped",
    Aborted => "aborted",
    NoVerdict => "no_verdict",
});

impl Verdict {
    /// The verdict word without its reason.
    pub fn kind(&self) -> VerdictKind {
        match self {
            Verdict::Pass => VerdictKind::Pass,
            Verdict::Fail => VerdictKind::Fail,
            Verdict::Inconclusive(_) => VerdictKind::Inconclusive,
            Verdict::NotEvaluated(_) => VerdictKind::NotEvaluated,
            Verdict::Error => VerdictKind::Error,
            Verdict::Skipped(_) => VerdictKind::Skipped,
            Verdict::Aborted => VerdictKind::Aborted,
            Verdict::NoVerdict => VerdictKind::NoVerdict,
        }
    }

    /// The spelling of the reason, for the three verdicts that carry one.
    pub fn reason(&self) -> Option<&'static str> {
        match self {
            Verdict::Inconclusive(reason) => Some(reason.as_str()),
            Verdict::NotEvaluated(reason) => Some(reason.as_str()),
            Verdict::Skipped(reason) => Some(reason.as_str()),
            Verdict::Pass
            | Verdict::Fail
            | Verdict::Error
            | Verdict::Aborted
            | Verdict::NoVerdict => None,
        }
    }

    /// The verdict made of a word and a reason spelling: the inverse of [`Verdict::kind`]
    /// and [`Verdict::reason`]. `None` when a word that carries a reason comes without one
    /// or with a spelling that is not one of its reasons, and when a word that carries none
    /// comes with one. Nothing is dropped and nothing is filled in.
    pub fn from_parts(kind: VerdictKind, reason: Option<&str>) -> Option<Verdict> {
        match (kind, reason) {
            (VerdictKind::Pass, None) => Some(Verdict::Pass),
            (VerdictKind::Fail, None) => Some(Verdict::Fail),
            (VerdictKind::Error, None) => Some(Verdict::Error),
            (VerdictKind::Aborted, None) => Some(Verdict::Aborted),
            (VerdictKind::NoVerdict, None) => Some(Verdict::NoVerdict),
            (VerdictKind::Inconclusive, Some(reason)) => {
                InconclusiveReason::parse(reason).map(Verdict::Inconclusive)
            }
            (VerdictKind::NotEvaluated, Some(reason)) => {
                NotEvaluatedReason::parse(reason).map(Verdict::NotEvaluated)
            }
            (VerdictKind::Skipped, Some(reason)) => SkipReason::parse(reason).map(Verdict::Skipped),
            (
                VerdictKind::Pass
                | VerdictKind::Fail
                | VerdictKind::Error
                | VerdictKind::Aborted
                | VerdictKind::NoVerdict,
                Some(_),
            )
            | (
                VerdictKind::Inconclusive | VerdictKind::NotEvaluated | VerdictKind::Skipped,
                None,
            ) => None,
        }
    }

    /// The weight used when a parent takes the heaviest verdict of its children: `Pass` 1,
    /// `Inconclusive` 2, `Fail` 3, `Error` 4, `Aborted` 5. `NotEvaluated`, `Skipped` and
    /// `NoVerdict` carry no weight.
    pub fn weight(&self) -> Option<u8> {
        match self {
            Verdict::Pass => Some(1),
            Verdict::Inconclusive(_) => Some(2),
            Verdict::Fail => Some(3),
            Verdict::Error => Some(4),
            Verdict::Aborted => Some(5),
            Verdict::NotEvaluated(_) | Verdict::Skipped(_) | Verdict::NoVerdict => None,
        }
    }
}

/// The layer of a bench that wrote a value (ADR 0057): the shared bench file the team commits
/// (`벤치 파일`) or this PC's local layer (`벤치 로컬 층`). The bench model (`hbs_bench::local`)
/// and the record (`hbs_record::version5`, record version 5) use the one spelling table.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BenchLayer {
    Shared,
    Local,
}

spellings!(BenchLayer {
    Shared => "shared",
    Local => "local",
});

impl BenchLayer {
    /// The two layers, shared first.
    pub const ALL: [BenchLayer; 2] = [BenchLayer::Shared, BenchLayer::Local];
}

/// A word of a run suite's stop policy (`stop_on`, ADR 0058): after a test whose verdict the
/// word names has ended, the suite's remaining selected tests are not run (`hbs_bench.md` 34,
/// `hbs_record.md` record version 5). The spellings are the verdict words they name.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StopOn {
    Fail,
    Inconclusive,
    Error,
}

spellings!(StopOn {
    Fail => "fail",
    Inconclusive => "inconclusive",
    Error => "error",
});

impl StopOn {
    /// The three words, in the order of the spelling table.
    pub const ALL: [StopOn; 3] = [StopOn::Fail, StopOn::Inconclusive, StopOn::Error];

    /// Whether a test of this verdict stops the suite: `Fail` for 실패, `Inconclusive` for
    /// 판정 불가 whatever its reason, `Error` for 오류. No word names the other verdicts:
    /// 중단 and 미평가 already end with a cut run, and 통과, 건너뜀 and 판정 없음 judged nothing
    /// that fails.
    pub fn stops(&self, verdict: &Verdict) -> bool {
        matches!(
            (self, verdict),
            (StopOn::Fail, Verdict::Fail)
                | (StopOn::Inconclusive, Verdict::Inconclusive(_))
                | (StopOn::Error, Verdict::Error)
        )
    }
}

#[cfg(test)]
mod stop_on_tests {
    use super::*;

    /// The bench layers are spelled `shared` and `local` (`hbs_record.md`, record version 5) and
    /// read back. Catches a renamed spelling and a parse of another letter case.
    #[test]
    fn each_bench_layer_reads_back() {
        let spelled: Vec<&str> = BenchLayer::ALL.iter().map(BenchLayer::as_str).collect();
        assert_eq!(spelled, ["shared", "local"]);
        for layer in BenchLayer::ALL {
            assert_eq!(BenchLayer::parse(layer.as_str()), Some(layer));
        }
        assert_eq!(BenchLayer::parse("Local"), None);
    }

    /// The words are the verdict spellings of `hbs_bench.md` 34 and each reads back as itself.
    /// Catches a renamed word, a parse of another case, and a word that stops on a verdict it
    /// does not name (a `Fail` that stops on an error, an `Error` that stops on an abort).
    #[test]
    fn each_stop_word_reads_back_and_stops_on_its_own_verdict_only() {
        let words: Vec<&str> = StopOn::ALL.iter().map(StopOn::as_str).collect();
        assert_eq!(words, ["fail", "inconclusive", "error"]);
        for word in StopOn::ALL {
            assert_eq!(StopOn::parse(word.as_str()), Some(word));
            assert_eq!(
                VerdictKind::parse(word.as_str()).map(|kind| kind.as_str()),
                Some(word.as_str())
            );
        }
        assert_eq!(StopOn::parse("Fail"), None);
        assert_eq!(StopOn::parse("warn"), None);
        let verdicts = [
            Verdict::Pass,
            Verdict::Fail,
            Verdict::Inconclusive(InconclusiveReason::WeakOrigin),
            Verdict::NotEvaluated(NotEvaluatedReason::EarlierFailure),
            Verdict::Error,
            Verdict::Skipped(SkipReason::NotApplicable),
            Verdict::Aborted,
            Verdict::NoVerdict,
        ];
        for word in StopOn::ALL {
            let stopping: Vec<VerdictKind> = verdicts
                .iter()
                .filter(|verdict| word.stops(verdict))
                .map(Verdict::kind)
                .collect();
            let named = VerdictKind::parse(word.as_str())
                .into_iter()
                .collect::<Vec<_>>();
            assert_eq!(stopping, named, "{word:?}");
        }
    }
}
