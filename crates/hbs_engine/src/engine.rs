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
    /// The actual routing is valid, but the profile cannot provide a safe order for it.
    SafeOrderRefused(Box<hbs_record::PreflightRefusal>),
    /// The input does not answer the effect that is outstanding, or the plan holds a form of
    /// contract 25 this version does not know (a later variant of one of its non-exhaustive
    /// enumerations, which names no role: description document, section 16.2). `detail` is a
    /// text for people; its wording is not part of the contract.
    UnexpectedInput { detail: String },
    /// A debugger request had no authority at the observed position.
    DebugRejected { detail: String },
    /// The engine already finished the run.
    AlreadyFinished,
}

/// Why the engine does not run a member a plan's role declares ([`EngineError::Unsupported`]).
/// Not `#[non_exhaustive]`, as `EngineError` (C-5): the host's words follow every cause.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnsupportedCause {
    /// A line observes the derived reading `member` of the role (`Reading::derived`) whose
    /// declaration the extractor cannot read (`hbs_catalog::extract::number_source`: another
    /// extractor word, inputs other than `pattern` and `unit`, a field, a source without a text
    /// field). The engine invents no value for it (decision 47's C8). A derived reading the
    /// extractor reads (std's `console.number`) is run (description document, section 3.1).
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
    pub(crate) context: Context,
    pub(crate) run: Run,
    /// The host verified the digest and this engine inspected the selected operations.
    verified_bundle: Option<(hbs_schema::Digest, Vec<Name>)>,
    /// The accounted final channel states of an interactive bench. One-shot runs keep no
    /// second account; the session needs this evidence before it can retain any authority.
    bench_ends: Option<Vec<hbs_record::EndStateEvent>>,
    /// The last `state` read of each debugger target this run made (FX-LIVE): what
    /// [`Engine::inspection`] says of the targets.
    target_reads: crate::inspect::TargetReads,
    /// The newest verdict lines of this run that are no pass (UXR-C4): what a halt at a failure
    /// copies of the lines that stopped it.
    verdicts: crate::inspect::VerdictLedger,
}

impl Engine {
    /// Set breakpoints before this selection starts. Only executable positions of
    /// the pinned selection are accepted, including distinct group expansions.
    pub fn check_debug_plan(
        plan: &RunnablePlan,
        breaks: &[hbs_schema::StepRef],
    ) -> Result<(), EngineError> {
        crate::debug::Debugger::new(crate::walk::debug_places(plan), breaks.to_vec(), false)
            .map(drop)
    }

    pub fn configure_debug(
        &mut self,
        breaks: Vec<hbs_schema::StepRef>,
        pause_on_failure: bool,
    ) -> Result<(), EngineError> {
        if !matches!(self.run.stage, crate::run::Stage::Unstarted) || self.run.debug.is_some() {
            return Err(crate::run::unexpected(
                "debug configuration requires a fresh selection",
            ));
        }
        let places = crate::walk::debug_places(self.context.script()?);
        self.run.debug = Some(crate::debug::Debugger::new(
            places,
            breaks,
            pause_on_failure,
        )?);
        Ok(())
    }
    /// The engine clock fence for an admitted manual exchange, including its precondition reads.
    pub fn manual_deadline(&self) -> Option<hbs_schema::Nanos> {
        self.run.manual.as_ref()?;
        let session = self.run.session.as_ref()?;
        [session.idle_at, session.pause_at]
            .into_iter()
            .flatten()
            .min()
    }
    pub fn manual_pending(&self) -> bool {
        self.run.manual.is_some()
    }
    pub fn manual_intervention_pending(&self) -> bool {
        self.run
            .manual
            .as_ref()
            .is_some_and(|active| active.is_intervention())
    }
    pub fn debug_position(&self) -> Option<crate::DebugPosition> {
        if matches!(self.run.stage, crate::run::Stage::Unstarted) {
            return None;
        }
        let d = self.run.debug.as_ref()?;
        let step = if self.run.control.paused {
            d.site
                .as_ref()
                .filter(|_| d.before || d.phase == crate::DebugPhase::AtFailure)
                .map(|s| s.step.clone())
        } else {
            None
        };
        Some(crate::DebugPosition {
            token: d.token,
            state: d.phase,
            step,
            at: d.instant,
            clock: self.context.clock(),
            until: self.run.session.as_ref().and_then(|s| s.pause_at),
        })
    }
    /// What a debug halt shows of the run (FX-LIVE, design 8 "실시간 들여다보기"): what the
    /// scopes hold and the lines that took it, the debugger targets (the roles of `debugger@1`
    /// the run opened) with the last read of their `state` this run made, and the observers armed
    /// and not judged. `None` unless the run is halted (at a breakpoint, paused, or held at a
    /// failure): a value of a run that goes on could be stale the moment it is read. It is what
    /// the engine holds; it reads nothing and makes no call.
    pub fn inspection(&self) -> Result<Option<crate::Inspection>, EngineError> {
        let halted = self.run.control.paused
            && self.run.debug.as_ref().is_some_and(|d| {
                matches!(
                    d.phase,
                    crate::DebugPhase::AtBreakpoint
                        | crate::DebugPhase::Paused
                        | crate::DebugPhase::AtFailure
                )
            });
        if !halted || matches!(self.run.stage, crate::run::Stage::Unstarted) {
            return Ok(None);
        }
        crate::inspect::inspect(&self.context, &self.run, &self.target_reads, &self.verdicts)
            .map(Some)
    }
    /// Last actual end-state observation for each channel, including safety after a
    /// recording error. A host can report this evidence even when the disk is unavailable.
    pub fn bench_channel_ends(&self) -> &[hbs_record::EndStateEvent] {
        self.bench_ends.as_deref().unwrap_or_default()
    }
    /// The deadline enforced by the current interactive session in the bench clock.
    pub fn bench_idle_deadline(&self) -> Option<hbs_schema::Nanos> {
        let session = self.run.session.as_ref()?;
        if self.bench_ends.is_some() && session.armed() {
            session.idle_at
        } else {
            None
        }
    }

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
        let fitted = fit::fit(&plan, &registry, &dut)?;
        fit::sessions_simulated(&plan, config)?;
        let slots = plan.plan().slots().len();
        Ok(Engine {
            context: Context {
                plan: Some(plan),
                fitted,
                registry,
                dut,
                config,
            },
            run: Run::new(slots),
            verified_bundle: None,
            bench_ends: None,
            target_reads: Default::default(),
            verdicts: Default::default(),
        })
    }

    /// Open a bench session for the actual DUT roles. No test has been selected.
    pub fn bench_session(
        registry: Arc<Registry>,
        dut: Arc<DutProfile>,
        config: RunConfig,
    ) -> Result<Self, EngineError> {
        if !config.requires_arming() {
            return Err(crate::run::unexpected(
                "bench session requires the arming guard",
            ));
        }
        let fitted = fit::bench(&registry, &dut)?;
        Ok(Self {
            context: Context {
                plan: None,
                registry,
                dut,
                config,
                fitted,
            },
            run: Run::new(0),
            verified_bundle: None,
            bench_ends: Some(Vec::new()),
            target_reads: Default::default(),
            verdicts: Default::default(),
        })
    }

    /// Attach a preflighted selection to this live, armed bench. The complete wired scope
    /// remains available to end safing, including roles the chosen tests never call.
    pub fn select_bench_run(&mut self, plan: RunnablePlan) -> Result<(), EngineError> {
        let session = self
            .run
            .session
            .as_ref()
            .ok_or_else(|| crate::run::unexpected("no open bench session"))?;
        if !session.armed()
            || !matches!(self.run.stage, crate::run::Stage::Unstarted)
            || self.context.plan.is_some()
            || self.run.manual.is_some()
            || self.run.safety.is_some()
            || self.run.emergency.is_some()
            || self.run.record_failed
            || session.arming.is_some()
        {
            return Err(crate::run::unexpected(
                "selecting a run requires an armed idle session",
            ));
        }
        if self.bench_ends.is_none() || plan.plan().profile() != Some(&self.context.dut.name) {
            return Err(crate::run::unexpected(
                "the selected test profile differs from the interactive bench",
            ));
        }
        let fitted = fit::fit(&plan, &self.context.registry, &self.context.dut)?;
        fit::sessions_simulated(&plan, self.context.config)?;
        if fitted
            .open
            .iter()
            .any(|name| !session.opened.iter().any(|r| &r.role == name))
        {
            return Err(crate::run::unexpected(
                "the selected run requires an unopened role",
            ));
        }
        self.context.fitted.identify = fitted.identify;
        self.run.slots = crate::value::Slots::new(plan.plan().slots().len());
        self.verified_bundle = None;
        self.context.plan = Some(plan);
        Ok(())
    }

    /// Attach the bytes already pinned and preflighted by the host. A future permit
    /// for that digest must use this exact selection's guarded power obligations.
    pub fn select_verified_bench_run(
        &mut self,
        plan: RunnablePlan,
        digest: hbs_schema::Digest,
    ) -> Result<(), EngineError> {
        self.select_verified_bench_profile(plan, digest, self.context.dut.clone())
    }

    /// Attach the host's pinned profile for this run. Safety invariants are checked here
    /// as well as at the host's wiring and observed-identity boundary.
    pub fn select_verified_bench_profile(
        &mut self,
        plan: RunnablePlan,
        digest: hbs_schema::Digest,
        dut: Arc<DutProfile>,
    ) -> Result<(), EngineError> {
        let safety = |profile: &DutProfile| {
            hbs_bench::safety_fingerprint_text(profile, &[], &[])
                .map_err(|_| crate::run::unexpected("invalid safety fingerprint"))
        };
        if self.context.dut.name != dut.name || safety(&self.context.dut)? != safety(&dut)? {
            return Err(crate::run::unexpected(
                "changed safety declarations require a new arming",
            ));
        }
        let roles = crate::session::selected_power_roles(&self.context, &plan)?;
        let previous = std::mem::replace(&mut self.context.dut, dut);
        if let Err(e) = self.select_bench_run(plan) {
            self.context.dut = previous;
            return Err(e);
        }
        self.verified_bundle = Some((digest, roles));
        Ok(())
    }

    /// Inspect the stored plan and prospective protection settings without dispatching an effect.
    pub fn bench_arm_preview(&self) -> Result<crate::BenchArmPreview, EngineError> {
        let s = self
            .run
            .session
            .as_ref()
            .ok_or_else(|| crate::run::unexpected("no open bench session"))?;
        let desired = crate::arming::Arming::preview(&self.context, s);
        let devices = s
            .devices
            .iter()
            .map(|d| crate::BenchDevicePreview {
                device: d.description.name.clone(),
                stored: d.stored && d.adapter_gone.is_none(),
                worst_safe_ms: d.budget_ms.clone(),
                unreadable_protection: !d.description.protection_readback
                    || desired.as_ref().is_ok_and(|checks| {
                        checks.iter().any(|check| {
                            check.readback.is_none()
                                && d.description.roles.iter().any(|r| r.role == check.role)
                        })
                    }),
                unverified_safety: !d.description.safety_verified(),
            })
            .collect();
        let profile = &self.context.dut;
        Ok(crate::BenchArmPreview {
            devices,
            desired,
            order: s.open_order(&self.context, &[]),
            pause_limit: crate::session::duration_deadline(
                hbs_schema::Nanos(0),
                profile.pause_limit.as_ref(),
                crate::PAUSE_LIMIT_MS,
            )?,
            idle_limit: crate::session::duration_deadline(
                hbs_schema::Nanos(0),
                profile.idle_limit.as_ref(),
                crate::IDLE_LIMIT_MS,
            )?,
        })
    }

    /// Bind a request from a person at the current idle arming dialog to the evidence
    /// this engine actually holds. The host chooses the store name only after this succeeds.
    pub fn permit_binding(
        &self,
        now: hbs_schema::Nanos,
        approval: &crate::ArmRequest,
        expires_utc: i64,
        without_watchdog: bool,
        bundle: Option<&hbs_schema::Digest>,
    ) -> Result<crate::PermitBinding, hbs_schema::Detail> {
        let why = |kind: &str, text: &str| crate::session::reason(kind, text);
        let session = self
            .run
            .session
            .as_ref()
            .ok_or_else(|| why("arm_authority_missing", "no open session"))?;
        session.check_identities()?;
        if self.bench_ends.is_none()
            || !approval.human_requested
            || approval.permit.is_some()
            || !session.armed()
            || self.context.plan.is_some()
            || !matches!(self.run.stage, crate::run::Stage::Unstarted)
            || now < self.run.now
            || session.idle_at.is_none_or(|until| now >= until)
            || self.run.record_failed
            || self.run.emergency.is_some()
            || self.run.safety.is_some()
        {
            return Err(why(
                "arm_authority_missing",
                "permit issuance requires a current human-approved idle arming",
            ));
        }
        if expires_utc <= approval.utc_seconds {
            return Err(why("permit_expired", "expiry must be in the future"));
        }
        if expires_utc
            .checked_sub(approval.utc_seconds)
            .is_none_or(|life| life > crate::safety::MAX_PERMIT_LIFETIME_SECONDS)
        {
            return Err(why(
                "permit_lifetime_exceeded",
                "requested lifetime exceeds 86400 UTC seconds",
            ));
        }
        if let Some(expected) = bundle
            && self.verified_bundle.as_ref().map(|(digest, _)| digest) != Some(expected)
        {
            return Err(why(
                "permit_binding_mismatch",
                "the engine has no matching selected test bundle",
            ));
        }
        session.check_arm(&self.context, approval)?;
        let mut power_roles = Vec::new();
        if !without_watchdog {
            for role in &session.opened {
                let kind = self
                    .context
                    .kind(&role.role)
                    .map_err(|_| why("permit_plan_unfit", "unknown opened role"))?;
                let position = self
                    .context
                    .role(&role.role)
                    .map_err(|_| why("permit_plan_unfit", "unknown role position"))?
                    .position
                    .as_ref();
                let dangerous = if let (Some(_), Some((_, roles))) = (bundle, &self.verified_bundle)
                {
                    roles.contains(&role.role)
                } else {
                    let trusted = self
                        .context
                        .registry
                        .pack_of_type(&kind.id)
                        .is_some_and(|p| p.state == hbs_catalog::PackState::Product);
                    kind.verbs.iter().any(|v| {
                        v.group.as_ref().is_none_or(|g| role.groups.contains(g))
                            && (!trusted
                                || kind
                                    .effect_of(&v.name, position)
                                    .is_none_or(crate::session::power_effect)
                                || v.released_by.as_ref().is_some_and(|release| {
                                    kind.effect_of(release, position)
                                        .is_none_or(crate::session::power_effect)
                                }))
                    })
                };
                if dangerous {
                    power_roles.push(role.role.clone());
                }
            }
        }
        crate::arming::Arming::check_issuance(
            &self.context,
            session,
            &power_roles,
            without_watchdog,
        )?;
        Ok(crate::PermitBinding {
            fingerprint: session.description.fingerprint.clone(),
            bench: session.description.bench.clone(),
            profile: session.description.profile.clone(),
            identities: session.devices.iter().map(|d| d.identity.clone()).collect(),
            test_bundle: bundle.cloned(),
        })
    }

    /// After the host has finished writing a run, return the open bench to its idle
    /// state. A retained token needs a direct confirmed end for every stored safety entry.
    pub fn return_to_bench(&mut self) -> Result<Vec<Effect>, EngineError> {
        let ends = self
            .bench_ends
            .as_ref()
            .ok_or_else(|| crate::run::unexpected("this engine is a one-shot run"))?;
        if !self.run.is_finished()
            || !self.run.journal.is_idle()
            || self.run.authorization.is_some()
            || self.run.record_failed
        {
            return Err(crate::run::unexpected(
                "the run or its journal has not finished cleanly",
            ));
        }
        let mut session = self
            .run
            .session
            .clone()
            .ok_or_else(|| crate::run::unexpected("no open bench"))?;
        let known = session.devices.iter().all(|device| {
            device.stored
                && device.unavailable.is_none()
                && device.adapter_gone.is_none()
                && device.plan.iter().all(|entry| {
                    device
                        .description
                        .roles
                        .iter()
                        .find(|r| {
                            r.endpoint == entry.endpoint && r.channels.contains(&entry.channel)
                        })
                        .is_some_and(|r| {
                            ends.iter().any(|end| {
                                end.role == r.role
                                    && end.channel == entry.channel
                                    && end.state == hbs_record::EndState::Confirmed
                            })
                        })
                })
        });
        let now = self.run.now;
        let mut effects = Vec::new();
        if !known {
            session.revoke(
                &self.context,
                now,
                hbs_record::RevocationReason::SafetyRequested,
                &mut effects,
            );
        }
        session.invalidate_all()?;
        session.pause_at = None;
        if session.armed() {
            let at = crate::session::duration_deadline(
                now,
                self.context.dut.idle_limit.as_ref(),
                crate::IDLE_LIMIT_MS,
            )?;
            session.idle_at = Some(at);
            effects.push(Effect::Safety(crate::SafetyEffect::WakeAt {
                at: session.kick_at.map_or(at, |kick| kick.min(at)),
            }));
        }
        let mut run = Run::new(0);
        run.now = now;
        run.calls = self.run.calls;
        std::mem::swap(&mut run.journal, &mut self.run.journal);
        run.opened = session.opened.clone();
        run.session = Some(session);
        self.run = run;
        self.context.plan = None;
        self.context.fitted.identify.clear();
        self.bench_ends = Some(Vec::new());
        Ok(effects)
    }

    /// Takes one input and answers with the effects the host performs next, in order (sections 4
    /// and 5). An error leaves the engine as it was: the input is taken on a copy of the run,
    /// which replaces the run only when the input was taken.
    pub fn handle(&mut self, input: Input) -> Result<Vec<Effect>, EngineError> {
        let Input::Program(asked) = &input else {
            return self.take(input);
        };
        let Some((bound, grown)) = self.grow(asked)? else {
            return Ok(Vec::new());
        };
        self.run.program_bound = Some(bound);
        let taken = self.take(input);
        self.run.program_bound = None;
        if taken.is_err() {
            self.shrink(&grown);
        }
        taken
    }

    fn take(&mut self, input: Input) -> Result<Vec<Effect>, EngineError> {
        if matches!(input, Input::Manual(_)) && self.bench_ends.is_none() {
            return Err(crate::run::unexpected(
                "manual control requires an interactive bench",
            ));
        }
        if matches!(input, Input::Started { .. })
            && self.bench_ends.is_some()
            && !self
                .run
                .session
                .as_ref()
                .is_some_and(|session| session.armed())
        {
            return Err(crate::run::unexpected(
                "the selected session is no longer armed",
            ));
        }
        let mut next = self.run.clone();
        let mut effects = next.handle(&self.context, input)?;
        next.observe_debug(self.run.control.paused)?;
        if let Some(active) = &next.command {
            let remaining = active
                .launch
                .deadline
                .0
                .saturating_sub(next.now.0)
                .div_ceil(1_000_000);
            for effect in &mut effects {
                if let Effect::Call { deadline_ms, .. } = effect {
                    if remaining == 0 {
                        return Err(crate::run::unexpected(
                            "callback dispatch after parent deadline",
                        ));
                    }
                    *deadline_ms = (*deadline_ms).min(remaining);
                }
            }
        }
        if let Some(ends) = &mut self.bench_ends {
            for effect in &effects {
                if let Effect::Record(hbs_record::EventBody::EndState(end)) = effect {
                    if let Some(old) = ends
                        .iter_mut()
                        .find(|old| old.role == end.role && old.channel == end.channel)
                    {
                        *old = end.clone();
                    } else {
                        ends.push(end.clone());
                    }
                }
            }
        }
        // The targets' last reads are this run's (FX-LIVE, the review's F1): the run's start
        // forgets those noted before it (the idle bench's manual reads, a finished run's), and a
        // read counts once the record takes its line (a manual read at the run's halt is in the
        // run's record and counts).
        if matches!(self.run.stage, crate::run::Stage::Unstarted)
            && !matches!(next.stage, crate::run::Stage::Unstarted)
        {
            self.target_reads = Default::default();
            self.verdicts = Default::default();
        }
        if next.record_failed {
            effects.retain(|effect| !matches!(effect, Effect::Record(_) | Effect::Capture { .. }));
        }
        self.target_reads.note(&self.context, &effects);
        self.verdicts.note(&effects);
        self.run = next;
        Ok(effects)
    }

    /// Whether the engine gave [`Effect::Finished`].
    pub fn is_finished(&self) -> bool {
        self.run.is_finished()
    }

    /// The instant of the wait the engine has outstanding, the `at` of its last
    /// [`Effect::WaitUntil`]; `None` when no wait is outstanding (description document, 4.1 and
    /// 16.3). The engine withdraws a wait without an effect: a person's stop, a pause request, a
    /// resume, the start of safing, a lost port. A [`Input::TimeReached`] answers only the wait
    /// this gives, so a host reads its wait here and keeps no copy of its own (FX-BENCH, the
    /// review's F1).
    pub fn waiting_until(&self) -> Option<hbs_schema::Nanos> {
        match self.run.pending {
            crate::run::Pending::Wait { at, .. } => Some(at),
            // A person line's wait ends at its `until` on a run whose clock is real (FX-ASK1);
            // on a simulated run virtual time does not run while a person answers.
            crate::run::Pending::Person { until } if !self.context.simulated() => Some(until),
            _ => None,
        }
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
