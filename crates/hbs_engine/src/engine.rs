//! The engine: one run as a state machine, `handle(Input) -> Vec<Effect>`.

use std::sync::Arc;

use hbs_bench::DutProfile;
use hbs_catalog::Registry;
use hbs_plan::RunnablePlan;
use hbs_schema::Name;

use crate::port::{Effect, Input};
use crate::target::RunConfig;

/// Why the engine did not take a plan or an input.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EngineError {
    /// The plan does not fit the declarations at this role: the profile has no such role, its
    /// type name differs, the registry has no such type, the type lacks a member a node names, or
    /// the arguments of a call are not the ones its verb declares (a name the verb does not
    /// declare, a required argument missing). The guard lets no call through that the
    /// declaration does not describe.
    ContextMismatch { role: Name },
    /// The input does not answer the effect that is outstanding. `detail` is a text for people;
    /// its wording is not part of the contract.
    UnexpectedInput { detail: String },
    /// The engine already finished the run.
    AlreadyFinished,
    /// Stage stub: the body is not written in this stage.
    NotInThisStage,
}

/// One run of one runnable plan.
///
/// Not `Clone`: two copies could turn one checked call into two requests.
///
/// ```compile_fail,E0277
/// fn copy(engine: &hbs_engine::Engine) -> hbs_engine::Engine {
///     Clone::clone(engine)
/// }
/// ```
#[derive(Debug)]
pub struct Engine {
    finished: bool,
}

impl Engine {
    /// An engine for this plan, these declarations and this configuration (description document,
    /// section 3: roles, types, the safe state, the members and the argument names of every node
    /// against the declarations). The guard reads the registry and the profile for every call.
    ///
    /// The skeleton builds nothing: it answers with the stage error.
    pub fn new(
        _plan: RunnablePlan,
        _registry: Arc<Registry>,
        _dut: Arc<DutProfile>,
        _config: RunConfig,
    ) -> Result<Engine, EngineError> {
        Err(EngineError::NotInThisStage)
    }

    /// Takes one input and answers with the effects the host performs next, in order (sections 4
    /// and 5). An error leaves the engine as it was.
    ///
    /// The skeleton answers with the stage error.
    pub fn handle(&mut self, _input: Input) -> Result<Vec<Effect>, EngineError> {
        Err(EngineError::NotInThisStage)
    }

    /// Whether the engine gave [`Effect::Finished`].
    pub fn is_finished(&self) -> bool {
        self.finished
    }
}
