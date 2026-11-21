//! Runs of several test files and files that are not of their document (description document,
//! sections 4.10 item 11 and 4.11): one role bound two ways by two files is `role-conflict` on
//! the second, naming the file that bound it first, a test file's diagnostics after the first
//! are of that file, and a script whose
//! line ids are not of its document is `source-mismatch` on that file's `0..0`.

use hbs_catalog::fixtures::std_registry;
use hbs_plan::{PlanInput, SourceFile, build, build_run};
use hbs_schema::DiagnosticData;
use hbs_text::{ByteRange, TextDocument};

use super::support::{Declarations, at, binding_of, named, written};

#[test]
fn a_role_two_files_bind_to_other_types_is_role_conflict_on_the_second_file() {
    // Without a profile each `uses` line binds its own type (plan OD-70 (a)).
    let first = written("uses supply main\ntest A\n  main.off\n", 'a');
    let second = written("uses console main\ntest B\n  main.close\n", 'b');
    let registry = std_registry();
    let input = |files| PlanInput {
        files,
        pack_groups: &[],
        registry: &registry,
        dut: None,
        listed: &[],
    };
    let first_files = [first.source()];
    let second_files = [second.source()];
    let plan = build_run(&[input(&first_files), input(&second_files)]);
    assert!(plan.diagnostics().is_empty());
    let foreign = plan.foreign_diagnostics();
    assert_eq!(foreign.len(), 1);
    assert_eq!(foreign[0].0, 1);
    assert_eq!(
        named(&second.document, &[foreign[0].1.clone()]),
        [at(1, "main", "role-conflict")]
    );
    // The first file's binding is the run's, and the finding names that file as a value (S2-C
    // decisions 39 item 2), not in its message alone.
    assert_eq!(plan.roles().len(), 1);
    assert_eq!(plan.roles()[0].type_id.name.as_str(), "supply");
    assert_eq!(
        foreign[0].1.data,
        DiagnosticData::File {
            input: first.digest.clone(),
        }
    );
}

#[test]
fn a_conflict_names_the_file_that_bound_the_role_first_not_the_one_before_it() {
    // Three files: the first binds `link`, the second `main`, the third binds `main` otherwise.
    // The earlier file of the conflict is the second.
    let first = written("uses raw link\ntest A\n  link.send data=hex\"01\"\n", 'a');
    let second = written("uses supply main\ntest B\n  main.off\n", 'b');
    let third = written("uses console main\ntest C\n  main.close\n", 'c');
    let registry = std_registry();
    let input = |files| PlanInput {
        files,
        pack_groups: &[],
        registry: &registry,
        dut: None,
        listed: &[],
    };
    let (one, two, three) = ([first.source()], [second.source()], [third.source()]);
    let plan = build_run(&[input(&one), input(&two), input(&three)]);
    let conflicts: Vec<(u32, DiagnosticData)> = plan
        .foreign_diagnostics()
        .iter()
        .filter(|(_, diagnostic)| diagnostic.kind.0 == "role-conflict")
        .map(|(file, diagnostic)| (*file, diagnostic.data.clone()))
        .collect();
    assert_eq!(
        conflicts,
        [(
            2,
            DiagnosticData::File {
                input: second.digest.clone(),
            }
        )]
    );
}

#[test]
fn the_diagnostics_of_a_later_test_file_are_of_that_file() {
    let first = written("uses supply main\ntest A\n  main.off\n", 'a');
    let second = written("uses supply main\ntest B\n  main.blink\n", 'b');
    let plan = Declarations::ecu_a().build_run(&[&[first.source()], &[second.source()]]);
    assert!(plan.diagnostics().is_empty());
    let foreign = plan.foreign_diagnostics();
    assert_eq!(foreign.len(), 1);
    assert_eq!(
        (
            foreign[0].0,
            named(&second.document, &[foreign[0].1.clone()])
        ),
        (1, vec![at(3, "blink", "unresolved")])
    );
    assert!(plan.into_runnable().is_err());
}

#[test]
fn a_script_that_is_not_of_its_document_is_source_mismatch_and_binds_nothing() {
    let file = written("uses supply main\ntest A\n  main.off\n", 'a');
    // A document of one line: the script's later lines are not of it.
    let other = TextDocument::parse(b"# one line\n").unwrap_or_else(|error| panic!("{error:?}"));
    let digest = hbs_schema::fixtures::digest('a');
    let registry = std_registry();
    let profile = hbs_bench::fixtures::dut_ecu_a();
    let plan = build(&PlanInput {
        files: &[SourceFile::new(&other, &file.script, &digest)],
        pack_groups: &[],
        registry: &registry,
        dut: Some(hbs_plan::DutInput {
            profile: &profile,
            procedures: None,
        }),
        listed: &[],
    });
    let found: Vec<(&str, ByteRange)> = plan
        .diagnostics()
        .iter()
        .map(|diagnostic| (diagnostic.kind.0, diagnostic.range))
        .collect();
    assert_eq!(found, [("source-mismatch", ByteRange { start: 0, end: 0 })]);
    assert!(plan.roles().is_empty() && plan.tests().is_empty());
    assert!(plan.into_runnable().is_err());
    // With its own document the same script binds.
    let plan = Declarations::ecu_a().build(&[file.source()], &[]);
    assert!(binding_of(&plan, &file.document).is_empty());
}
