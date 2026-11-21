//! Helpers of the binding tests: the stage-2 scenarios as a table of inputs, files written in a
//! test, and the findings of a plan as lines and texts. Nothing here is the code under test.

use hbs_bench::DutProfile;
use hbs_bench::fixtures::{dut_ecu_a, dut_ecu_b, dut_rig_a};
use hbs_catalog::fixtures::{registry_demo, std_registry};
use hbs_catalog::{CommandId, Registry};
use hbs_plan::{
    DutInput, ImportTarget, Listed, Plan, PlanInput, PlanNode, PlanNodeKind, SourceFile, build,
    build_run,
};
use hbs_schema::fixtures::type_name;
use hbs_schema::{Diagnostic, Digest};
use hbs_script::{NodeKind, Script, parse};
use hbs_text::TextDocument;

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
