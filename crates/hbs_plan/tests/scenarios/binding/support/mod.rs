//! Helpers of the binding tests: the stage-2 scenarios as a table of inputs, and the parts of a
//! plan with what the static checks of S2-N9b add taken out. Nothing here is the code under
//! test.

use hbs_bench::DutProfile;
use hbs_bench::fixtures::{dut_ecu_a, dut_ecu_b, dut_rig_a};
use hbs_catalog::fixtures::{registry_demo, std_registry};
use hbs_catalog::{CommandId, Registry};
use hbs_plan::{
    DutInput, FileScope, ImportTarget, Listed, Observation, ObservedSource, Observer, Plan,
    PlanInput, PlanNode, PlanNodeKind, PlanRole, PlanSlot, PlanTest, PlanTestExpr, PlanWindow,
    RoleSafe, SourceFile, WindowEntry, build, build_run,
};
use hbs_schema::fixtures::type_name;
use hbs_schema::{Diagnostic, Digest};
use hbs_script::{NodeKind, Script, parse};
use hbs_text::TextDocument;

/// The kinds of the static checks the plan fixtures hold and S2-N9b gives (S2-C decisions 29
/// item 5): the binding of this package does not make them.
pub const CHECKS: [&str; 2] = ["left-held", "stimulus-unconfirmed"];

/// One file of a scenario: its document, script and digest.
pub struct FileOf {
    pub document: TextDocument,
    pub script: Script,
    pub digest: Digest,
}

impl FileOf {
    /// The file with the script `hbs_script::parse` gives.
    pub fn parsed(document: TextDocument, digest: Digest) -> FileOf {
        let script = parse(&document);
        FileOf {
            document,
            script,
            digest,
        }
    }

    /// The file with the hand-built script.
    pub fn built(document: TextDocument, script: Script, digest: Digest) -> FileOf {
        FileOf {
            document,
            script,
            digest,
        }
    }

    /// The input file, without imports.
    pub fn source(&self) -> SourceFile<'_> {
        SourceFile::new(&self.document, &self.script, &self.digest)
    }

    /// The input file whose every `import` line names file `target`.
    pub fn importing(&self, target: usize) -> SourceFile<'_> {
        let mut source = self.source();
        source.imports = self
            .script
            .nodes
            .iter()
            .filter(|node| matches!(node.kind, NodeKind::Import(_)))
            .map(|node| (node.line, ImportTarget::File(target)))
            .collect();
        source
    }
}

/// The declarations a scenario binds to.
pub struct Declarations {
    pub registry: Registry,
    pub run: DutProfile,
    pub listed: Vec<DutProfile>,
}

impl Declarations {
    pub fn example(run: DutProfile, listed: Vec<DutProfile>) -> Declarations {
        Declarations {
            registry: std_registry(),
            run,
            listed,
        }
    }

    pub fn demo() -> Declarations {
        Declarations {
            registry: registry_demo(),
            run: dut_rig_a(),
            listed: Vec::new(),
        }
    }

    pub fn ecu_a_with_b() -> Declarations {
        Declarations::example(dut_ecu_a(), vec![dut_ecu_b()])
    }

    pub fn ecu_a() -> Declarations {
        Declarations::example(dut_ecu_a(), Vec::new())
    }

    /// The listed profiles as plan input.
    pub fn listed(&self) -> Vec<Listed<'_>> {
        self.listed
            .iter()
            .map(|profile| {
                Listed::Profile(DutInput {
                    profile,
                    procedures: None,
                })
            })
            .collect()
    }

    /// The plan of the files `files` with these declarations.
    pub fn build(&self, files: &[SourceFile<'_>], pack_groups: &[(CommandId, usize)]) -> Plan {
        let listed = self.listed();
        build(&PlanInput {
            files,
            pack_groups,
            registry: &self.registry,
            dut: Some(DutInput {
                profile: &self.run,
                procedures: None,
            }),
            listed: &listed,
        })
    }

    /// The run-level plan of several test files with these declarations.
    pub fn build_run(&self, inputs: &[&[SourceFile<'_>]]) -> Plan {
        let listed = self.listed();
        let inputs: Vec<PlanInput<'_>> = inputs
            .iter()
            .map(|files| PlanInput {
                files,
                pack_groups: &[],
                registry: &self.registry,
                dut: Some(DutInput {
                    profile: &self.run,
                    procedures: None,
                }),
                listed: &listed,
            })
            .collect();
        build_run(&inputs)
    }
}

/// The pack group id `demo.spin_up@1`.
pub fn spin_up_id() -> CommandId {
    CommandId {
        name: type_name("demo.spin_up"),
        major: Some(1),
    }
}

/// A plan's parts without what the static checks of S2-N9b add: the diagnostics of
/// [`CHECKS`] and the estimate `effective_period` of the observers (plan OD-32 (a), which the
/// stage-2 twins of the stage-1 fixtures carry and S2-N9b takes over with them).
#[derive(Debug, PartialEq, Eq)]
pub struct Bound {
    pub files: Vec<Digest>,
    pub profile: Option<String>,
    pub roles: Vec<PlanRole>,
    pub scopes: Vec<FileScope>,
    pub tests: Vec<PlanTest>,
    pub slots: Vec<PlanSlot>,
    pub diagnostics: Vec<Diagnostic>,
    pub foreign: Vec<(u32, Diagnostic)>,
}

impl Bound {
    pub fn of(plan: &Plan) -> Bound {
        let keep = |diagnostic: &Diagnostic| !CHECKS.contains(&diagnostic.kind.0);
        Bound {
            files: plan.files().to_vec(),
            profile: plan.profile().map(|name| name.as_str().to_owned()),
            roles: plan
                .roles()
                .iter()
                .cloned()
                .map(role_without_estimate)
                .collect(),
            scopes: plan
                .scopes()
                .iter()
                .map(|scope| FileScope {
                    file: scope.file,
                    setup: nodes_without_estimate(&scope.setup),
                    teardown: nodes_without_estimate(&scope.teardown),
                    tests: scope.tests.clone(),
                })
                .collect(),
            tests: plan.tests().iter().map(test_without_estimate).collect(),
            slots: plan.slots().to_vec(),
            diagnostics: plan
                .diagnostics()
                .iter()
                .filter(|diagnostic| keep(diagnostic))
                .cloned()
                .collect(),
            foreign: plan
                .foreign_diagnostics()
                .iter()
                .filter(|(_, diagnostic)| keep(diagnostic))
                .cloned()
                .collect(),
        }
    }
}

fn role_without_estimate(mut role: PlanRole) -> PlanRole {
    if let RoleSafe::Reach(safe) = &mut role.safe {
        observation_without_estimate(&mut safe.confirm);
    }
    role
}

fn test_without_estimate(test: &PlanTest) -> PlanTest {
    let mut test = test.clone();
    test.watches.iter_mut().for_each(observer_without_estimate);
    test.setup = nodes_without_estimate(&test.setup);
    test.body = nodes_without_estimate(&test.body);
    test.teardown = nodes_without_estimate(&test.teardown);
    test
}

pub fn nodes_without_estimate(nodes: &[PlanNode]) -> Vec<PlanNode> {
    nodes
        .iter()
        .cloned()
        .map(|mut node| {
            node_without_estimate(&mut node);
            node
        })
        .collect()
}

fn node_without_estimate(node: &mut PlanNode) {
    match &mut node.kind {
        PlanNodeKind::Invoke(invoke) => invoke.windows.iter_mut().for_each(window_without_estimate),
        PlanNodeKind::Check(observation) => observation_without_estimate(observation),
        PlanNodeKind::Step(step) => step.nodes.iter_mut().for_each(node_without_estimate),
        PlanNodeKind::Call(call) => {
            call.nodes.iter_mut().for_each(node_without_estimate);
            call.windows.iter_mut().for_each(window_without_estimate);
        }
        PlanNodeKind::WaitUntil { observation, .. } => observation_without_estimate(observation),
        PlanNodeKind::Let { reading, .. } => source_without_estimate(reading),
        PlanNodeKind::Window(window) => window_without_estimate(window),
        PlanNodeKind::Start(start) => start.windows.iter_mut().for_each(window_without_estimate),
        PlanNodeKind::Repeat { nodes, .. } | PlanNodeKind::ForEach { nodes, .. } => {
            nodes.iter_mut().for_each(node_without_estimate);
        }
        _ => {}
    }
}

fn window_without_estimate(window: &mut PlanWindow) {
    for entry in &mut window.entries {
        match entry {
            WindowEntry::Observer(observer) => observer_without_estimate(observer),
            WindowEntry::Let(found) => source_without_estimate(&mut found.reading),
        }
    }
}

fn observer_without_estimate(observer: &mut Observer) {
    observation_without_estimate(&mut observer.observation);
}

fn observation_without_estimate(observation: &mut Observation) {
    source_without_estimate(&mut observation.source);
    let _: &PlanTestExpr = &observation.test;
}

fn source_without_estimate(source: &mut ObservedSource) {
    if let ObservedSource::Reading(reading) = source {
        reading.effective_period = None;
    }
}

/// A plan text without what the static checks of S2-N9b add: the ` effective <period>` of an
/// observer and the diagnostic lines of [`CHECKS`].
pub fn text_without_checks(text: &str) -> String {
    let mut out = String::new();
    for line in text.lines() {
        if line.starts_with("diagnostic ")
            && CHECKS
                .iter()
                .any(|kind| line.split(' ').any(|word| word == *kind))
        {
            continue;
        }
        let mut words: Vec<&str> = Vec::new();
        let mut skip = 0;
        for word in line.split(' ') {
            if skip > 0 {
                skip -= 1;
                continue;
            }
            if word == "effective" && !words.is_empty() {
                skip = 2;
                continue;
            }
            words.push(word);
        }
        out.push_str(&words.join(" "));
        out.push('\n');
    }
    out
}

/// A test file written in a test: its document and script (`hbs_script::parse`) and a digest
/// made from `mark` (no file's digest).
pub fn written(text: &str, mark: char) -> FileOf {
    let document = TextDocument::parse(text.as_bytes())
        .unwrap_or_else(|error| panic!("a written file is UTF-8: {error:?}"));
    FileOf::parsed(document, hbs_schema::fixtures::digest(mark))
}

/// The line of `document` a range starts on.
pub fn line_of(document: &TextDocument, at: hbs_text::ByteRange) -> usize {
    document
        .lines()
        .iter()
        .find(|line| line.content.start <= at.start && at.start <= line.content.end)
        .map_or(0, |line| line.number)
}

/// Diagnostics as `(line, text of the range, kind)`, for reading in a test.
pub fn named(document: &TextDocument, diagnostics: &[Diagnostic]) -> Vec<(usize, String, String)> {
    diagnostics
        .iter()
        .map(|diagnostic| {
            (
                line_of(document, diagnostic.range),
                document
                    .text(diagnostic.range)
                    .unwrap_or("<outside>")
                    .to_owned(),
                diagnostic.kind.0.to_owned(),
            )
        })
        .collect()
}

/// The binding's diagnostics of the plan's first file as `(line, text, kind)`.
pub fn binding_of(plan: &Plan, document: &TextDocument) -> Vec<(usize, String, String)> {
    let binding: Vec<Diagnostic> = plan
        .diagnostics()
        .iter()
        .filter(|diagnostic| diagnostic.layer == hbs_schema::Layer::Binding)
        .cloned()
        .collect();
    named(document, &binding)
}

/// `(line, text, kind)` with owned strings, for an expected list.
pub fn at(line: usize, text: &str, kind: &str) -> (usize, String, String) {
    (line, text.to_owned(), kind.to_owned())
}

/// Every node of a list, outside in, in plan order: the nodes under steps, loops and calls
/// too.
pub fn every_node(nodes: &[PlanNode]) -> Vec<&PlanNode> {
    let mut found = Vec::new();
    for node in nodes {
        found.push(node);
        let inner: &[PlanNode] = match &node.kind {
            PlanNodeKind::Step(step) => &step.nodes,
            PlanNodeKind::Call(call) => &call.nodes,
            PlanNodeKind::Repeat { nodes, .. } | PlanNodeKind::ForEach { nodes, .. } => nodes,
            _ => &[],
        };
        found.extend(every_node(inner));
    }
    found
}

/// Every node of a plan: the file scopes' and the tests' sections.
pub fn plan_nodes(plan: &Plan) -> Vec<&PlanNode> {
    let mut found = Vec::new();
    for scope in plan.scopes() {
        found.extend(every_node(&scope.setup));
        found.extend(every_node(&scope.teardown));
    }
    for test in plan.tests() {
        found.extend(every_node(&test.setup));
        found.extend(every_node(&test.body));
        found.extend(every_node(&test.teardown));
    }
    found
}
