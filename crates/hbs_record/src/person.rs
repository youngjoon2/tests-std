//! The person lines of record version 4 (package FX-ASK1, `hbs_record.md`, section 「기록 판
//! 4: 사람의 줄」): what an `ask` asked and an `operator` told a person, and the answer.
//!
//! The answer has its own line kind (`ask`, `operator`); it is no reading of a device, so it
//! carries no [`Origin`](hbs_schema::Origin): a device has no way to say "a person answered".
//! The verdict of an `ask` stands on the `verdict` line of mode `ask` right after it.

use hbs_schema::{ClockName, InconclusiveReason, NotEvaluatedReason, StepRef, TimeSpan, Verdict};

use crate::spelling::spellings;

/// What a person answered a person line, or why no answer came.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OperatorAnswer {
    /// `ask`: yes.
    Yes,
    /// `ask`: no.
    No,
    /// `operator`: the person confirmed the step.
    Confirmed,
    /// The run had no person to ask (`hbs run`, a run under a permit, an engine before the app
    /// opened its channel).
    NoOperator,
    /// No answer came within the limit.
    Timeout,
}

spellings!(OperatorAnswer {
    Yes => "yes",
    No => "no",
    Confirmed => "confirmed",
    NoOperator => "none",
    Timeout => "timeout",
});

impl OperatorAnswer {
    /// Whether an `ask` line may have this answer: every one but `confirmed`.
    pub fn of_ask(self) -> bool {
        self != OperatorAnswer::Confirmed
    }

    /// Whether an `operator` line may have this answer: `confirmed`, `none`, `timeout`.
    pub fn of_operator(self) -> bool {
        matches!(
            self,
            OperatorAnswer::Confirmed | OperatorAnswer::NoOperator | OperatorAnswer::Timeout
        )
    }

    /// The verdict of an `ask` with this answer (design 6.6): yes passes, no fails, no answer is
    /// 판정 불가 with its reason. `None` for `confirmed`, no answer of an `ask`.
    pub fn ask_verdict(self) -> Option<Verdict> {
        match self {
            OperatorAnswer::Yes => Some(Verdict::Pass),
            OperatorAnswer::No => Some(Verdict::Fail),
            OperatorAnswer::NoOperator => {
                Some(Verdict::Inconclusive(InconclusiveReason::NoOperator))
            }
            OperatorAnswer::Timeout => {
                Some(Verdict::Inconclusive(InconclusiveReason::OperatorTimeout))
            }
            OperatorAnswer::Confirmed => None,
        }
    }

    /// Why an `operator` with this answer cut its test: the reason of the lines it cut. `None`
    /// when the person confirmed, and for the answers of an `ask`.
    pub fn cut(self) -> Option<NotEvaluatedReason> {
        match self {
            OperatorAnswer::NoOperator => Some(NotEvaluatedReason::NoOperator),
            OperatorAnswer::Timeout => Some(NotEvaluatedReason::OperatorTimeout),
            _ => None,
        }
    }
}

/// An `ask` or an `operator` line (record version 4): the step of the line, the text as the run
/// showed it (a `$` reference resolved), the answer, and when the run asked (`t.start`) and
/// when the answer came or the asking ended (`t.end`), on the run's clock.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PersonEvent {
    pub step: StepRef,
    pub text: String,
    pub answer: OperatorAnswer,
    pub t: TimeSpan,
    pub clock: ClockName,
}
