//! The world: one twin per role, joined by the rules of the DUT model, on the virtual clock.

use hbs_bench::SimModel;
use hbs_catalog::{DeviceType, ReadingClass};
use hbs_schema::{Name, Nanos, UnitTable, Value};

use crate::arguments::{reading_refusal, verb_refusal};
use crate::error::SimError;
use crate::event::{TwinEvent, TwinOpened};
use crate::reply::TwinReply;
use crate::run::Live;
use crate::setup::{Setup, build};

/// The most activation times one [`World::advance`] passes (section 6.3). When one more comes
/// before the time asked for, the advance is not taken: the answer is
/// `TooManyActivations { at }` with that time, and the world is as it was.
///
/// Why a bound: how many activation times an advance passes is up to the model, not to the
/// time asked for alone. A rule whose own draw makes its condition false waits again from the
/// instant of its activation, so with a delay of 1 ns it comes once per nanosecond: an advance
/// of 10 virtual seconds would settle ten billion instants, and the simulator host, which
/// answers one request at a time, would not answer for hours (review finding arch-1 of the
/// stage-1 review). Settling one instant is bounded already (`MAX_CHANGING_ROUNDS` in
/// `run.rs`), so with this bound the work of one advance is bounded too.
///
/// Why 10 000: the models of stage 1 pass at most one activation time per advance (the board
/// models have one rule, with a delay of 300 ms), and the worlds of the property tests at most
/// a few dozen (at most three rules, delays of at least 100 ms, steps of at most 2 s). A rule
/// that comes again every millisecond still passes 10 s of virtual time in one advance, and
/// every wait of the engine is one advance. Ten thousand settles of a model of a few rules
/// take a fraction of a second, far below the 10 s `hbs.exe` waits for one reply
/// (`sim_reply`), so the host answers with this error and is not taken for lost.
const MAX_ACTIVATIONS: u32 = 10_000;

/// One role of a world and the type its twin is built from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SimRole<'a> {
    pub role: &'a Name,
    pub device_type: &'a DeviceType,
}

/// The twins of one run, joined by the DUT model, on the virtual clock.
///
/// The clock starts at 0 and moves only by [`World::advance`]. The world is plain data: equal
/// inputs and equal calls give equal worlds, and a world can be cloned and compared.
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
    /// The clock, the state variables and the state of the rules.
    live: Live,
}

impl World {
    /// Builds one twin per role from its type, checks every name and value of the twins and
    /// of the model, starts the state the model names, and settles the rules at time 0
    /// (description document, section 4). The first failure, in the order of that section, is
    /// the answer.
    pub fn new(
        roles: &[SimRole<'_>],
        model: Option<&SimModel>,
        units: &UnitTable,
    ) -> Result<World, SimError> {
        let (setup, mut live) = build(roles, model, units)?;
        setup.settle(&mut live, Nanos(0))?;
        Ok(World { setup, live })
    }

    /// The current virtual time.
    pub fn now(&self) -> Nanos {
        self.live.now
    }

    /// Moves the virtual time to `to`, applying in time order every rule activation and
    /// removal up to and including `to`. Answers `to` (section 6.3). One advance passes at most
    /// as many activation times as a bound of the crate; when one more comes before `to`, the
    /// answer is `TooManyActivations` at that time. An error leaves the world as it was, the
    /// time included.
    pub fn advance(&mut self, to: Nanos) -> Result<Nanos, SimError> {
        let now = self.live.now;
        if to < now {
            return Err(SimError::TimeBackwards { now, to });
        }
        let mut live = self.live.clone();
        let mut passed = 0;
        while let Some(at) = self.setup.next_activation(&live, to) {
            if passed == MAX_ACTIVATIONS {
                return Err(SimError::TooManyActivations { at });
            }
            passed += 1;
            live.now = at;
            self.setup.settle(&mut live, at)?;
        }
        live.now = to;
        self.live = live;
        Ok(to)
    }

    /// Calls the verb or reading `member` of the twin of `role` with `args`, at the current
    /// virtual time (section 5). It does not move the time. A reading, an `Unsupported` or
    /// `Rejected` answer and an error leave the world as it was.
    pub fn invoke(
        &mut self,
        role: &Name,
        member: &Name,
        args: &[(Name, Value)],
    ) -> Result<TwinReply, SimError> {
        let Some(twin) = self.setup.twin(role) else {
            return Err(SimError::UnknownRole(role.clone()));
        };
        if let Some(verb) = twin.device_type.verb(member) {
            let Some(entry) = twin.verbs.iter().find(|entry| entry.verb == *member) else {
                return Ok(TwinReply::Unsupported);
            };
            if let Some(detail) = verb_refusal(verb, entry, args) {
                return Ok(TwinReply::Rejected { detail });
            }
            let mut live = self.live.clone();
            self.setup.apply(&mut live, twin, entry, args)?;
            let now = live.now;
            self.setup.settle(&mut live, now)?;
            self.live = live;
            return Ok(TwinReply::Done { values: Vec::new() });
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
        if let Some(detail) = reading_refusal(member, args) {
            return Ok(TwinReply::Rejected { detail });
        }
        let values = self.setup.read(&self.live, twin, entry)?;
        Ok(TwinReply::Done { values })
    }

    /// The next instant, after the current time and not after `limit`, at which something
    /// scheduled changes the world: a waiting rule's activation (contract 24, section 6.4).
    /// `None` when nothing is scheduled up to `limit`, also when `limit` is not after the
    /// current time. It does not say whether a twin produces an event then: a host advances
    /// to it, takes the events, and asks again.
    pub fn next_event_time(&self, limit: Nanos) -> Option<Nanos> {
        self.setup.next_activation(&self.live, limit)
    }

    /// Takes the oldest events produced and not taken yet, at most `max` of them, in the order
    /// they were produced (contract 24, section 3.1). The rest stay for the next call.
    pub fn take_events(&mut self, max: usize) -> Vec<TwinEvent> {
        let taken = max.min(self.live.events.len());
        self.live.events.drain(..taken).collect()
    }

    /// How many events are produced and not taken yet (contract 24, section 3.1).
    pub fn pending_events(&self) -> usize {
        self.live.events.len()
    }

    /// What a simulated open of `role` reports (contract 24, section 2.1): the groups and
    /// ratings the twin declares and its channels. The stage stub: the wave package of this
    /// crate writes the body.
    pub fn opened(&self, _role: &Name) -> Result<TwinOpened, SimError> {
        Err(SimError::NotInThisStage)
    }
}
