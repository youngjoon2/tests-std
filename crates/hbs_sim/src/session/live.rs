//! What the calls and the clock change of the sessions of a world (`hbs_sim.md`, "P3-C1"): the
//! state of every session ever started, and the work of those that run.

use std::collections::VecDeque;

use hbs_catalog::session::{Resides, SessionState};
use hbs_schema::language::LocalizedText;
use hbs_schema::{Name, Nanos, Value, ValueType, human_text};

use super::SessionHandle;
use super::check::{FieldValue, SessionSetup};
use crate::error::SimError;
use crate::event::{TwinEvent, push_event};
use crate::expr::{Expr, unknown};
use crate::reply::TwinValue;
use crate::run::{Live, Standing, assign, delay, due, in_field};
use crate::setup::{Setup, TwinSetup};

/// The sessions of a world.
///
/// A handle is never given again and an ended session still answers its state, so a state is
/// kept for every start the world took: one byte each. Everything else is kept only while a
/// session runs, and `max_live` bounds how many do.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Sessions {
    /// The state of the session with the handle `n` at the place `n - 1`.
    states: Vec<SessionState>,
    /// The sessions that run, in the order they were started.
    running: Vec<Running>,
}

/// A session that runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Running {
    pub(crate) handle: SessionHandle,
    pub(crate) role: Name,
    pub(crate) session: Name,
    /// The current arguments, as given. No secret is among them.
    pub(crate) args: Vec<(Name, Value)>,
    /// The last tick, or the start before the first one.
    pub(crate) last: Nanos,
    /// The next tick. `None` without ticks, and beyond `u64`: that time is never reached.
    pub(crate) next: Option<Nanos>,
    /// When it finishes by itself. `None` when only a stop ends it, and beyond `u64`.
    pub(crate) ends: Option<Nanos>,
    /// The ticks since the start.
    pub(crate) ticks: u64,
}

impl Sessions {
    /// The state of a session. `None` for a handle no start gave.
    pub(crate) fn state(&self, handle: SessionHandle) -> Option<SessionState> {
        self.states.get(place_of(handle)?).copied()
    }

    pub(crate) fn running(&self, handle: SessionHandle) -> Option<&Running> {
        self.running.iter().find(|running| running.handle == handle)
    }

    pub(crate) fn running_mut(&mut self, handle: SessionHandle) -> Option<&mut Running> {
        self.running
            .iter_mut()
            .find(|running| running.handle == handle)
    }

    /// How many sessions of this declaration of this role run.
    pub(crate) fn live(&self, role: &Name, session: &Name) -> usize {
        self.running
            .iter()
            .filter(|running| running.role == *role && running.session == *session)
            .count()
    }

    /// The handle of the next start. `None` when every handle was given.
    pub(crate) fn next_handle(&self) -> Option<SessionHandle> {
        handle_after(self.states.len())
    }

    /// Takes a started session, whose handle is the one [`Sessions::next_handle`] gave.
    pub(crate) fn start(&mut self, running: Running) {
        self.states.push(SessionState::Running);
        self.running.push(running);
    }

    /// Ends every running session that `picks` picks, with this state: no tick of it comes
    /// after.
    pub(crate) fn end(&mut self, state: SessionState, picks: impl Fn(&Running) -> bool) {
        let Sessions { states, running } = self;
        running.retain(|running| {
            let ends = picks(running);
            if ends
                && let Some(slot) = place_of(running.handle).and_then(|place| states.get_mut(place))
            {
                *slot = state;
            }
            !ends
        });
    }

    /// The instants at which a session changes the world: the next tick and the end of each.
    pub(crate) fn changes(&self) -> impl Iterator<Item = Nanos> + '_ {
        self.running
            .iter()
            .flat_map(|running| [running.next, running.ends])
            .flatten()
    }
}

/// The handle after `given` handles.
fn handle_after(given: usize) -> Option<SessionHandle> {
    u32::try_from(given).ok()?.checked_add(1).map(SessionHandle)
}

/// The place of a handle's state. `None` for 0, which is no handle.
fn place_of(handle: SessionHandle) -> Option<usize> {
    usize::try_from(handle.0.checked_sub(1)?).ok()
}

impl Running {
    /// The next tick after an update gave the session another period (`hbs_sim.md`, "P3-C1"):
    /// the last tick plus that period, or now plus it when that is not after now.
    pub(crate) fn tick_after_update(&self, period: Nanos, now: Nanos) -> Option<Nanos> {
        match due(self.last, period) {
            Some(at) if at <= now => due(now, period),
            at => at,
        }
    }
}

impl SessionSetup {
    /// The time of `every` or `lasts` with these arguments, or why a call that gives them is
    /// refused: as the delay of a `later` block (section 5.5, item 3), it is above 0 and a
    /// whole number of nanoseconds; so no tick comes again at its own instant.
    pub(crate) fn time(&self, expr: &Expr, args: &[(Name, Value)]) -> Result<Nanos, LocalizedText> {
        let (name, value) = match expr {
            Expr::Param(param) => (
                param,
                args.iter()
                    .find(|(name, _)| name == param)
                    .map(|(_, value)| value),
            ),
            Expr::Literal(value) => (&self.declared.name, Some(value)),
            _ => (&self.declared.name, None),
        };
        value.and_then(delay).ok_or_else(|| {
            human_text!(
                "`{0}` must be a time above zero, in whole `ns` the virtual clock holds",
                "`{0}` 값은 0보다 크고 가상 시계가 담는 `ns`의 정수배인 시간이어야 한다",
                name.as_str()
            )
        })
    }

    /// The arguments a session keeps: the twin does not look at the value of a secret, so it
    /// does not hold one either.
    pub(crate) fn kept(&self, args: &[(Name, Value)]) -> Vec<(Name, Value)> {
        args.iter()
            .filter(|(name, _)| {
                self.declared
                    .params
                    .iter()
                    .any(|param| param.name == *name && param.value_type != ValueType::Secret)
            })
            .cloned()
            .collect()
    }
}

impl Setup {
    /// The twin of a running session and its entry there.
    pub(crate) fn session_of(
        &self,
        running: &Running,
    ) -> Result<(&TwinSetup, &SessionSetup), SimError> {
        let twin = self.twin_or_unknown(&running.role)?;
        let entry = twin
            .session(&running.session)
            .ok_or_else(|| unknown(&running.role, &running.session))?;
        Ok((twin, entry))
    }

    /// The fields of a running session as the world stands, in declared order, each in the type
    /// of its field with the origin the field declares. A field with no value is not given.
    pub(crate) fn session_values(
        &self,
        standing: &Standing,
        running: &Running,
    ) -> Result<Vec<TwinValue>, SimError> {
        let (twin, entry) = self.session_of(running)?;
        let mut values = Vec::with_capacity(entry.fields.len());
        for (place, value) in &entry.fields {
            let Some(known) = entry.declared.fields.get(*place) else {
                return Err(unknown(&twin.role, &entry.declared.name));
            };
            let value = match value {
                FieldValue::Ticks => Some(Value::Int(i128::from(running.ticks))),
                FieldValue::Expr(expr) => {
                    self.evaluate(standing, twin, expr, &running.args, &known.field.name)?
                }
            };
            if let Some(value) = value {
                values.push(TwinValue {
                    name: known.field.name.clone(),
                    value: in_field(&twin.role, &known.field, value)?,
                    origin: known.origin,
                });
            }
        }
        Ok(values)
    }

    /// What the sessions do at `at` (`hbs_sim.md`, "P3-C1"): those that last until then finish,
    /// so a tick of theirs at that instant does not come; then the ticks of the instant, in the
    /// order the sessions were started, each on the values before it. The rules are settled by
    /// the caller.
    pub(crate) fn run_sessions(
        &self,
        live: &mut Live,
        events: &mut VecDeque<TwinEvent>,
        at: Nanos,
    ) -> Result<(), SimError> {
        let Live {
            standing, sessions, ..
        } = live;
        sessions.end(SessionState::Finished, |running| running.ends == Some(at));
        for running in &mut sessions.running {
            if running.next == Some(at) {
                self.tick(standing, events, running, at)?;
            }
        }
        Ok(())
    }

    /// One tick: the `set` and `emit` of the session, computed on the state before it with the
    /// session's current arguments, applied at once; and the next tick, one period later.
    fn tick(
        &self,
        standing: &mut Standing,
        events: &mut VecDeque<TwinEvent>,
        running: &mut Running,
        at: Nanos,
    ) -> Result<(), SimError> {
        let (twin, entry) = self.session_of(running)?;
        let args = &running.args;
        let values = entry
            .set
            .iter()
            .map(|(var, expr)| Ok((var.clone(), self.required(standing, twin, expr, args, var)?)))
            .collect::<Result<Vec<_>, SimError>>()?;
        let produced = entry
            .emit
            .iter()
            .map(|emit| self.event(standing, twin, emit, args, at))
            .collect::<Result<Vec<_>, SimError>>()?;
        assign(&mut standing.roles, twin, values)?;
        for event in produced {
            push_event(events, event);
        }
        // The start and every update took only arguments whose period is a time.
        let period = entry
            .every
            .as_ref()
            .and_then(|every| entry.time(every, args).ok());
        running.last = at;
        running.ticks += 1;
        running.next = period.and_then(|period| due(at, period));
        Ok(())
    }

    /// Stops the running sessions whose stopping verb the twin carried out: those of its role
    /// that the device keeps going and that name the verb in `stopped_by`.
    pub(crate) fn stop_by(&self, live: &mut Live, twin: &TwinSetup, verb: &Name) {
        live.sessions.end(SessionState::Stopped, |running| {
            running.role == twin.role
                && twin.session(&running.session).is_some_and(|entry| {
                    entry.declared.resides == Resides::Device
                        && entry.declared.stopped_by.as_ref() == Some(verb)
                })
        });
    }
}

#[cfg(test)]
mod tests {
    use super::{SessionHandle, handle_after};

    /// The first handle is 1 and the last the highest number; after it there is none. Catches a
    /// count that starts at 0, and one that wraps around and gives a handle again.
    #[test]
    fn a_handle_is_one_more_than_the_handles_given_and_never_comes_again() {
        assert_eq!(handle_after(0), Some(SessionHandle(1)));
        assert_eq!(handle_after(1), Some(SessionHandle(2)));
        let most = u32::MAX as usize;
        assert_eq!(handle_after(most - 1), Some(SessionHandle(u32::MAX)));
        assert_eq!(handle_after(most), None);
        assert_eq!(handle_after(usize::MAX), None);
    }
}
