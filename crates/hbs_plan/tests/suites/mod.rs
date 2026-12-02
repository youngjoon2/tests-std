//! Package SUITE-N1 (ADR 0058; `hbs_plan.md` 「실행 묶음의 계획」): the plan of a run suite.
//! The scope file is the outermost scope node, its setup and teardown at the paths `suite`,
//! `setup` and `suite`, `teardown`, bound first with every line applied; a `test` of it is
//! `suite-scope-test` (the hand file `fixtures/s11/suites/refused/scope_test.hbt` and its
//! `.diag`); each entry selects the tests of its own file; an entry that selects none is
//! `suite-entry-empty` on its `file` value. The plans of the entries' files are those of the same
//! files planned without a suite.

use hbs_bench::fixtures::dut_ecu_a;
use hbs_bench::suite::{Suite, SuiteEntry};
use hbs_catalog::Registry;
use hbs_catalog::fixtures::std_registry_declared;
use hbs_plan::{
    DutInput, PlanInput, PlanKind, Selection, SourceFile, build_run, build_suite, render,
    selected_tests,
};
use hbs_schema::fixtures::{digest, name};
use hbs_schema::{Digest, Layer, ScopeSeg, Severity, Spanned, StopOn};
use hbs_text::{ByteRange, TextDocument};

const SCOPE_TEST: &str = include_str!("../../../../fixtures/s11/suites/refused/scope_test.hbt");
const SCOPE_TEST_DIAG: &str =
    include_str!("../../../../fixtures/s11/suites/refused/scope_test.diag");
const SCOPE: &str = include_str!("../../../../fixtures/s11/suites/project/suites/common.hbt");
const TAGGED: &str = "uses supply main\n\ntest Smoke\n  tags smoke\n  expect main.output == off\n\ntest Long\n  expect main.output == off\n";
const NAMED: &str = "uses supply main\n\ntest First\n  expect main.output == off\n\ntest Second\n  id second\n  expect main.output == off\n";

struct Files {
    documents: Vec<TextDocument>,
    scripts: Vec<hbs_script::Script>,
    digests: Vec<Digest>,
}

fn files(texts: &[&str]) -> Files {
    let documents: Vec<TextDocument> = texts
        .iter()
        .map(|text| TextDocument::parse(text.as_bytes()).unwrap_or_else(|e| panic!("{e:?}")))
        .collect();
    let scripts = documents.iter().map(hbs_script::parse).collect();
    let digests = (0..texts.len())
        .map(|index| digest(['c', 'd', 'e', 'f'][index]))
        .collect();
    Files {
        documents,
        scripts,
        digests,
    }
}

fn entry(file: &str, tags: &[&str], tests: &[&str], at: usize) -> SuiteEntry {
    SuiteEntry {
        file: Spanned {
            value: file.to_owned(),
            range: ByteRange {
                start: at,
                end: at + file.len() + 2,
            },
        },
        tags: tags.iter().map(|tag| name(tag)).collect(),
        tests: tests.iter().map(|test| (*test).to_owned()).collect(),
    }
}

fn suite(scope: bool, entries: Vec<SuiteEntry>) -> Suite {
    Suite {
        name: name("nightly"),
        scope: scope.then(|| Spanned {
            value: "common.hbt".to_owned(),
            range: ByteRange { start: 0, end: 0 },
        }),
        stop_on: vec![StopOn::Fail],
        duts: None,
        entries,
    }
}

/// The plan of `value` whose entries are the first `entries` texts and whose scope file, when
/// `scope`, is the last.
fn planned(value: &Suite, texts: &[&str], scope: bool) -> hbs_plan::Plan {
    let registry: Registry = std_registry_declared();
    let dut = dut_ecu_a();
    let files = files(texts);
    let sources: Vec<SourceFile<'_>> = files
        .documents
        .iter()
        .zip(&files.scripts)
        .zip(&files.digests)
        .map(|((document, script), digest)| SourceFile::new(document, script, digest))
        .collect();
    let input = |file| plan_input(file, &registry, &dut);
    let entries = if scope { texts.len() - 1 } else { texts.len() };
    let inputs: Vec<PlanInput<'_>> = sources[..entries].iter().map(input).collect();
    let scope_input = scope.then(|| input(&sources[entries]));
    build_suite(
        value,
        scope_input
            .as_ref()
            .map(|input| (input, Default::default())),
        &inputs,
        &[],
    )
}

/// The hand scope file with a `test` gives exactly its `.diag` on the scope file (error,
/// structure, on the keyword `test`), and the plan does not run. Catches a scope file's test run
/// as a test of the suite, the finding on another file or range, and a binding-layer finding.
#[test]
fn a_test_in_the_scope_file_is_the_hand_finding() {
    let value = suite(true, vec![entry("t.hbt", &[], &[], 0)]);
    let plan = planned(&value, &[TAGGED, SCOPE_TEST], true);
    let scope_file = plan
        .suite()
        .and_then(|suite| suite.file)
        .expect("the scope file");
    assert_eq!(plan.files()[scope_file as usize], digest('d'));
    let on_scope: Vec<_> = plan
        .foreign_diagnostics()
        .iter()
        .filter(|(file, _)| *file == scope_file)
        .map(|(_, diagnostic)| diagnostic)
        .collect();
    let mut text = String::from("hbs-diag 1\n");
    for finding in &on_scope {
        let before = &SCOPE_TEST[..finding.range.start];
        let line = before.matches('\n').count() + 1;
        let column = before.rsplit('\n').next().unwrap_or("").chars().count() + 1;
        text.push_str(&format!(
            "{line}:{column} {} {} {} {}..{}\n",
            finding.severity.as_str(),
            finding.layer.as_str(),
            finding.kind.0,
            finding.range.start,
            finding.range.end
        ));
    }
    assert_eq!(text, SCOPE_TEST_DIAG);
    assert_eq!(PlanKind::SuiteScopeTest.layer(), Layer::Structure);
    assert_eq!(
        plan.tests().len(),
        2,
        "the scope file's test is no test of the suite"
    );
    assert!(plan.into_runnable().is_err());
}

/// The scope file's setup and teardown are the suite's, at the paths `suite`, `setup` and
/// `suite`, `teardown`, of the scope file; plan file 0 is the first entry's file and the entries'
/// file scopes and tests are those of the same files planned without a suite. Catches the scope
/// file taken for a test file (a file scope of its own, index 0), and the suite's lines at the
/// path `file`.
#[test]
fn the_scope_file_is_the_suites_outermost_scope() {
    let value = suite(
        true,
        vec![entry("a.hbt", &[], &[], 0), entry("b.hbt", &[], &[], 0)],
    );
    let plan = planned(&value, &[TAGGED, NAMED, SCOPE], true);
    let scope = plan.suite().expect("a suite's plan");
    assert_eq!(scope.name, name("nightly"));
    assert_eq!(scope.stop_on, [StopOn::Fail]);
    assert_eq!(plan.files()[0], digest('c'));
    assert_eq!(scope.file, Some(2));
    assert_eq!(plan.scopes().len(), 2);
    let paths = |nodes: &[hbs_plan::PlanNode]| -> Vec<Vec<ScopeSeg>> {
        nodes.iter().map(|node| node.step.path.clone()).collect()
    };
    assert_eq!(
        paths(&scope.setup),
        [vec![ScopeSeg::Suite, ScopeSeg::Setup]]
    );
    assert_eq!(
        paths(&scope.teardown),
        [vec![ScopeSeg::Suite, ScopeSeg::Teardown]]
    );
    assert!(
        scope
            .setup
            .iter()
            .all(|node| node.step.input == digest('e'))
    );
    // The suite's scopes are named by the `setup` and `teardown` lines themselves (lines 3 and
    // 6 of the hand scope file), as the hand record names them.
    let lines = |step: &Option<hbs_schema::StepRef>| {
        step.as_ref().map(|step| (step.line, step.path.clone()))
    };
    assert_eq!(
        lines(&scope.setup_step),
        Some((3, vec![ScopeSeg::Suite, ScopeSeg::Setup]))
    );
    assert_eq!(
        lines(&scope.teardown_step),
        Some((6, vec![ScopeSeg::Suite, ScopeSeg::Teardown]))
    );
    // The entries' files as planned alone.
    let registry: Registry = std_registry_declared();
    let dut = dut_ecu_a();
    let alone = files(&[TAGGED, NAMED]);
    let sources: Vec<SourceFile<'_>> = alone
        .documents
        .iter()
        .zip(&alone.scripts)
        .zip(&alone.digests)
        .map(|((document, script), digest)| SourceFile::new(document, script, digest))
        .collect();
    let inputs: Vec<PlanInput<'_>> = sources
        .iter()
        .map(|source| PlanInput {
            files: std::slice::from_ref(source),
            pack_groups: &[],
            registry: &registry,
            dut: Some(DutInput {
                profile: &dut,
                procedures: None,
            }),
            listed: &[],
        })
        .collect();
    let without = build_run(&inputs);
    assert_eq!(plan.tests(), without.tests());
    assert_eq!(plan.scopes(), without.scopes());
    assert!(without.suite().is_none());
    assert!(plan.into_runnable().is_ok());
}

/// Each entry selects the tests of its own file (its `tags`, its `test` by title or id), the
/// suite's selection being empty; an entry that selects none of its file's tests is
/// `suite-entry-empty` on its `file` value (a warning: the plan runs). Catches an entry's
/// selection applied to every file, an empty entry left unsaid, and one that refuses the plan.
#[test]
fn each_entry_selects_its_own_files_tests() {
    let value = suite(
        false,
        vec![
            entry("a.hbt", &["smoke"], &[], 10),
            entry("b.hbt", &[], &["second"], 30),
            entry("c.hbt", &[], &["Nothing"], 50),
        ],
    );
    let plan = planned(&value, &[TAGGED, NAMED, TAGGED], false);
    let chosen: Vec<&str> = selected_tests(&plan, &Selection::default())
        .into_iter()
        .map(|index| plan.tests()[index].title.as_str())
        .collect();
    assert_eq!(chosen, ["Smoke", "Second"]);
    let scope = plan.suite().expect("a suite's plan");
    assert_eq!(scope.file, None);
    assert!(scope.setup.is_empty() && scope.teardown.is_empty());
    let found: Vec<(&str, Severity, ByteRange)> = scope
        .diagnostics
        .iter()
        .map(|diagnostic| (diagnostic.kind.0, diagnostic.severity, diagnostic.range))
        .collect();
    assert_eq!(
        found,
        [(
            "suite-entry-empty",
            Severity::Warning,
            ByteRange { start: 50, end: 57 }
        )]
    );
    assert_eq!(scope.diagnostics[0].layer, Layer::Binding);
    assert!(plan.into_runnable().is_ok());
}

/// The scope file's lines are always applied: a role its `uses` line names that the profile does
/// not declare is `role-undeclared`, whatever the entries select. Catches the scope file bound
/// with an entry's selection (its role taken as unused).
#[test]
fn the_scope_files_roles_are_the_profiles() {
    let value = suite(true, vec![entry("a.hbt", &["none"], &[], 0)]);
    let scope = "uses supply nowhere\n\nsetup\n  nowhere.on\n";
    let plan = planned(&value, &[TAGGED, scope], true);
    let file = plan
        .suite()
        .and_then(|suite| suite.file)
        .expect("the scope");
    assert!(
        plan.foreign_diagnostics()
            .iter()
            .any(|(at, diagnostic)| *at == file && diagnostic.kind.0 == "role-undeclared"),
        "{:?}",
        plan.foreign_diagnostics()
    );
}

/// Package SUITE-N2 (`hbs_plan.md` 5): the plan text holds the suite's block after the slots and
/// before the file scopes: its name, its stop words, its scope file's number, then in run order
/// its setup (with the step of the `setup` line), one line per entry naming its file scope by
/// file number with the entry's selection, and its teardown. The file scopes and tests are
/// written as for any plan. The texts are written here by hand. Catches the suite left out of
/// the text, its parts in another order or under another file, an entry's selection dropped or
/// put on another entry, and the setup's step left out.
#[test]
fn the_plan_text_shows_the_suite_block_in_run_order() {
    let value = suite(
        true,
        vec![
            entry("a.hbt", &["smoke"], &[], 10),
            entry("b.hbt", &[], &["second"], 30),
        ],
    );
    let plan = planned(&value, &[TAGGED, NAMED, SCOPE], true);
    let role = "role main supply@1 safe off de_energize confirm main.output:output level poll 100 ms == off";
    let check = "check main.output:output level poll 100 ms == off";
    let (c, d, e) = (digest('c'), digest('d'), digest('e'));
    let lines = [
        "hbs-plan 1".to_owned(),
        format!("file 0 {}", c.as_str()),
        format!("file 1 {}", d.as_str()),
        format!("file 2 {}", e.as_str()),
        "profile ecu_a".to_owned(),
        role.to_owned(),
        "suite nightly stop_on fail scope 2".to_owned(),
        "  setup at 2:3 suite/setup".to_owned(),
        "    invoke main.set voltage=12 V limit=2 A at 2:4 suite/setup".to_owned(),
        "  entry 0 tag smoke".to_owned(),
        "  entry 1 test \"second\"".to_owned(),
        "  teardown at 2:6 suite/teardown".to_owned(),
        "    invoke main.off at 2:7 suite/teardown".to_owned(),
        "scope 0".to_owned(),
        "  test \"Smoke\" at 0:3 file/test:1".to_owned(),
        "    tags smoke".to_owned(),
        "    on fail stop".to_owned(),
        "    body".to_owned(),
        format!("      {check} at 0:5 file/test:1"),
        "  test \"Long\" at 0:7 file/test:2".to_owned(),
        "    on fail stop".to_owned(),
        "    body".to_owned(),
        format!("      {check} at 0:8 file/test:2"),
        "scope 1".to_owned(),
        "  test \"First\" at 1:3 file/test:1".to_owned(),
        "    on fail stop".to_owned(),
        "    body".to_owned(),
        format!("      {check} at 1:4 file/test:1"),
        "  test \"Second\" at 1:6 file/test:2".to_owned(),
        "    id second".to_owned(),
        "    on fail stop".to_owned(),
        "    body".to_owned(),
        format!("      {check} at 1:8 file/test:2"),
    ];
    let expected: String = lines.iter().map(|line| format!("{line}\n")).collect();
    assert_eq!(render(&plan), expected);
}

/// A suite without a scope file and without stop words says both (`none`), and its finding on
/// the suite file (`suite-entry-empty`) is a diagnostic line whose file is `suite`, after the
/// plan's own. Catches an empty policy or a missing scope left unsaid, and the suite file's
/// finding put on plan file 0 or left out.
#[test]
fn the_plan_text_names_what_the_suite_does_not_have() {
    let mut value = suite(false, vec![entry("a.hbt", &[], &["Nothing"], 50)]);
    value.stop_on.clear();
    let plan = planned(&value, &[TAGGED], false);
    let text = render(&plan);
    let lines: Vec<&str> = text.lines().collect();
    assert!(
        lines.contains(&"suite nightly stop_on none scope none"),
        "{text}"
    );
    assert!(lines.contains(&"  entry 0 test \"Nothing\""), "{text}");
    assert_eq!(
        lines.last(),
        Some(&"diagnostic suite 50..57 warning binding suite-entry-empty"),
        "{text}"
    );
    assert!(
        !text.contains("  setup") && !text.contains("  teardown"),
        "{text}"
    );
}

/// The plan input of one file alone, on these declarations.
fn plan_input<'a>(
    file: &'a SourceFile<'a>,
    registry: &'a Registry,
    dut: &'a hbs_bench::DutProfile,
) -> PlanInput<'a> {
    PlanInput {
        files: std::slice::from_ref(file),
        pack_groups: &[],
        registry,
        dut: Some(DutInput {
            profile: dut,
            procedures: None,
        }),
        listed: &[],
    }
}
