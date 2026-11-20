//! The world: one twin per role, joined by the rules of the DUT model, on the virtual clock.

use hbs_bench::SimModel;
use hbs_catalog::DeviceType;
use hbs_schema::{Name, Nanos, UnitTable, Value};

use crate::error::SimError;
use crate::reply::TwinReply;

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
    now: Nanos,
}

impl World {
    /// Builds one twin per role from its type, checks every name and value of the twins and
    /// of the model, starts the state the model names, and settles the rules at time 0
    /// (description document, section 4). The first failure, in the order of that section, is
    /// the answer.
    ///
    /// The skeleton builds nothing: it answers with the stage error.
    pub fn new(
        _roles: &[SimRole<'_>],
        _model: Option<&SimModel>,
        _units: &UnitTable,
    ) -> Result<World, SimError> {
        Err(SimError::NotInThisStage)
    }

    /// The current virtual time.
    pub fn now(&self) -> Nanos {
        self.now
    }

    /// Moves the virtual time to `to`, applying in time order every rule activation and
    /// removal up to and including `to`. Answers `to` (section 6.3). An error leaves the world
    /// as it was, the time included.
    ///
    /// The skeleton answers with the stage error.
    pub fn advance(&mut self, _to: Nanos) -> Result<Nanos, SimError> {
        Err(SimError::NotInThisStage)
    }

    /// Calls the verb or reading `member` of the twin of `role` with `args`, at the current
    /// virtual time (section 5). It does not move the time. A reading, an `Unsupported` or
    /// `Rejected` answer and an error leave the world as it was.
    ///
    /// The skeleton answers with the stage error.
    pub fn invoke(
        &mut self,
        _role: &Name,
        _member: &Name,
        _args: &[(Name, Value)],
    ) -> Result<TwinReply, SimError> {
        Err(SimError::NotInThisStage)
    }
}
