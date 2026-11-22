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
    /// Contract 32a's new boundary; S3-N2 supplies the state machine.
    NotInThisStage,
    /// The plan does not fit the declarations at this role: the profile has no such role, its
    /// type name differs or names another safe position, the registry has no such type, the
    /// type lacks a member a line names or a side for a verb that depends on it, the arguments
    /// of a call are not the ones its verb declares (a name the verb does not declare, a
    /// required argument missing), or an `[identify]` condition does not bind to the role it
    /// reads, or a line observes an event reading where the design does not let it be observed
    /// (E9: description document, section 3). The guard lets no call through that the
    /// declaration does not describe.
    ContextMismatch { role: Name },
    /// The plan fits the declarations, and the member `member` of the role `role` is one this
    /// version of the engine does not run, for `cause` (description document, section 3). It is
    /// a stated limit of this engine, not a stage stub: the declaration is honest and the run
    /// cannot honour it, so the engine is not made and nothing is called.
    Unsupported {
        role: Name,
        member: Name,
        cause: UnsupportedCause,
    },
    /// The input does not answer the effect that is outstanding, or the plan holds a form of
    /// contract 25 this version does not know (a later variant of one of its non-exhaustive
    /// enumerations, which names no role: description document, section 16.2). `detail` is a
    /// text for people; its wording is not part of the contract.
    UnexpectedInput { detail: String },
    /// The engine already finished the run.
    AlreadyFinished,
}

/// Why the engine does not run a member a plan's role declares ([`EngineError::Unsupported`]).
/// Not `#[non_exhaustive]`, as `EngineError` (C-5): the host's words follow every cause.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnsupportedCause {
    /// A line observes the derived reading `member` of the role (`Reading::derived`, std's
    /// `console.number`). Its value is computed from an event reading by an extractor whose
    /// rules (the pattern, the number taken, the unit, the answer to a line that does not match)
    /// the description document does not give, so this engine reads no derived reading and
    /// invents none (decision 47's C8).
    DerivedReading,
    /// The role's type breaks the rule of safe verbs (`hbs_catalog::safe_verb_faults`, the one
    /// function the type decoder holds too, `hbs_catalog.md` 26.1, ADR 0032 F): a safe state of
    /// the type sends `member`, which is not `de_energize` toward safe or declares a parameter.
    /// The engine calls a safe verb without arguments, to release what a scope holds (H2) and
    /// from the safe plan it stores (section 16.12), and fills in no default. A type a pack
    /// place gives never reaches here: the decoder refuses it (stage 3, gate item I3).
    SafeVerbRule,
    /// A `start` line of the role gives the stream `member` arguments. The engine sends none:
    /// `Effect::Subscribe` carries no argument (bundle B's named limit 7, S2-C decisions 57,
    /// item 3), so a run of that line would not be the run the line asks for.
    StartArguments,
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
    /// a call that needs the identity, `hbs_plan::needs_identity`). The guard reads the
    /// registry and the profile for every call. The run runs the tests the plan's selection
    /// holds ([`RunnablePlan::selected`]).
    pub fn new(
        plan: RunnablePlan,
        registry: Arc<Registry>,
        dut: Arc<DutProfile>,
        config: RunConfig,
    ) -> Result<Engine, EngineError> {
        if config.session.requires_arming() {
            return Err(EngineError::NotInThisStage);
        }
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
        if matches!(input, Input::Safety(_)) {
            return Err(EngineError::NotInThisStage);
        }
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

/// The roles a run of `plan` with these declarations opens, in plan order (description
/// document, section 16.9): every role of the plan but one that only parts of the plan the run
/// does not run use (tests the selection left out, the file `setup` and `teardown` of a file
/// without a chosen test or whose chosen tests are all skipped), and, when a part the run runs
/// holds a call that needs the identity (`hbs_plan::needs_identity`: a `destructive` call, or a
/// holding released by a `destructive` safe verb), every role an `[identify]` condition of
/// `dut` reads. A role no
/// line uses is opened, as stage 1 opens it. The host opens exactly these, in this order, and
/// [`Input::Started`] names them; the end safing safes the roles that were opened.
///
/// The list needs what [`Engine::new`] fits: a plan it does not take is answered with the same
/// error, before anything is opened.
pub fn roles_to_open(
    plan: &RunnablePlan,
    registry: &Registry,
    dut: &DutProfile,
) -> Result<Vec<Name>, EngineError> {
    fit::fit(plan, registry, dut).map(|fitted| fitted.open)
}
