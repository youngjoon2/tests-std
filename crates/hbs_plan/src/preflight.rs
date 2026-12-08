//! Preflight: whether a runnable plan can run on a target, before anything is opened (design 7,
//! CHK-3; description document, section 6).

use hbs_bench::{Bench, Device, DutProfile, SimModel, wires_for};
use hbs_catalog::{DeviceType, PackState, ReadingClass, Registry, SafeLookup, Twin};
use hbs_schema::{AddressRange, Digest, Name, Value, ValueType};
use hbs_script::Operand;

use crate::identity::{IdentityCheck, identity_check, needs_identity};
use crate::node::{
    Invoke, ObservedReading, ObservedSource, PlanNode, PlanNodeKind, PlanStart, PlanValue,
    PlanWindow, WindowEntry,
};
use crate::plan::{Plan, PlanRole, RunnablePlan, SourceMap};

/// Where the plan is to run.
#[non_exhaustive]
#[derive(Clone, Copy, Debug)]
pub enum PreflightTarget<'a> {
    /// The simulator, with the profile's simulation model when it has one. The host runs no
    /// code command in this session.
    Simulated { model: Option<&'a SimModel> },
    /// The simulator as [`PreflightTarget::Simulated`], and the code commands the host admitted
    /// to run on the host in this session, as for a bench (FR judgment D-8): a code command
    /// that declares `sim = "host_only"` runs in a simulated session, its device callbacks
    /// reaching the twins.
    SimulatedCommands {
        model: Option<&'a SimModel>,
        admitted: &'a [hbs_catalog::CommandId],
    },
    /// A bench, as its file declares it. Nothing is opened (plan OD-36 (a)).
    Bench(&'a Bench),
    BenchCommands {
        bench: &'a Bench,
        admitted: &'a [hbs_catalog::CommandId],
    },
}

/// What preflight looks at besides the plan.
#[derive(Clone, Copy, Debug)]
pub struct PreflightInput<'a> {
    pub target: PreflightTarget<'a>,
    pub registry: &'a Registry,
    pub dut: &'a DutProfile,
    /// What the IO layer found for the images of `dut`.
    pub images: &'a [ImageFact],
    pub selection: &'a Selection,
}

/// What the IO layer found for one image of the profile. Opaque here: computed by
/// `hbs_files` from the image's bytes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ImageFact {
    /// The name of the `[image]` entry.
    pub name: Name,
    pub state: ImageState,
}

/// The state of one image.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ImageState {
    /// Read, with the digest of its bytes and the address ranges its segments occupy.
    Present {
        digest: Digest,
        segments: Vec<AddressRange>,
    },
    /// No file is at the image's path.
    Missing,
    /// The file is there and could not be read, or is of a form the reader does not take;
    /// `detail` says why in the reader's words.
    Unreadable { detail: String },
}

/// The tests a run selects (`--test`, `--tag`). Empty lists select every test.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Selection {
    /// Titles or ids, as written.
    pub tests: Vec<String>,
    pub tags: Vec<Name>,
}

/// The answer of [`preflight`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Preflight {
    /// Why the plan cannot run on the target. Empty: nothing refuses.
    pub refusals: Vec<Refusal>,
    /// What does not refuse the plan and is shown with it (a profile without a simulation
    /// model).
    pub notes: Vec<Refusal>,
    /// The indices in [`Plan::tests`](crate::Plan::tests) of the tests the selection chose, in
    /// plan order, skipped tests included: the caller gives them to the engine with
    /// [`RunnablePlan::with_selected`], and the engine runs a skipped one as its skipped scope.
    /// No index of a test the plan does not skip (an empty list among them) is a run that runs
    /// no test (exit 3), not a refusal (plan section 2 item 19).
    pub selected: Vec<usize>,
}

/// One refusal or note of preflight.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Refusal {
    pub kind: PreflightKind,
    /// The line it is about, when it is about one. `None` for a refusal about the profile or
    /// the target alone (an image no line names, a role's type without a twin): the record
    /// writes it without a place (`hbs_record::PreflightRefusal`).
    pub source: Option<SourceMap>,
    /// What it is about, as named in the declarations: a role, a member, an image.
    pub subject: String,
}

/// The kinds of preflight refusals and notes (description document, section 6).
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreflightKind {
    /// Simulated target: a role's type has no twin, or a member a line uses or the engine
    /// calls for the role has no twin entry ("시뮬레이션할 수 없음"). No partly simulated run.
    CannotSimulate,
    /// Simulated target, a note: the profile names no simulation model.
    DutModelMissing,
    /// An image the plan loads is missing.
    ImageMissing,
    /// An image the plan loads could not be read.
    ImageUnreadable,
    /// The profile pins a digest of an image and the bytes have another.
    ImageDigestMismatch,
    /// A segment of an image the plan loads lies outside the role's `flash_regions`.
    ImageOutsideRegions,
    /// An image the plan loads was read and has no segment: nothing shows that what the load
    /// writes lies inside the role's `flash_regions`, so the region check does not pass
    /// (fail-closed, `hbs_engine.md` 16.11 step 5).
    ImageNoSegments,
    /// A condition of the profile's `[identify]` does not bind to the plan by the engine's rule
    /// (`hbs_engine.md` 16.11 "조건의 묶음", [`identity_check`]) while a line of the plan makes
    /// a call the guard reads the identity before ([`needs_identity`]): a parameter the
    /// reading does not declare, a value that does not bind, an event reading, a role the plan
    /// does not bind. The subject is the condition's place, `identify.check[<n>]` from 1.
    IdentifyUnbound,
    /// Bench: a role of the plan has no wire.
    RoleNotWired,
    /// Bench: the wired driver does not implement the role's type.
    DriverTypeMismatch,
    /// Bench: the wired driver does not declare a group the role needs. Simulated target: the
    /// role's type does not declare a group the profile's role needs (FR-FNA-21).
    GroupNotOffered,
    /// Bench: the wired driver belongs to a pack that is not enabled on this machine.
    DriverNotEnabled,
    /// Bench: the plan starts a session, which no bench runs in this stage. The subject is
    /// `role.session`.
    NotInThisStage,
    /// Host requirement: no stage-three evidence is real-device verification.
    VerificationUnavailable,
    /// The target has no admitted host for this external command.
    CodeHostUnavailable,
    /// A name of the selection (`--test`) is the title of one test of the plan and the `id`
    /// of another: the run would not tell them apart, and no first match is taken (D-16). The
    /// subject is the name as given.
    TestNameAmbiguous,
    /// Simulated target: the profile's simulation model names a role the profile does not
    /// have (in a start state, a rule's condition or a rule's effect, the `on` of an answer
    /// rule among them). The world would not be built and the simulator would not serve
    /// (FR-VER-4). The subject is the role.
    ModelRoleUnknown,
    /// Simulated target: the profile's simulation model gives a role's twin a name the twin of
    /// the role's type does not have where the model uses it ([`model_name_refusals`]: the
    /// input of a draw, a state variable of a start state, the reading and the field of a
    /// rule's condition, the table of a `put`, the verb and the arguments of an answer rule's
    /// `on`). The world would not be built (FX-MRG request 2, FX-STD7). The subject is
    /// `role.name`.
    ModelNameUnknown,
}

impl PreflightKind {
    /// The fixed spelling of the kind (description document, section 6.3): the `kind` of a
    /// refusal of preflight in the record's `refused` line. Kebab case, as the kinds of
    /// diagnostics. A refusal has no layer (`hbs_schema::Layer` is the checks that build the
    /// plan): it stands in the line's list `refusals`, and that list, not a layer, is the
    /// stage that tells it from a diagnostic of the same spelling, which stands with its layer
    /// in `diagnostics`.
    pub fn as_str(&self) -> &'static str {
        match self {
            PreflightKind::CannotSimulate => "cannot-simulate",
            PreflightKind::DutModelMissing => "dut-model-missing",
            PreflightKind::ImageMissing => "image-missing",
            PreflightKind::ImageUnreadable => "image-unreadable",
            PreflightKind::ImageDigestMismatch => "image-digest-mismatch",
            PreflightKind::ImageOutsideRegions => "image-outside-regions",
            PreflightKind::ImageNoSegments => "image-no-segments",
            PreflightKind::IdentifyUnbound => "identify-unbound",
            PreflightKind::RoleNotWired => "role-not-wired",
            PreflightKind::DriverTypeMismatch => "driver-type-mismatch",
            PreflightKind::GroupNotOffered => "group-not-offered",
            PreflightKind::DriverNotEnabled => "driver-not-enabled",
            PreflightKind::NotInThisStage => "not-in-this-stage",
            PreflightKind::VerificationUnavailable => "verification-unavailable",
            PreflightKind::CodeHostUnavailable => "code-host-unavailable",
            PreflightKind::TestNameAmbiguous => "test-name-ambiguous",
            PreflightKind::ModelRoleUnknown => "model-role-unknown",
            PreflightKind::ModelNameUnknown => "model-name-unknown",
        }
    }
}

/// Whether `plan` can run on the target of `input` (description document, 6.2). Opens nothing
/// and reads no file: every fact comes in `input`.
///
/// - A simulated target: every role's type has a twin, and every member a line of the plan
///   uses (a verb, a level reading, a stream) or the engine calls for a role by itself has a
///   twin entry, else `CannotSimulate` with `role.member` (no partly simulated run). What the
///   engine calls by itself is exactly: the safe verb and its confirming reading (the end
///   safing), the `requires_fresh` readings of the verbs the lines use, the `requires_fresh`
///   readings of a role's safe verb when a line takes a holding the scope's end releases with
///   it (H2), and the readings of the profile's `[identify]` conditions when a line makes a
///   call the guard reads the identity before ([`needs_identity`]). Not a verb's
///   `confirmed_by`: that is the planner's `stimulus-unconfirmed`, and the engine does not
///   read it. An event reading has no entry to need (its items come from the twin's and the
///   model's `emit`), and a derived reading is the engine's. A condition of the simulation
///   model that reads an event is `CannotSimulate` with `role.reading` (the world would
///   refuse it, S2-C decisions 31 item 1). A name the model gives a twin that the twin does
///   not have is `ModelNameUnknown` ([`model_name_refusals`]). No model is the note
///   `DutModelMissing`.
/// - A code command line (FR judgment D-8): on a simulated target, one whose declaration is not
///   `sim = "host_only"` is `CannotSimulate`; a `host_only` one, as every code command on a
///   bench, needs the host's admission (`SimulatedCommands`, `BenchCommands`), else
///   `CodeHostUnavailable`.
/// - A bench: every role has a wire to a device of the bench (`RoleNotWired`), whose driver a
///   selected pack declares and implements the role's type (`DriverTypeMismatch`), whose pack
///   is enabled (`DriverNotEnabled`) and whose groups cover the role's `needs`
///   (`GroupNotOffered`); no line starts a session (`NotInThisStage`).
/// - Either target: when a line makes a call the guard reads the identity before, every
///   condition of the profile's `[identify]` binds ([`identity_refusals`], `IdentifyUnbound`).
///   Every image a line loads by `$dut.image.<name>` has a fact that is `Present`
///   (`ImageMissing`, `ImageUnreadable`; no fact given is `ImageUnreadable`), with the digest
///   the profile pins (`ImageDigestMismatch`), at least one segment (`ImageNoSegments`) and
///   every segment inside the role's `flash_regions` (`ImageOutsideRegions`). An image written
///   as a path has no fact of the profile: `ImageUnreadable` on its line.
/// - The selection: a name of `tests` that is the title of one test and the `id` of another
///   (D-16, [`ambiguous_names`]) is `TestNameAmbiguous`, after every other refusal.
///
/// Each refusal is said once, in the order of the roles and then of the lines. `selected` is
/// the tests the selection chooses ([`Selection`]), skipped ones included.
pub fn preflight(plan: &RunnablePlan, input: &PreflightInput<'_>) -> Preflight {
    let mut found = Found::default();
    let selected = selected_tests(plan.plan(), input.selection);
    let lines = Lines::applied(plan.plan(), &selected);
    match input.target {
        PreflightTarget::Simulated { model } | PreflightTarget::SimulatedCommands { model, .. } => {
            simulated(plan.plan(), input, &lines, &mut found);
            match model {
                Some(model) => {
                    for refusal in model_refusals(input.dut, model)
                        .into_iter()
                        .chain(model_name_refusals(input.dut, input.registry, model))
                    {
                        found.refuse(refusal.kind, refusal.source, refusal.subject);
                    }
                    model_events(plan.plan(), input, model, &mut found);
                }
                None => found.notes.push(Refusal {
                    kind: PreflightKind::DutModelMissing,
                    source: None,
                    subject: input.dut.name.as_str().to_owned(),
                }),
            }
        }
        PreflightTarget::Bench(bench) | PreflightTarget::BenchCommands { bench, .. } => {
            bench_wiring(plan.plan(), input, bench, &lines, &mut found)
        }
    }
    for (id, at) in &lines.codes {
        let simulated = matches!(
            input.target,
            PreflightTarget::Simulated { .. } | PreflightTarget::SimulatedCommands { .. }
        );
        let kind = match input.target {
            _ if simulated && !host_only(input.registry, id) => PreflightKind::CannotSimulate,
            PreflightTarget::SimulatedCommands { admitted, .. }
            | PreflightTarget::BenchCommands { admitted, .. }
                if admitted.contains(id) =>
            {
                continue;
            }
            _ => PreflightKind::CodeHostUnavailable,
        };
        found.refuse(kind, Some(*at), id.as_text());
    }
    identity(plan.plan(), input.registry, input.dut, &lines, &mut found);
    images(plan.plan(), input, &lines, &mut found);
    for name in ambiguous_names(plan.plan(), input.selection) {
        found.refuse(PreflightKind::TestNameAmbiguous, None, name);
    }
    Preflight {
        refusals: found.refusals,
        notes: found.notes,
        selected,
    }
}

/// Whether the registry declares the code command `id` with `sim = "host_only"`: it reaches a
/// device only through host callbacks, so a simulated session runs it (FR judgment D-8, design
/// 5).
fn host_only(registry: &Registry, id: &hbs_catalog::CommandId) -> bool {
    matches!(
        registry.command(&id.name),
        hbs_catalog::CommandLookup::Found(def)
            if def.id == *id
                && matches!(def.kind, hbs_catalog::CommandKind::Code { host_only: true, .. })
    )
}

/// Code declarations used by this plan, once in source order. The host establishes
/// digest, place and interpreter evidence before supplying them to bench preflight.
pub fn required_commands(plan: &RunnablePlan) -> Vec<hbs_catalog::CommandId> {
    let mut ids = Vec::new();
    for (id, _) in Lines::of(plan.plan()).codes {
        if !ids.contains(id) {
            ids.push(id.clone());
        }
    }
    ids
}

/// Whether the selected runnable bodies, their watches, or their file sections can
/// request a device subscription. The file sections run only around non-skipped tests.
pub fn selection_uses_streams(run: &RunnablePlan) -> bool {
    let plan = run.plan();
    let mut lines = Lines::default();
    if let Some(suite) = plan.suite_runs(run.selected()) {
        lines.nodes(&suite.setup);
        lines.nodes(&suite.teardown);
    }
    for scope in plan.scopes() {
        let selected = &run.selected()[run.selected().partition_point(|i| *i < scope.tests.start)
            ..run.selected().partition_point(|i| *i < scope.tests.end)];
        let mut active = selected
            .iter()
            .map(|i| &plan.tests()[*i])
            .filter(|test| test.skip.is_none())
            .peekable();
        if active.peek().is_some() {
            lines.nodes(&scope.setup);
            for test in active {
                lines.test(test);
            }
            lines.nodes(&scope.teardown);
        }
    }
    !lines.starts.is_empty()
        || lines
            .readings
            .iter()
            .any(|(reading, _)| reading.class == ReadingClass::Event)
}

/// The refusals and notes found so far, each once.
#[derive(Default)]
struct Found {
    refusals: Vec<Refusal>,
    notes: Vec<Refusal>,
}

impl Found {
    /// A refusal, unless one of the same kind and subject was given already.
    fn refuse(&mut self, kind: PreflightKind, source: Option<SourceMap>, subject: String) {
        let given = self
            .refusals
            .iter()
            .any(|refusal| refusal.kind == kind && refusal.subject == subject);
        if !given {
            self.refusals.push(Refusal {
                kind,
                source,
                subject,
            });
        }
    }
}

/// What the lines of a plan use, in plan order: the file scopes' and the tests' nodes, the
/// nodes under steps, loops and calls, and the windows' judging and `let` lines.
#[derive(Default)]
struct Lines<'p> {
    codes: Vec<(&'p hbs_catalog::CommandId, SourceMap)>,
    invokes: Vec<(&'p Invoke, SourceMap)>,
    readings: Vec<(&'p ObservedReading, SourceMap)>,
    starts: Vec<(&'p PlanStart, SourceMap)>,
    /// A session's starts (contract change P3-C1).
    sessions: Vec<(&'p crate::session::PlanSessionStart, SourceMap)>,
}

impl<'p> Lines<'p> {
    /// The lines of the parts of `plan` a run applies (FR judgment 96 judgment 2, widened to
    /// preflight by FX-ENG3 request 5): per file scope with a test of `selected` that is not
    /// skipped (`duts`, `needs`), its `setup`, those tests and its `teardown`, in plan order. A
    /// test the selection left out, a skipped test and the file `setup` and `teardown` of a
    /// file without an applied test are not run, so no line of them is looked at: the engine's
    /// fit takes the same parts (`hbs_engine` `fit::applied`).
    fn applied(plan: &'p Plan, selected: &[usize]) -> Lines<'p> {
        let mut lines = Lines::default();
        // A run suite's scope runs around every file scope when a test of the run runs (ADR
        // 0058): its `setup` first, its `teardown` last.
        let suite = plan.suite_runs(selected);
        if let Some(suite) = suite {
            lines.nodes(&suite.setup);
        }
        for scope in plan.scopes() {
            let mut chosen = scope
                .tests
                .clone()
                .filter(|index| selected.binary_search(index).is_ok())
                .filter_map(|index| plan.tests().get(index))
                .filter(|test| test.skip.is_none())
                .peekable();
            if chosen.peek().is_some() {
                lines.nodes(&scope.setup);
                for test in chosen {
                    lines.test(test);
                }
                lines.nodes(&scope.teardown);
            }
        }
        if let Some(suite) = suite {
            lines.nodes(&suite.teardown);
        }
        lines
    }

    fn of(plan: &'p Plan) -> Lines<'p> {
        let mut lines = Lines::default();
        if let Some(suite) = plan.suite() {
            lines.nodes(&suite.setup);
        }
        for scope in plan.scopes() {
            lines.nodes(&scope.setup);
            if let Some(tests) = plan.tests().get(scope.tests.clone()) {
                for test in tests {
                    lines.test(test);
                }
            }
            lines.nodes(&scope.teardown);
        }
        if let Some(suite) = plan.suite() {
            lines.nodes(&suite.teardown);
        }
        lines
    }

    fn test(&mut self, test: &'p crate::PlanTest) {
        for watch in &test.watches {
            self.observed(&watch.observation.source, watch.source);
        }
        self.nodes(&test.setup);
        self.nodes(&test.body);
        self.nodes(&test.teardown);
    }

    fn nodes(&mut self, nodes: &'p [PlanNode]) {
        for node in nodes {
            self.node(node);
        }
    }

    fn node(&mut self, node: &'p PlanNode) {
        match &node.kind {
            PlanNodeKind::Invoke(invoke) => {
                self.invokes.push((invoke, node.source));
                self.windows(&invoke.windows);
            }
            PlanNodeKind::Check(observation) | PlanNodeKind::WaitUntil { observation, .. } => {
                self.observed(&observation.source, node.source);
            }
            PlanNodeKind::Let { reading, .. } => self.observed(reading, node.source),
            PlanNodeKind::Window(window) => self.windows(std::slice::from_ref(window)),
            PlanNodeKind::Start(start) => {
                self.starts.push((start, node.source));
                self.windows(&start.windows);
            }
            PlanNodeKind::StartSession(start) => {
                self.sessions.push((start, node.source));
                self.windows(&start.windows);
            }
            PlanNodeKind::Update(update) => self.windows(&update.windows),
            PlanNodeKind::Step(step) => {
                if let Some(slot) = &step.slot {
                    self.slot(slot);
                }
                self.nodes(&step.nodes);
            }
            PlanNodeKind::Call(call) => {
                if let crate::CallOrigin::Code { id } = &call.origin {
                    self.codes.push((id, node.source));
                }
                self.nodes(&call.nodes);
                self.windows(&call.windows);
            }
            PlanNodeKind::Repeat { nodes, .. } | PlanNodeKind::ForEach { nodes, .. } => {
                self.nodes(nodes);
            }
            PlanNodeKind::Wait { .. }
            | PlanNodeKind::Stop { .. }
            | PlanNodeKind::Attach { .. }
            | PlanNodeKind::Ask { .. }
            | PlanNodeKind::Operator { .. } => {}
        }
    }

    fn windows(&mut self, windows: &'p [PlanWindow]) {
        for window in windows {
            for entry in &window.entries {
                match entry {
                    WindowEntry::Observer(observer) => {
                        self.observed(&observer.observation.source, observer.source);
                    }
                    WindowEntry::Let(found) => self.observed(&found.reading, found.source),
                    WindowEntry::Ordered(ordered) => {
                        for line in &ordered.lines {
                            self.observed(&line.observation.source, line.source);
                        }
                    }
                }
            }
        }
    }

    /// The lines under a step's `slot` (ADR 0067): what they read, as a window's lines.
    fn slot(&mut self, slot: &'p crate::step_slot::StepSlot) {
        use crate::step_slot::SlotEntry;
        for entry in &slot.entries {
            match entry {
                SlotEntry::Observer(observer) => {
                    self.observed(&observer.observation.source, observer.source);
                }
                SlotEntry::Ordered(ordered) => {
                    for line in &ordered.lines {
                        self.observed(&line.observation.source, line.source);
                    }
                }
                SlotEntry::EndRead(read) => self.observed(&read.observation.source, read.source),
                SlotEntry::Let(found) => self.observed(&found.reading, found.source),
            }
        }
    }

    fn observed(&mut self, source: &'p ObservedSource, at: SourceMap) {
        if let ObservedSource::Code { id, .. } = source {
            self.codes.push((id, at));
        }
        if let ObservedSource::Reading(reading) = source {
            self.readings.push((reading, at));
        }
    }
}

/// `role.member`, the subject of a member's refusal.
fn member(role: &Name, name: &Name) -> String {
    format!("{}.{}", role.as_str(), name.as_str())
}

/// The type of a plan role in the registry of the input.
fn type_of<'r>(input: &PreflightInput<'r>, role: &PlanRole) -> Option<&'r DeviceType> {
    input.registry.type_by_id(&role.type_id)
}

/// The simulated target's members (6.2, the first item).
fn simulated(plan: &Plan, input: &PreflightInput<'_>, lines: &Lines<'_>, found: &mut Found) {
    // Each role's type and what the engine calls for the role by itself.
    let checks = identity_checks(plan, input.registry, input.dut, lines);
    let mut twins: Vec<(&Name, &DeviceType, &Twin)> = Vec::new();
    for role in plan.roles() {
        let twin = type_of(input, role).and_then(|kind| Some((kind, kind.twin.as_ref()?)));
        let Some((kind, twin)) = twin else {
            found.refuse(
                PreflightKind::CannotSimulate,
                None,
                role.role.as_str().to_owned(),
            );
            continue;
        };
        twins.push((&role.role, kind, twin));
        // FR-FNA-21 (design 3: a group the type does not have is an error, TYP-2): a group the
        // profile's role needs that the role's type does not declare is offered by no simulated
        // device either, as by no driver on a bench (`GroupNotOffered`, `role.group`).
        let needs = input
            .dut
            .roles
            .iter()
            .find(|declared| declared.name == role.role)
            .map_or(&[][..], |declared| declared.needs.as_slice());
        for group in needs.iter().filter(|group| !kind.groups.contains(group)) {
            found.refuse(
                PreflightKind::GroupNotOffered,
                None,
                member(&role.role, group),
            );
        }
        if let Some(safe) = role.reach() {
            verb_entry(&role.role, twin, &safe.verb, None, found);
            if let ObservedSource::Reading(reading) = &safe.confirm.source {
                reading_entry(&role.role, kind, twin, &reading.reading, None, found);
            }
        }
        for check in checks.iter().filter(|check| check.role == role.role) {
            reading_entry(&role.role, kind, twin, &check.reading, None, found);
        }
    }
    let twin_of = |role: &Name| {
        twins
            .iter()
            .find(|(name, ..)| *name == role)
            .map(|(_, kind, twin)| (*kind, *twin))
    };
    for (invoke, at) in &lines.invokes {
        if let Some(vendor) = &invoke.vendor {
            found.refuse(
                PreflightKind::CannotSimulate,
                Some(*at),
                format!(
                    "{}.{}.{}",
                    invoke.role.as_str(),
                    vendor.as_str(),
                    invoke.verb.as_str()
                ),
            );
            continue;
        }
        let Some((kind, twin)) = twin_of(&invoke.role) else {
            continue;
        };
        verb_entry(&invoke.role, twin, &invoke.verb, Some(*at), found);
        let Some(verb) = kind.verb(&invoke.verb) else {
            continue;
        };
        for name in &verb.requires_fresh {
            reading_entry(&invoke.role, kind, twin, name, None, found);
        }
        // A verb of a state pair that is not the role's safe verb takes a holding; the scope's
        // end releases it with the safe verb through the guard, which reads that verb's
        // `requires_fresh` readings first (`hbs_engine.md` 16.10 H2).
        let position = plan
            .roles()
            .iter()
            .find(|planned| planned.role == invoke.role)
            .and_then(|planned| planned.position.as_ref());
        if let SafeLookup::Reach(state) = kind.safe_for(position)
            && verb.pair.is_some()
            && verb.name != state.verb
            && let Some(safe) = kind.verb(&state.verb)
        {
            for name in &safe.requires_fresh {
                reading_entry(&invoke.role, kind, twin, name, None, found);
            }
        }
        // FR-FNA-22 (`hbs_engine.md` 17.14): the scope's end calls the verb that releases what
        // this verb turns on (`released_by`) by itself, through the guard, so it and the
        // readings it reads first need their entries too. No partly simulated run.
        if let Some(release) = verb.released_by.as_ref().and_then(|name| kind.verb(name)) {
            verb_entry(&invoke.role, twin, &release.name, None, found);
            for name in &release.requires_fresh {
                reading_entry(&invoke.role, kind, twin, name, None, found);
            }
        }
    }
    for (reading, at) in &lines.readings {
        if let Some((kind, twin)) = twin_of(&reading.role) {
            reading_entry(
                &reading.role,
                kind,
                twin,
                &reading.reading,
                Some(*at),
                found,
            );
        }
    }
    for (start, at) in &lines.starts {
        if let Some((_, twin)) = twin_of(&start.role)
            && !twin.streams.contains(&start.stream)
        {
            found.refuse(
                PreflightKind::CannotSimulate,
                Some(*at),
                member(&start.role, &start.stream),
            );
        }
    }
    // Contract change P3-C1: a session the twin does not declare cannot be simulated, nor one the
    // engine's safe plan stops with a verb the twin does not have.
    for (start, at) in &lines.sessions {
        if let Some((kind, twin)) = twin_of(&start.role)
            && let Some(session) = kind.resources.session(&start.session)
            && session.resides == hbs_catalog::session::Resides::Device
            && let Some(verb) = &session.stopped_by
        {
            verb_entry(&start.role, twin, verb, Some(*at), found);
        }
        if let Some((kind, _)) = twin_of(&start.role)
            && !kind
                .resources
                .twin_sessions
                .iter()
                .any(|entry| entry.session == start.session)
        {
            found.refuse(
                PreflightKind::CannotSimulate,
                Some(*at),
                member(&start.role, &start.session),
            );
        }
    }
}

/// `CannotSimulate` for the verb `verb` of `role` without a twin entry.
fn verb_entry(role: &Name, twin: &Twin, verb: &Name, at: Option<SourceMap>, found: &mut Found) {
    if !twin.verbs.iter().any(|entry| entry.verb == *verb) {
        found.refuse(PreflightKind::CannotSimulate, at, member(role, verb));
    }
}

/// `CannotSimulate` for the level reading `reading` of `role` without a twin entry. An event
/// reading needs none, a derived one is the engine's.
fn reading_entry(
    role: &Name,
    kind: &DeviceType,
    twin: &Twin,
    reading: &Name,
    at: Option<SourceMap>,
    found: &mut Found,
) {
    let level = kind.reading(reading).is_some_and(|declared| {
        declared.class == ReadingClass::Level && declared.derived.is_none()
    });
    // An aggregate reading's entry is the twin's aggregate primitives (contract change P3-C1).
    if kind.resources.aggregate(reading).is_some() {
        let served = kind
            .resources
            .twin_aggregates
            .iter()
            .any(|(name, _)| name == reading);
        if !served {
            found.refuse(PreflightKind::CannotSimulate, at, member(role, reading));
        }
        return;
    }
    if level && !twin.readings.iter().any(|entry| entry.reading == *reading) {
        found.refuse(PreflightKind::CannotSimulate, at, member(role, reading));
    }
}

/// `CannotSimulate` for each condition of the model's rules that reads an event reading of a
/// role of the plan: a rule holds while its conditions hold, and an event does not hold.
fn model_events(plan: &Plan, input: &PreflightInput<'_>, model: &SimModel, found: &mut Found) {
    for rule in &model.rules {
        for condition in &rule.when {
            let Operand::Reading { role, reading, .. } = &condition.left else {
                continue;
            };
            let Some(planned) = plan
                .roles()
                .iter()
                .find(|planned| planned.role == role.value)
            else {
                continue;
            };
            let event = type_of(input, planned)
                .and_then(|kind| kind.reading(&reading.value))
                .is_some_and(|declared| declared.class == ReadingClass::Event);
            if event {
                found.refuse(
                    PreflightKind::CannotSimulate,
                    None,
                    member(&role.value, &reading.value),
                );
            }
        }
    }
}

/// The bench's wiring of the plan's roles (6.2, the second item; plan OD-36 (a)).
fn bench_wiring(
    plan: &Plan,
    input: &PreflightInput<'_>,
    bench: &Bench,
    lines: &Lines<'_>,
    found: &mut Found,
) {
    for (start, at) in &lines.sessions {
        found.refuse(
            PreflightKind::NotInThisStage,
            Some(*at),
            member(&start.role, &start.session),
        );
    }
    let wires = wires_for(bench, &input.dut.name);
    for role in plan.roles() {
        let subject = role.role.as_str().to_owned();
        let devices: Vec<&Device> = wires
            .iter()
            .filter(|wire| wire.role == role.role)
            .filter_map(|wire| {
                bench
                    .devices
                    .iter()
                    .find(|device| device.name == wire.target.value.device)
            })
            .collect();
        if devices.is_empty() {
            found.refuse(PreflightKind::RoleNotWired, None, subject);
            continue;
        }
        let needs: &[Name] = input
            .dut
            .roles
            .iter()
            .find(|declared| declared.name == role.role)
            .map_or(&[], |declared| declared.needs.as_slice());
        for device in devices {
            let driver = input
                .registry
                .packs()
                .iter()
                .filter(|pack| pack.selected)
                .find_map(|pack| {
                    pack.drivers
                        .iter()
                        .find(|driver| driver.id == device.driver.value)
                        .map(|driver| (pack, driver))
                });
            let Some((pack, driver)) = driver else {
                found.refuse(PreflightKind::DriverTypeMismatch, None, subject.clone());
                continue;
            };
            if !matches!(
                pack.state,
                PackState::Product | PackState::Enabled | PackState::Development
            ) {
                found.refuse(
                    PreflightKind::DriverNotEnabled,
                    None,
                    driver.id.as_str().to_owned(),
                );
            }
            if !driver.implements.contains(&role.type_id) {
                found.refuse(PreflightKind::DriverTypeMismatch, None, subject.clone());
            }
            for (invoke, at) in &lines.invokes {
                if invoke.role != role.role {
                    continue;
                }
                if let Some(vendor) = &invoke.vendor {
                    let provides = crate::descriptor::providers(
                        input.registry.vendors(),
                        &role.type_id,
                        vendor,
                        &invoke.verb,
                    )
                    .is_ok_and(|entries| {
                        entries
                            .iter()
                            .any(|entry| entry.pack == pack.id && entry.driver == driver.id)
                    });
                    if !provides {
                        found.refuse(
                            PreflightKind::DriverTypeMismatch,
                            Some(*at),
                            format!(
                                "{}.{}.{}",
                                role.role.as_str(),
                                vendor.as_str(),
                                invoke.verb.as_str()
                            ),
                        );
                    }
                }
            }
            for group in needs {
                if !driver.groups.contains(group) {
                    found.refuse(
                        PreflightKind::GroupNotOffered,
                        None,
                        member(&role.role, group),
                    );
                }
            }
        }
    }
}

/// Whether a line of the plan makes a call the guard reads the identity before.
fn reads_identity(plan: &Plan, registry: &Registry, lines: &Lines<'_>) -> bool {
    lines
        .codes
        .iter()
        .any(|(id, _)| crate::code_needs_identity(registry, id))
        || lines
            .invokes
            .iter()
            .any(|(invoke, _)| needs_identity(plan, registry, invoke))
}

/// The conditions of `[identify]` that bind, when a line makes a call the guard reads the
/// identity before; none otherwise (the engine reads them only then).
fn identity_checks(
    plan: &Plan,
    registry: &Registry,
    dut: &DutProfile,
    lines: &Lines<'_>,
) -> Vec<IdentityCheck> {
    if !reads_identity(plan, registry, lines) {
        return Vec::new();
    }
    dut.identify
        .iter()
        .filter_map(|condition| identity_check(condition, plan, registry))
        .collect()
}

/// `IdentifyUnbound` for each condition of `[identify]` that does not bind, when a line makes
/// a call the guard reads the identity before (6.2, either target).
fn identity(
    plan: &Plan,
    registry: &Registry,
    dut: &DutProfile,
    lines: &Lines<'_>,
    found: &mut Found,
) {
    if !reads_identity(plan, registry, lines) {
        return;
    }
    for (index, condition) in dut.identify.iter().enumerate() {
        if identity_check(condition, plan, registry).is_none() {
            found.refuse(
                PreflightKind::IdentifyUnbound,
                None,
                format!("identify.check[{}]", index + 1),
            );
        }
    }
}

/// The refusals `IdentifyUnbound` of `plan` with these declarations (6.2): one per condition of
/// `dut`'s `[identify]` that does not bind ([`identity_check`]), in the profile's order, when a
/// line of the parts a run with `selection` applies makes a call the guard reads the identity
/// before ([`needs_identity`]); none otherwise. [`preflight`] gives the same refusals for a
/// runnable plan and the same selection (FX-ENG3 request 5). `hbs check` and `hbs plan` ask
/// this of the plan they built, which need not be runnable, so that the profile's fault is
/// shown before a run (`hbs_cli.md` 20.5, 20.6).
pub fn identity_refusals(
    plan: &Plan,
    registry: &Registry,
    dut: &DutProfile,
    selection: &Selection,
) -> Vec<Refusal> {
    let mut found = Found::default();
    let selected = selected_tests(plan, selection);
    identity(
        plan,
        registry,
        dut,
        &Lines::applied(plan, &selected),
        &mut found,
    );
    found.refusals
}

/// The images the lines load (6.2, the image sentence).
fn images(plan: &Plan, input: &PreflightInput<'_>, lines: &Lines<'_>, found: &mut Found) {
    for (invoke, at) in &lines.invokes {
        let kind = plan
            .roles()
            .iter()
            .find(|role| role.role == invoke.role)
            .and_then(|role| type_of(input, role));
        let Some(kind) = kind else {
            continue;
        };
        let params = if let Some(vendor) = &invoke.vendor {
            crate::descriptor::providers(input.registry.vendors(), &kind.id, vendor, &invoke.verb)
                .ok()
                .and_then(|entries| entries.first().map(|entry| entry.params.as_slice()))
        } else {
            kind.verb(&invoke.verb).map(|verb| verb.params.as_slice())
        };
        let Some(params) = params else {
            continue;
        };
        for (name, value) in &invoke.args {
            let image = params
                .iter()
                .any(|param| param.name == *name && param.value_type == ValueType::Image);
            if !image {
                continue;
            }
            match value {
                PlanValue::Dut { path, .. } => {
                    let Some(image) = path.strip_prefix("image.").and_then(Name::new) else {
                        continue;
                    };
                    image_fact(input, &invoke.role, &image, found);
                }
                PlanValue::Literal(Value::Path(path)) => {
                    found.refuse(PreflightKind::ImageUnreadable, Some(*at), path.clone());
                }
                _ => found.refuse(
                    PreflightKind::ImageUnreadable,
                    Some(*at),
                    member(&invoke.role, name),
                ),
            }
        }
    }
}

/// The fact of the profile image `image` loaded on `role`.
fn image_fact(input: &PreflightInput<'_>, role: &Name, image: &Name, found: &mut Found) {
    let subject = image.as_str().to_owned();
    let Some(fact) = input.images.iter().find(|fact| fact.name == *image) else {
        found.refuse(PreflightKind::ImageUnreadable, None, subject);
        return;
    };
    match &fact.state {
        ImageState::Missing => found.refuse(PreflightKind::ImageMissing, None, subject),
        ImageState::Unreadable { .. } => {
            found.refuse(PreflightKind::ImageUnreadable, None, subject);
        }
        ImageState::Present { digest, segments } => {
            let pinned = input
                .dut
                .images
                .iter()
                .find(|declared| declared.name == *image)
                .and_then(|declared| declared.sha256.as_ref());
            if pinned.is_some_and(|pinned| pinned != digest) {
                found.refuse(PreflightKind::ImageDigestMismatch, None, subject.clone());
            }
            let regions: &[AddressRange] = input
                .dut
                .roles
                .iter()
                .find(|declared| declared.name == *role)
                .map_or(&[], |declared| declared.flash_regions.as_slice());
            let inside = segments.iter().all(|segment| {
                regions
                    .iter()
                    .any(|region| region.first <= segment.first && segment.last <= region.last)
            });
            // An image without a segment shows nothing inside: the check does not pass by
            // having nothing to look at (fail-closed).
            if segments.is_empty() {
                found.refuse(PreflightKind::ImageNoSegments, None, subject);
            } else if !inside {
                found.refuse(PreflightKind::ImageOutsideRegions, None, subject);
            }
        }
    }
}

/// The indices of the tests `selection` chooses, in plan order, skipped tests included: a
/// test whose title or `id` is one of `tests` (any test when `tests` is empty) and that has
/// one of `tags` (any test when `tags` is empty).
pub fn selected_tests(plan: &Plan, selection: &Selection) -> Vec<usize> {
    plan.tests()
        .iter()
        .enumerate()
        .filter(|(index, test)| {
            chooses(selection, &test.title, test.id.as_ref(), &test.tags)
                && plan.suite_chooses(*index)
        })
        .map(|(index, _)| index)
        .collect()
}

/// Whether `selection` chooses the test with `title`, `id` and `tags`: the rule of
/// [`selected_tests`], which the binding applies too (judgment D-20, [`build_run_selected`]).
///
/// [`build_run_selected`]: crate::build_run_selected
pub(crate) fn chooses(
    selection: &Selection,
    title: &str,
    id: Option<&Name>,
    tags: &[Name],
) -> bool {
    let named = selection.tests.is_empty()
        || selection
            .tests
            .iter()
            .any(|wanted| wanted == title || id.is_some_and(|id| id.as_str() == wanted));
    let tagged = selection.tags.is_empty() || selection.tags.iter().any(|tag| tags.contains(tag));
    named && tagged
}

/// The names of `selection.tests` that name two tests apart (D-16, FR-ALL-01): the title of
/// one test of the plan and the `id` of another. Each once, in the order of the selection.
/// A run with such a name is refused rather than run with the first match or with both.
pub fn ambiguous_names(plan: &Plan, selection: &Selection) -> Vec<String> {
    let mut names = ambiguous_among(plan.tests(), &selection.tests);
    // In a run suite's plan each entry names tests of its own file (ADR 0058).
    if let Some(suite) = plan.suite() {
        for (scope, entry) in plan.scopes().iter().zip(&suite.selections) {
            let tests = plan.tests().get(scope.tests.clone()).unwrap_or(&[]);
            for name in ambiguous_among(tests, &entry.tests) {
                if !names.contains(&name) {
                    names.push(name);
                }
            }
        }
    }
    names
}

/// The names of `wanted` that are the title of one of `tests` and the `id` of another, each
/// once, in the order of `wanted`.
fn ambiguous_among(tests: &[crate::PlanTest], wanted_names: &[String]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for wanted in wanted_names {
        if names.contains(wanted) {
            continue;
        }
        let titled = tests
            .iter()
            .enumerate()
            .filter(|(_, test)| test.title == *wanted);
        let mut apart = titled.flat_map(|(title, _)| {
            tests.iter().enumerate().filter(move |(id, test)| {
                *id != title && test.id.as_ref().is_some_and(|id| id.as_str() == wanted)
            })
        });
        if apart.next().is_some() {
            names.push(wanted.clone());
        }
    }
    names
}

/// FR-VER-4: the roles the simulation model `model` names that the profile `dut` does not have,
/// each once in the order the model names them (its start states, then each rule's conditions
/// and effects, the `on` of an answer rule among them at its place, FX-STD7), as
/// `ModelRoleUnknown` without a line: the simulator would not build its world and would not
/// serve. `preflight` gives the same refusals for a simulated target with that model; a check
/// that reads the model can ask for them without a plan.
pub fn model_refusals(dut: &DutProfile, model: &SimModel) -> Vec<Refusal> {
    let mut named: Vec<&Name> = Vec::new();
    named.extend(model.initial.iter().map(|initial| &initial.role));
    for rule in &model.rules {
        for condition in &rule.when {
            if let Operand::Reading { role, .. } = &condition.left {
                named.push(&role.value);
            }
        }
        for effect in &rule.effects {
            match effect {
                hbs_bench::RuleEffect::Draw { role, .. }
                | hbs_bench::RuleEffect::Emit { role, .. }
                | hbs_bench::RuleEffect::Put { role, .. }
                | hbs_bench::RuleEffect::On { role, .. } => named.push(role),
                _ => {}
            }
        }
    }
    let mut refusals: Vec<Refusal> = Vec::new();
    for role in named {
        let known = dut.roles.iter().any(|declared| declared.name == *role);
        let given = refusals
            .iter()
            .any(|refusal| refusal.subject == role.as_str());
        if !known && !given {
            refusals.push(Refusal {
                kind: PreflightKind::ModelRoleUnknown,
                source: None,
                subject: role.as_str().to_owned(),
            });
        }
    }
    refusals
}

/// FX-MRG request 2 (FR judgment 96, section 9): each name the simulation model `model` gives a
/// role's twin that the twin of the role's type does not have where the model uses it, as
/// `ModelNameUnknown` without a line, its subject `role.name`, each once, in the order the model
/// names them (its start states, then each rule's conditions and effects). The names are the
/// ones the world looks up when it is built (`hbs_sim.md` 4.6, `UnknownName`):
///
/// - a value of a start state: a state variable of the twin (`[twin] state`);
/// - a rule's condition: a reading the twin gives values of (a twin reading entry) and the
///   field it reads (the reading's own name when it names none), a field of that reading the
///   entry gives. A reading the type declares as an event is not looked at here: such a
///   condition is `CannotSimulate` (`model_events`);
/// - a draw: an input of the twin (`[twin] inputs`);
/// - a `put`: a table of the twin;
/// - the `on` of an answer rule (FX-STD7): the verb, a verb of the type with a twin entry, and
///   each argument it writes, a parameter of that verb (`answered_names`; the subject of an
///   argument is `role.argument`).
///
/// A role the profile does not have is [`model_refusals`]'; a role whose type the registry does
/// not have, or whose type has no twin, has nothing to look up here (preflight refuses the role
/// when a line uses it). The kinds, units and values of the model are the world's to check.
/// `preflight` gives the same refusals for a simulated target with that model; `hbs check`
/// asks for them without a plan.
pub fn model_name_refusals(
    dut: &DutProfile,
    registry: &Registry,
    model: &SimModel,
) -> Vec<Refusal> {
    let twin_of = |role: &Name| {
        let declared = dut.roles.iter().find(|declared| declared.name == *role)?;
        let hbs_catalog::TypeLookup::Found(kind) = registry.lookup(&declared.type_name) else {
            return None;
        };
        Some((kind, kind.twin.as_ref()?))
    };
    let mut named: Vec<(&Name, &Name)> = Vec::new();
    for initial in &model.initial {
        if let Some((_, twin)) = twin_of(&initial.role) {
            for (name, _) in &initial.values {
                if !twin.state.iter().any(|var| var.name == *name) {
                    named.push((&initial.role, name));
                }
            }
        }
    }
    for rule in &model.rules {
        for condition in &rule.when {
            let Operand::Reading {
                role,
                reading,
                field,
                ..
            } = &condition.left
            else {
                continue;
            };
            let Some((kind, twin)) = twin_of(&role.value) else {
                continue;
            };
            let event = kind
                .reading(&reading.value)
                .is_some_and(|declared| declared.class == ReadingClass::Event);
            if event {
                continue;
            }
            let Some(entry) = twin
                .readings
                .iter()
                .find(|entry| entry.reading == reading.value)
            else {
                named.push((&role.value, &reading.value));
                continue;
            };
            let field = field.as_ref().map_or(&reading.value, |field| &field.value);
            let declared = kind
                .reading(&reading.value)
                .is_some_and(|declared| declared.fields.iter().any(|known| known.name == *field));
            let given = entry.values.iter().any(|(known, _)| known == field);
            if !(declared && given) {
                named.push((&role.value, field));
            }
        }
        for effect in &rule.effects {
            if let hbs_bench::RuleEffect::On { role, verb, args } = effect {
                named.extend(answered_names(twin_of(role), role, verb, args));
                continue;
            }
            let (role, name, known) = match effect {
                hbs_bench::RuleEffect::Draw { role, input, .. } => (
                    role,
                    input,
                    twin_of(role).map(|(_, twin)| twin.inputs.iter().any(|var| var.name == *input)),
                ),
                hbs_bench::RuleEffect::Put { role, table, .. } => (
                    role,
                    table,
                    twin_of(role)
                        .map(|(_, twin)| twin.tables.iter().any(|known| known.name == *table)),
                ),
                _ => continue,
            };
            if known == Some(false) {
                named.push((role, name));
            }
        }
    }
    let mut refusals: Vec<Refusal> = Vec::new();
    for (role, name) in named {
        let subject = member(role, name);
        if !refusals.iter().any(|refusal| refusal.subject == subject) {
            refusals.push(Refusal {
                kind: PreflightKind::ModelNameUnknown,
                source: None,
                subject,
            });
        }
    }
    refusals
}

/// The names the `on` of an answer rule (`hbs_bench.md` 5.5, FX-STD7) gives the role `role`
/// whose type and twin `found` are that the world would not find when it is built
/// (`hbs_sim.md` 6.5, `UnknownName`), in this order: the verb, when the type does not declare
/// it or its twin has no entry for it (a verb without one is never carried out, so it has no
/// call to answer); then each argument the rule writes, in model order, that is not a
/// parameter of the verb the type declares (looked at only when the type declares the verb).
/// Whether an argument's text reads as its parameter's type is the world's to check, as for
/// every value of a model. A role without a type or twin (`found` is `None`) gives nothing.
fn answered_names<'m>(
    found: Option<(&DeviceType, &Twin)>,
    role: &'m Name,
    verb: &'m Name,
    args: &'m [(Name, hbs_schema::Spanned<String>)],
) -> Vec<(&'m Name, &'m Name)> {
    let Some((kind, twin)) = found else {
        return Vec::new();
    };
    let declared = kind.verb(verb);
    let carried = twin.verbs.iter().any(|entry| entry.verb == *verb);
    let mut named = Vec::new();
    if declared.is_none() || !carried {
        named.push((role, verb));
    }
    if let Some(declared) = declared {
        for (arg, _) in args {
            if !declared.params.iter().any(|param| param.name == *arg) {
                named.push((role, arg));
            }
        }
    }
    named
}
