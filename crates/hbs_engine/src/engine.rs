//! The engine: one run as a state machine, `handle(Input) -> Vec<Effect>`.

use std::sync::Arc;

use hbs_bench::DutProfile;
use hbs_catalog::Registry;
use hbs_plan::RunnablePlan;
use hbs_schema::Name;

use crate::fit;
use crate::port::{Effect, Input};
use crate::run::{Context, Run};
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
    /// Not in this stage's skeleton (contract 29d, description document section 16.2): a plan
    /// that holds a form of contract 25 beyond the forms of stage 1, a declaration this engine
    /// does not honour yet (a declared safe order, a member of a capability group), an open
    /// that reports ratings or groups, or an input of bundle B. The wave package of this crate
    /// (S2-N14) removes it.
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
    context: Context,
    run: Run,
}

impl Engine {
    /// An engine for this plan, these declarations and this configuration (description document,
    /// section 3: roles, types, the safe state, the members and the argument names of every node
    /// against the declarations). The guard reads the registry and the profile for every call.
    ///
    /// The engine lowers the plan to its own forms, which are those of stage 1, before it fits
    /// any role: a plan or a declaration that holds more is [`EngineError::NotInThisStage`]
    /// (section 16.2).
    pub fn new(
        plan: RunnablePlan,
        registry: Arc<Registry>,
        dut: Arc<DutProfile>,
        config: RunConfig,
    ) -> Result<Engine, EngineError> {
        let program = fit::fit(plan.plan(), &registry, &dut)?;
        Ok(Engine {
            context: Context {
                program,
                registry,
                dut,
                config,
            },
            run: Run::new(),
        })
    }

    /// Takes one input and answers with the effects the host performs next, in order (sections 4
    /// and 5). An error leaves the engine as it was: the input is taken on a copy of the run,
    /// which replaces the run only when the input was taken.
    pub fn handle(&mut self, input: Input) -> Result<Vec<Effect>, EngineError> {
        let mut next = self.run.clone();
        let effects = next.handle(&self.context, input)?;
        self.run = next;
        Ok(effects)
    }

    /// Whether the engine gave [`Effect::Finished`].
    pub fn is_finished(&self) -> bool {
        self.run.is_finished()
    }
}
