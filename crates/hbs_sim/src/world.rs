//! The world: one twin per role, joined by the rules of the DUT model, on the virtual clock.

use hbs_bench::SimModel;
use hbs_catalog::{DeviceType, ReadingClass};
use hbs_schema::{Name, Nanos, UnitTable, Value};

use crate::arguments::{reading_refusal, verb_refusal};
use crate::error::SimError;
use crate::reply::TwinReply;
use crate::run::Live;
use crate::setup::{Setup, build};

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
    /// removal up to and including `to`. Answers `to` (section 6.3). An error leaves the world
    /// as it was, the time included.
    pub fn advance(&mut self, to: Nanos) -> Result<Nanos, SimError> {
        let now = self.live.now;
        if to < now {
            return Err(SimError::TimeBackwards { now, to });
        }
        let mut live = self.live.clone();
        while let Some(at) = self.setup.next_activation(&live, to) {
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
}
