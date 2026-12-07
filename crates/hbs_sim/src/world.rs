//! The world: one twin per role, joined by the rules of the DUT model and the twins' own rules,
//! on the virtual clock.

use std::collections::VecDeque;

use hbs_bench::SimModel;
use hbs_catalog::{DeviceType, ReadingClass};
use hbs_schema::{Name, Nanos, UnitTable, Value};

use crate::arguments::{rating_refusal, refusal};
use crate::error::SimError;
use crate::event::{MAX_PENDING_EVENTS, TwinEvent, TwinOpened};
use crate::fault::{FaultKind, FaultPlan};
use crate::reply::TwinReply;
use crate::run::Live;
use crate::session::aggregate::History;
use crate::setup::{Setup, build};

mod faults;
mod sessions;
use faults::Faults;

/// The most change instants one [`World::advance`] passes (sections 6.3 and 6.4): the
/// activation times of waiting rules, the instants of waiting `later` blocks and the ticks and
/// ends of sessions, an instant that is several of them counted once. When one more comes before the time asked for, the advance is
/// not taken: the answer is `TooManyActivations { at }` with that time, and the world is as it
/// was.
///
/// Why a bound: how many change instants an advance passes is up to the model, not to the time
/// asked for alone. A rule whose own draw makes its condition false waits again from the
/// instant of its activation, so with a delay of 1 ns it comes once per nanosecond: an advance
/// of 10 virtual seconds would settle ten billion instants, and the simulator host, which
/// answers one request at a time, would not answer for hours (review finding arch-1 of the
/// stage-1 review). Settling one instant is bounded already (`MAX_CHANGING_ROUNDS` in
/// `run.rs`), so with this bound the work of one advance is bounded too.
///
/// Why 10 000: the models of stage 1 pass at most one activation time per advance (the board
/// models have one rule, with a delay of 300 ms), and the worlds of the property tests at most
/// a few dozen (at most three rules, delays of at least 100 ms, steps of at most 2 s). The
/// example world of contract 24 passes at most a few per advance (its delays are 100 ms to
/// 500 ms, a pulse adds one). A rule that comes again every millisecond still passes 10 s of
/// virtual time in one advance, and every wait of the engine is one advance. Ten thousand
/// settles of a model of a few rules take a fraction of a second, far below the 10 s `hbs.exe`
/// waits for one reply (`sim_reply`), so the host answers with this error and is not taken for
/// lost.
///
/// Public so that the simulator host ties its own step bound to it at compile time
/// (`hbs_sim.md` 30.5, H44). The value is not part of the contract (section 10).
pub const MAX_ACTIVATIONS: u32 = 10_000;

/// One role of a world and the type its twin is built from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SimRole<'a> {
    pub role: &'a Name,
    pub device_type: &'a DeviceType,
}

/// The twins of one run, joined by the DUT model and the twins' own rules, on the virtual
/// clock.
///
/// The clock starts at 0 and moves only by [`World::advance`]. The world is plain data: equal
/// inputs and equal calls give equal worlds, and a world can be cloned and compared. Its
/// events, its waiting blocks and its tables are part of it.
///
/// [`World::new`] is the only way to a world, so its checks cannot be skipped:
///
/// ```compile_fail,E0063
/// let _world = hbs_sim::World {};
/// ```
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct World {
    /// The twins and rules, as checked by `new`. They do not change.
    setup: Setup,
    /// The clock, the state of the rules, the variables and tables, the waiting blocks.
    live: Live,
    /// The events produced and not taken yet, oldest first (section 3.1). Never more than
    /// [`MAX_PENDING_EVENTS`].
    events: VecDeque<TwinEvent>,
    /// The events the aggregate readings summarise, taken or not ("P3-C1").
    histories: Vec<History>,
    units: UnitTable,
    faults: Option<Faults>,
}

impl World {
    /// Builds one twin per role from its type, checks every name and value of the twins and
    /// of the model, starts the state the model names, and settles the rules at time 0
    /// (description document, sections 4 and 4.6). The first failure, in the order of those
    /// sections, is the answer. The events of the settling at time 0 wait to be taken.
    pub fn new(
        roles: &[SimRole<'_>],
        model: Option<&SimModel>,
        units: &UnitTable,
    ) -> Result<World, SimError> {
        let (setup, mut live) = build(roles, model, units)?;
        let mut events = VecDeque::new();
        let mut histories = History::all(&setup);
        transact(&mut live, &mut events, &mut histories, |live, events| {
            setup.settle(live, events, Nanos(0))
        })?;
        Ok(World {
            setup,
            live,
            events,
            histories,
            units: units.clone(),
            faults: None,
        })
    }

    /// This world with the fault plan `plan` (description document 28.7): every fault's role
    /// is in the world and its member is a verb or a reading of that role's type, an
    /// `OutOfLimit` is at a reading that is not an event reading and names a field of it whose
    /// type reads its value, and no two faults are at one call. The first fault that fails, in
    /// plan order, is the answer (`UnknownRole`, `UnknownName`, `Mismatch`, `DuplicateFault`).
    /// From then on [`World::invoke`] counts the calls of each member and carries out the
    /// twin's share of the fault at a call, and [`World::fault_ahead`] tells a host the fault
    /// at the next call.
    ///
    pub fn with_faults(mut self, plan: FaultPlan) -> Result<World, SimError> {
        let mut faults = Faults::new(plan, &self.setup, &self.units)?;
        if let Some(previous) = self.faults.take() {
            faults.counts = previous.counts;
        }
        self.faults = Some(faults);
        Ok(self)
    }

    /// The fault at the next call of `member` of `role` (description document 28.7): the
    /// fault of the world's fault plan whose occurrence is one more than the calls of that
    /// member [`World::invoke`] got so far. A host asks before it calls the world and carries
    /// out the host's share (`NoReply`, `LateReply`, `Exit`); the world carries out the
    /// twin's share itself. It changes nothing.
    ///
    /// A world [`World::new`] builds has no fault plan, so the answer is `None` for every role
    /// and member. Asking never advances a counter.
    pub fn fault_ahead(&self, role: &Name, member: &Name) -> Option<&FaultKind> {
        self.faults
            .as_ref()?
            .ahead(role, member)
            .map(|fault| &fault.kind)
    }

    /// The current virtual time.
    pub fn now(&self) -> Nanos {
        self.live.now
    }

    /// Moves the virtual time to `to`, applying in time order every change up to and including
    /// `to`: at each change instant the blocks that wait for it, then the answers that wait for
    /// it, then the sessions that end or tick then, then the rules settled, then the waiting
    /// answers whose conditions no longer hold dropped (sections 6.3, 6.4 and 6.5, "P3-C1"). Answers `to`. One advance passes at most as many
    /// change instants as a bound of the crate; when one more comes before `to`, the answer is
    /// `TooManyActivations` at that time. An error leaves the world as it was, the time and the
    /// events included.
    pub fn advance(&mut self, to: Nanos) -> Result<Nanos, SimError> {
        let World {
            setup,
            live,
            events,
            histories,
            ..
        } = self;
        if to < live.now {
            return Err(SimError::TimeBackwards { now: live.now, to });
        }
        transact(live, events, histories, |live, events| {
            let mut passed = 0;
            while let Some(at) = setup.next_change(live, live.now, to) {
                if passed == MAX_ACTIVATIONS {
                    return Err(SimError::TooManyActivations { at });
                }
                passed += 1;
                live.now = at;
                setup.run_blocks(live, events, at)?;
                setup.run_answers(live, events, at)?;
                setup.run_sessions(live, events, at)?;
                setup.settle(live, events, at)?;
                setup.keep_held(live)?;
            }
            live.now = to;
            Ok(to)
        })
    }

    /// Calls the verb or reading `member` of the twin of `role` with `args`, at the current
    /// virtual time (sections 5 and 5.5). It does not move the time. A rated argument outside
    /// the twin's own rating is `OutsideRating`, after the argument checks (section 2.2). A
    /// reading, an `Unsupported`, `Rejected` or `OutsideRating` answer and an error leave the
    /// world as it was.
    pub fn invoke(
        &mut self,
        role: &Name,
        member: &Name,
        args: &[(Name, Value)],
    ) -> Result<TwinReply, SimError> {
        if self.setup.twin(role).is_none() {
            return Err(SimError::UnknownRole(role.clone()));
        }
        let fault = self
            .faults
            .as_mut()
            .and_then(|faults| faults.count(role, member));
        if self.supports(role, member)
            && let Some(faults::CheckedFault {
                kind: FaultKind::Reject { detail },
                ..
            }) = &fault
        {
            return Ok(TwinReply::Refused {
                detail: detail.clone(),
            });
        }
        let reply = self.invoke_plain(role, member, args)?;
        if let (
            TwinReply::Done { values },
            Some(faults::CheckedFault {
                replacement: Some((field, value)),
                ..
            }),
        ) = (&reply, fault)
        {
            let twin = self
                .setup
                .twin(role)
                .ok_or_else(|| SimError::UnknownRole(role.clone()))?;
            let reading = twin
                .device_type
                .reading(member)
                .ok_or_else(|| crate::expr::unknown(role, member))?;
            let mut given: Vec<_> = values
                .iter()
                .filter(|item| item.name != field)
                .map(|item| (&item.name, item.value.clone()))
                .collect();
            given.push((&field, value));
            return crate::run::placed(role, reading, given)
                .map(|values| TwinReply::Done { values });
        }
        Ok(reply)
    }

    fn supports(&self, role: &Name, member: &Name) -> bool {
        self.setup.twin(role).is_some_and(|twin| {
            if twin.device_type.verb(member).is_some() {
                twin.verbs.iter().any(|entry| entry.verb == *member)
            } else {
                twin.device_type
                    .reading(member)
                    .is_some_and(|reading| reading.class != ReadingClass::Event)
                    && twin
                        .readings
                        .iter()
                        .any(|entry| entry.declared.name == *member)
            }
        })
    }

    fn invoke_plain(
        &mut self,
        role: &Name,
        member: &Name,
        args: &[(Name, Value)],
    ) -> Result<TwinReply, SimError> {
        let World {
            setup,
            live,
            events,
            histories,
            ..
        } = self;
        let Some(twin) = setup.twin(role) else {
            return Err(SimError::UnknownRole(role.clone()));
        };
        if let Some(verb) = twin.device_type.verb(member) {
            let Some(entry) = twin.verbs.iter().find(|entry| entry.verb == *member) else {
                return Ok(TwinReply::Unsupported);
            };
            if let Some(detail) = refusal(member, &verb.params, &entry.uses, args) {
                return Ok(TwinReply::Rejected { detail });
            }
            if let Some(detail) = rating_refusal(&twin.data.rating, &verb.params, args)? {
                return Ok(TwinReply::OutsideRating { detail });
            }
            return transact(live, events, histories, |live, events| {
                setup.carry_out(live, events, twin, entry, args)
            });
        }
        let Some(reading) = twin.device_type.reading(member) else {
            return Ok(TwinReply::Unsupported);
        };
        if reading.class == ReadingClass::Event {
            return Ok(TwinReply::Unsupported);
        }
        let Some(entry) = twin
            .readings
            .iter()
            .find(|entry| entry.declared.name == *member)
        else {
            return Ok(TwinReply::Unsupported);
        };
        if let Some(detail) = refusal(member, &reading.params, &entry.uses, args) {
            return Ok(TwinReply::Rejected { detail });
        }
        let values = setup.read(&live.standing, twin, entry, args)?;
        Ok(TwinReply::Done { values })
    }

    /// The next instant, after the current time and not after `limit`, at which something
    /// scheduled changes the world: a waiting rule's activation, a waiting `later` block
    /// (section 6.4), a waiting answer of an answer rule (section 6.5), or a tick or the end of
    /// a session ("P3-C1"). `None` when nothing is scheduled up to `limit`, also when `limit` is
    /// not after the current time. It does not say whether a twin produces an event then: a host
    /// advances to it, takes the events, and asks again.
    pub fn next_event_time(&self, limit: Nanos) -> Option<Nanos> {
        self.setup.next_change(&self.live, self.live.now, limit)
    }

    /// Takes the oldest events produced and not taken yet, at most `max` of them, in the order
    /// they were produced (section 3.1). The rest stay for the next call.
    pub fn take_events(&mut self, max: usize) -> Vec<TwinEvent> {
        let taken = max.min(self.events.len());
        self.events.drain(..taken).collect()
    }

    /// How many events are produced and not taken yet (section 3.1).
    pub fn pending_events(&self) -> usize {
        self.events.len()
    }

    /// What a simulated open of `role` reports (section 2.1): the groups and ratings the twin
    /// declares, as declared, and one channel named `1` for a type with channels.
    pub fn opened(&self, role: &Name) -> Result<TwinOpened, SimError> {
        let Some(twin) = self.setup.twin(role) else {
            return Err(SimError::UnknownRole(role.clone()));
        };
        let channels = if twin.device_type.per_channel {
            vec!["1".to_owned()]
        } else {
            Vec::new()
        };
        Ok(TwinOpened {
            groups: twin.data.groups.clone(),
            channels,
            rating: twin.data.rating.clone(),
        })
    }
}

/// Runs a call that may change the world on a copy of the live state, and keeps the copy only
/// when the call succeeds and leaves no more events waiting than the bound (section 3.1). A
/// call that fails takes its events off the queue again, so the world is as it was. The events
/// of a call that succeeds go into the histories that keep their reading.
fn transact<T>(
    live: &mut Live,
    events: &mut VecDeque<TwinEvent>,
    histories: &mut [History],
    work: impl FnOnce(&mut Live, &mut VecDeque<TwinEvent>) -> Result<T, SimError>,
) -> Result<T, SimError> {
    let kept = events.len();
    let mut changed = live.clone();
    let result = work(&mut changed, events).and_then(|answer| {
        if events.len() > MAX_PENDING_EVENTS {
            Err(SimError::EventOverflow {
                limit: MAX_PENDING_EVENTS,
            })
        } else {
            Ok(answer)
        }
    });
    match result {
        Ok(answer) => {
            *live = changed;
            if !histories.is_empty() {
                for event in events.range(kept..) {
                    for history in histories.iter_mut() {
                        if history.is_of(&event.role, &event.reading) {
                            history.take(event);
                        }
                    }
                }
            }
            Ok(answer)
        }
        Err(error) => {
            events.truncate(kept);
            Err(error)
        }
    }
}
