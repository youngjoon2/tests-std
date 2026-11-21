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
    /// type name differs or names another safe position, the registry has no such type, the
    /// type lacks a member a line names or a side for a verb that depends on it, the arguments
    /// of a call are not the ones its verb declares (a name the verb does not declare, a
    /// required argument missing), or an `[identify]` condition does not bind to the role it
    /// reads, or a line observes a reading the engine has no path for (an event reading where
    /// the design does not let it be observed, a derived reading: description document,
    /// section 3 rule 4). The guard lets no call through that the declaration does not
    /// describe.
    ContextMismatch { role: Name },
    /// The input does not answer the effect that is outstanding, or the plan holds a form of
    /// contract 25 this version does not know (a later variant of one of its non-exhaustive
    /// enumerations, which names no role: description document, section 16.2). `detail` is a
    /// text for people; its wording is not part of the contract.
    UnexpectedInput { detail: String },
    /// The engine already finished the run.
    AlreadyFinished,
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
    /// sections 3 and 16.11: roles, types, the safe state of each role's position, the members
    /// and the argument names of every line, the conditions of `[identify]` when the plan holds
    /// a `destructive` call). The guard reads the registry and the profile for every call. The
    /// run runs the tests the plan's selection holds ([`RunnablePlan::selected`]).
    pub fn new(
        plan: RunnablePlan,
        registry: Arc<Registry>,
        dut: Arc<DutProfile>,
        config: RunConfig,
    ) -> Result<Engine, EngineError> {
        let fitted = fit::fit(&plan, &registry, &dut)?;
        let slots = plan.plan().slots().len();
        Ok(Engine {
            context: Context {
                plan,
                fitted,
                registry,
                dut,
                config,
            },
            run: Run::new(slots),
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

/// The roles a run of `plan` opens, in plan order (description document, section 16.9): every
/// role of the plan but one that only parts of the plan the run does not run use (tests the
/// selection left out, the file `setup` and `teardown` of a file without a chosen test or whose
/// chosen tests are all skipped). A role no line uses is opened, as stage 1 opens it. The host
/// opens exactly these, in this order, and [`Input::Started`] names them; the end safing safes
/// the roles that were opened.
pub fn roles_to_open(plan: &RunnablePlan) -> Result<Vec<Name>, EngineError> {
    Ok(fit::open_roles(plan))
}
