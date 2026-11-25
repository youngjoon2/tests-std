//! The answers of the model's answer rules (description document, section 6.5, package
//! FX-TWIN): what a call the twin carried out schedules, what applies at an answer's instant,
//! and which waiting answers a change of the world drops.
//!
//! An answer rule names the calls it answers (a verb of a role, with arguments the call must
//! give). Each such call whose conditions hold on the world as the call left it schedules one
//! answer, the rule's delay later; the answer applies at its instant while the conditions held
//! at every instant the world settled from the call to then. So a test that sends the same text
//! twice gets two answers.

use std::collections::VecDeque;

use hbs_schema::{Name, Nanos, Value};

use crate::error::SimError;
use crate::event::{TwinEvent, push_event};
use crate::run::{Live, Waiting, due, placed, same_key, write};
use crate::setup::{AnswerSetup, Effect, Setup, TwinSetup, VerbSetup};

/// The most answers a world keeps waiting when a call ends (section 6.5). A call that would
/// leave more is refused as a whole with `AnswerOverflow { limit }`, and the world is as it was:
/// no answer is dropped behind the caller's back.
///
/// Why a bound: every call an answer rule answers schedules one answer, and the answers of a
/// rule with a long delay wait while the calls go on, so without a bound a test that calls
/// faster than its board answers would let the world grow without end.
///
/// Why 4096: an answer waits at most its rule's delay, and an answer of a board model is a line
/// or a frame some milliseconds after a request. A test that sends a request every millisecond
/// to a board that answers a second later keeps a thousand answers waiting, so the bound is far
/// above what a request and its answer need. A world copies its waiting answers once per verb it
/// carries out (a call that fails leaves the world as it was), and the bound keeps that copy
/// small: 4096 waiting answers are 64 KiB.
pub(crate) const MAX_PENDING_ANSWERS: usize = 4096;

impl Setup {
    /// The answers to a call of the verb `entry` of the twin `twin` with `args`, which the twin
    /// carried out and after which the time was settled (section 6.5): every answer rule of the
    /// model, in model order, that answers this verb of this role, whose arguments the call gives
    /// with equal values, and whose conditions hold on the world as it stands. An answer without
    /// a delay applies now, the answers of this call in model order, and then the time is
    /// settled again; the others wait for their instant. Then the waiting answers whose
    /// conditions no longer hold are dropped. More waiting answers than the bound refuse the
    /// call (the caller puts the world back).
    pub(crate) fn answer_call(
        &self,
        live: &mut Live,
        events: &mut VecDeque<TwinEvent>,
        twin: &TwinSetup,
        entry: &VerbSetup,
        args: &[(Name, Value)],
    ) -> Result<(), SimError> {
        let now = live.now;
        let mut at_once = false;
        for (index, answer) in self.answers.iter().enumerate() {
            if answer.role != twin.role || answer.verb != entry.verb || !given(&answer.args, args)?
            {
                continue;
            }
            if !self.model_holds(&live.standing, &answer.when)? {
                continue;
            }
            // An instant beyond `u64` is never reached: such an answer is not scheduled.
            if let Some(at) = due(now, answer.after) {
                at_once |= at == now;
                live.answers.push(Waiting { answer: index, at });
            }
        }
        if at_once {
            self.run_answers(live, events, now)?;
            self.settle(live, events, now)?;
        }
        self.keep_held(live)?;
        if live.answers.len() > MAX_PENDING_ANSWERS {
            return Err(SimError::AnswerOverflow {
                limit: MAX_PENDING_ANSWERS,
            });
        }
        Ok(())
    }

    /// Applies the answers that wait for `at`, in the order their calls scheduled them (section
    /// 6.5): each whose conditions hold on the world as it stands then, after the blocks of the
    /// instant and the answers before it; one whose conditions do not hold is dropped. The rules
    /// are settled by the caller.
    pub(crate) fn run_answers(
        &self,
        live: &mut Live,
        events: &mut VecDeque<TwinEvent>,
        at: Nanos,
    ) -> Result<(), SimError> {
        let (due, waiting): (Vec<Waiting>, Vec<Waiting>) = std::mem::take(&mut live.answers)
            .into_iter()
            .partition(|answer| answer.at == at);
        live.answers = waiting;
        for waiting in due {
            // Every index was taken from this setup's list of answer rules.
            let Some(answer) = self.answers.get(waiting.answer) else {
                continue;
            };
            if self.model_holds(&live.standing, &answer.when)? {
                self.apply(live, events, answer, at)?;
            }
        }
        Ok(())
    }

    /// Drops the waiting answers whose conditions do not hold on the world as it stands
    /// (section 6.5). The conditions of one rule are evaluated once.
    pub(crate) fn keep_held(&self, live: &mut Live) -> Result<(), SimError> {
        let mut held: Vec<Option<bool>> = vec![None; self.answers.len()];
        let mut kept = Vec::with_capacity(live.answers.len());
        for waiting in &live.answers {
            // Every index was taken from this setup's list of answer rules.
            let (Some(answer), Some(slot)) = (
                self.answers.get(waiting.answer),
                held.get_mut(waiting.answer),
            ) else {
                continue;
            };
            let holds = match slot {
                Some(holds) => *holds,
                None => *slot.insert(self.model_holds(&live.standing, &answer.when)?),
            };
            if holds {
                kept.push(*waiting);
            }
        }
        live.answers = kept;
        Ok(())
    }

    /// What one answer does at `at` (section 6.5): its `put`s and its events, in model order.
    fn apply(
        &self,
        live: &mut Live,
        events: &mut VecDeque<TwinEvent>,
        answer: &AnswerSetup,
        at: Nanos,
    ) -> Result<(), SimError> {
        for effect in &answer.effects {
            match effect {
                Effect::Put {
                    role,
                    table,
                    key,
                    value,
                } => {
                    let twin = self.twin_or_unknown(role)?;
                    write(
                        &mut live.standing.roles,
                        twin,
                        table,
                        key.clone(),
                        value.clone(),
                    )?;
                }
                Effect::Emit {
                    role,
                    declared,
                    fields,
                } => {
                    let given = fields
                        .iter()
                        .map(|(field, value)| (field, value.clone()))
                        .collect();
                    push_event(
                        events,
                        TwinEvent {
                            role: role.clone(),
                            reading: declared.name.clone(),
                            at,
                            fields: placed(role, declared, given)?,
                        },
                    );
                }
            }
        }
        Ok(())
    }
}

/// Whether a call's arguments give each argument an answer rule names, with an equal value:
/// quantities by number (`12 V` is `12000 mV`), every other value by sameness. An argument the
/// rule does not name is not looked at.
fn given(wanted: &[(Name, Value)], args: &[(Name, Value)]) -> Result<bool, SimError> {
    for (name, value) in wanted {
        let Some((_, given)) = args.iter().find(|(arg, _)| arg == name) else {
            return Ok(false);
        };
        if !same_key(given, value)? {
            return Ok(false);
        }
    }
    Ok(true)
}
