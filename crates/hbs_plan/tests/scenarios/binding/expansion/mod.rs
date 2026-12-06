//! Files, names and calls (annex A 4.6 item 2; description document, sections 3.2 and 4.10
//! items 1 to 3): the expansion map of `boot` and `s3_cycle`, two calls of one group, the
//! findings of recursion, imports, duplicate groups, depth and size, `step` in `step`, and the
//! findings of expanded lines in their group's file.

use hbs_bench::fixtures::{dut_ecu_a, dut_ecu_b};
use hbs_plan::{
    CallOrigin, DutInput, ImportTarget, Listed, PlanInput, PlanNode, PlanNodeKind, SourceFile,
    build,
};
use hbs_schema::{DiagnosticData, ScopeSeg};
use hbs_script::NodeKind;
use hbs_script::fixtures::{
    digest_boot, digest_power, digest_s3_cycle, document_boot, document_power, document_s3_cycle,
};

use super::support::{
    Declarations, FileOf, at, binding_of, every_node, line_of, named, plan_nodes, spin_up_id,
    written,
};

/// The `import` lines of a written file resolved to `targets`, in line order.
fn importing<'f>(file: &'f FileOf, targets: Vec<ImportTarget>) -> SourceFile<'f> {
    let mut source = file.source();
    let lines = file
        .script
        .nodes
        .iter()
        .filter(|node| matches!(node.kind, NodeKind::Import(_)))
        .map(|node| node.line);
    source.imports = lines.zip(targets).collect();
    source
}

/// The calls of a node list and every node each expands, with the call's own path.
fn calls(nodes: &[&PlanNode]) -> Vec<(Vec<ScopeSeg>, Vec<PlanNode>)> {
    nodes
        .iter()
        .filter_map(|node| match &node.kind {
            PlanNodeKind::Call(call) => Some((
                node.step.path.clone(),
                every_node(&call.nodes).into_iter().cloned().collect(),
            )),
            _ => None,
        })
        .collect()
}

#[test]
fn every_expanded_line_of_boot_and_s3_cycle_names_its_group_line_and_its_call_site() {
    let ecu_a = Declarations::ecu_a_with_b();
    let boot = FileOf::parsed(document_boot(), digest_boot());
    let power = FileOf::parsed(document_power(), digest_power());
    let cycle = FileOf::parsed(document_s3_cycle(), digest_s3_cycle());
    let boot_plan = ecu_a.build(&[boot.importing(1), power.source()], &[]);
    let cycle_plan = ecu_a.build(&[cycle.source()], &[]);
    let documents = [
        (&boot_plan, vec![&boot, &power]),
        (&cycle_plan, vec![&cycle]),
    ];
    for (plan, files) in documents {
        let found = calls(&plan_nodes(plan));
        assert_eq!(found.len(), 1);
        for (call_path, expanded) in found {
            assert!(matches!(call_path.last(), Some(ScopeSeg::Call(_))));
            assert!(!expanded.is_empty());
            for node in expanded {
                // The step reference names the group file's line and the call site's path.
                assert_eq!(node.step.path, call_path);
                let file = files[node.source.file as usize];
                assert_eq!(node.step.input, file.digest);
                let line = file.document.line(node.source.line).map(|line| line.number);
                assert_eq!(line, Some(node.step.line as usize));
            }
        }
    }
    // `boot`: the file setup's call on line 8 expands lines 6 to 8 of `power.hbt` (file 1).
    let setup = &boot_plan.scopes()[0].setup;
    let PlanNodeKind::Call(call) = &setup[0].kind else {
        panic!("the file setup starts with the call");
    };
    assert_eq!(
        setup[0].step.path,
        [ScopeSeg::File, ScopeSeg::Setup, ScopeSeg::Call(8)]
    );
    assert_eq!(call.origin, CallOrigin::File { file: 1 });
    let lines: Vec<(u32, u32)> = call
        .nodes
        .iter()
        .map(|node| (node.source.file, node.step.line))
        .collect();
    assert_eq!(lines, [(1, 6), (1, 7), (1, 8)]);
    // `s3_cycle`: the call of line 24 in the step of the loop; its window counts from the end
    // of the call, at the path of the call line without the call.
    let cycle_calls: Vec<&PlanNode> = plan_nodes(&cycle_plan)
        .into_iter()
        .filter(|node| matches!(node.kind, PlanNodeKind::Call(_)))
        .collect();
    let PlanNodeKind::Call(cycle_call) = &cycle_calls[0].kind else {
        panic!("a call");
    };
    let step_path = vec![ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Step(1)];
    assert_eq!(
        cycle_calls[0].step.path,
        [step_path.clone(), vec![ScopeSeg::Call(24)]].concat()
    );
    assert_eq!(cycle_call.windows[0].step.path, step_path);
}

#[test]
fn two_calls_of_one_group_in_one_test_give_distinct_step_references() {
    let text = "uses supply main\ngroup cycle\n  param psu supply\n  psu.off\n  psu.on\ntest Twice\n  call cycle psu=main\n  call cycle psu=main\n";
    let file = written(text, 'a');
    let plan = Declarations::ecu_a().build(&[file.source()], &[]);
    // S2-N9b: the group's `psu.on` energizes `main` with no setting before it and leaves the
    // pair held at the end of the test (4.13.1); a group expanded twice says each finding of
    // its lines once (4.10 item 13).
    assert_eq!(
        binding_of(&plan, &file.document),
        [
            at(5, "psu.on", "energize-unset"),
            at(5, "psu.on", "left-held")
        ]
    );
    let found = calls(&plan_nodes(&plan));
    let steps: Vec<Vec<_>> = found
        .iter()
        .map(|(_, expanded)| expanded.iter().map(|node| node.step.clone()).collect())
        .collect();
    assert_eq!(steps.len(), 2);
    for (first, second) in steps[0].iter().zip(&steps[1]) {
        // The same line of the group, at two call sites.
        assert_eq!((&first.input, first.line), (&second.input, second.line));
        assert_ne!(first, second);
    }
    assert_eq!(
        steps[0][0].path,
        [ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Call(7)]
    );
    assert_eq!(
        steps[1][0].path,
        [ScopeSeg::File, ScopeSeg::Test(1), ScopeSeg::Call(8)]
    );
}

#[test]
fn a_group_that_calls_itself_is_group_recursion_and_its_calls_have_errors() {
    let text = "uses supply main\ngroup a\n  call b\ngroup b\n  call a\ntest T\n  call a\n";
    let file = written(text, 'a');
    let plan = Declarations::ecu_a().build(&[file.source()], &[]);
    assert_eq!(
        binding_of(&plan, &file.document),
        [
            at(3, "call b", "call-has-errors"),
            at(5, "a", "group-recursion"),
            at(7, "call a", "call-has-errors"),
        ]
    );
    assert!(plan.into_runnable().is_err());
}

#[test]
fn files_that_import_each_other_are_import_cycle_on_each_line_of_the_cycle() {
    let root = written(
        "import 'a.hbt'\nuses supply main\ntest T\n  call ping psu=main\n",
        'e',
    );
    let other = written(
        "import 'root.hbt'\ngroup ping\n  param psu supply\n  psu.off\n",
        'a',
    );
    let files = [
        importing(&root, vec![ImportTarget::File(1)]),
        importing(&other, vec![ImportTarget::File(0)]),
    ];
    let plan = Declarations::ecu_a().build(&files, &[]);
    assert_eq!(
        binding_of(&plan, &root.document),
        [at(1, "'a.hbt'", "import-cycle")]
    );
    let foreign: Vec<_> = plan
        .foreign_diagnostics()
        .iter()
        .map(|(file, diagnostic)| (*file, diagnostic.clone()))
        .collect();
    assert_eq!(foreign.len(), 1);
    assert_eq!(foreign[0].0, 1);
    assert_eq!(
        named(&other.document, &[foreign[0].1.clone()]),
        [at(1, "'root.hbt'", "import-cycle")]
    );
    // The import still brings its group: the call expands.
    assert!(matches!(
        plan.tests()[0].body[0].kind,
        PlanNodeKind::Call(_)
    ));
    assert!(plan.into_runnable().is_err());
}

#[test]
fn a_group_name_two_visible_groups_share_is_group_duplicate_on_the_import_line() {
    let root = written(
        "import 'a.hbt'\nuses supply main\ngroup ping\n  param psu supply\n  psu.off\ntest T\n  call ping psu=main\n",
        'e',
    );
    let other = written("group ping\n  param psu supply\n  psu.on\n", 'a');
    let files = [
        importing(&root, vec![ImportTarget::File(1)]),
        other.source(),
    ];
    let plan = Declarations::ecu_a().build(&files, &[]);
    // The call of the shared name has no node: the import line's finding stands for it.
    assert_eq!(
        binding_of(&plan, &root.document),
        [at(1, "'a.hbt'", "group-duplicate")]
    );
    assert!(plan.tests()[0].body.is_empty());
}

#[test]
fn every_answer_of_an_import_line_has_its_kind() {
    let root = written(
        "import 'missing.hbt'\nimport 'binary.hbt'\nimport 'Case.hbt'\nimport 'C:/abs.hbt'\nimport 'locked.hbt'\nimport 'given.hbt'\nuses supply main\ntest T\n  main.off\n",
        'e',
    );
    // The sixth line is given no answer.
    let targets = vec![
        ImportTarget::Missing,
        ImportTarget::NotText,
        ImportTarget::CaseMismatch {
            on_disk: "case.hbt".to_owned(),
        },
        ImportTarget::PathForm {
            text: "C:/abs.hbt".to_owned(),
        },
        ImportTarget::Unreadable {
            detail: "denied".to_owned(),
        },
    ];
    let plan = Declarations::ecu_a().build(&[importing(&root, targets)], &[]);
    // The reader's words are raw text in both languages, behind the one marker (UXR-L1).
    let unreadable = plan
        .diagnostics()
        .iter()
        .find(|found| found.kind.0 == "import-unreadable")
        .unwrap();
    assert_eq!(
        unreadable.message_in(hbs_schema::language::Language::Korean),
        "들여올 파일을 읽지 못했다: locked.hbt: 원문: denied"
    );
    assert!(
        unreadable
            .message_in(hbs_schema::language::Language::English)
            .ends_with(": locked.hbt: Raw text: denied"),
        "{}",
        unreadable.message_in(hbs_schema::language::Language::English)
    );
    assert_eq!(
        binding_of(&plan, &root.document),
        [
            at(1, "'missing.hbt'", "import-missing"),
            at(2, "'binary.hbt'", "import-missing"),
            at(3, "'Case.hbt'", "import-case"),
            at(4, "'C:/abs.hbt'", "import-path"),
            at(5, "'locked.hbt'", "import-unreadable"),
            at(6, "'given.hbt'", "import-missing"),
        ]
    );
}

/// A file of `count` groups, each calling the next, the last switching `psu` on, and a test
/// that calls the first.
fn chain(count: usize) -> String {
    let mut text = String::from("uses supply main\n");
    for k in 1..=count {
        text.push_str(&format!("group g{k}\n  param psu supply\n"));
        if k < count {
            text.push_str(&format!("  call g{} psu=psu\n", k + 1));
        } else {
            text.push_str("  psu.off\n");
        }
    }
    text.push_str("test T\n  call g1 psu=main\n");
    text
}

#[test]
fn calls_nest_to_max_call_depth_and_no_deeper() {
    assert_eq!(hbs_catalog::MAX_CALL_DEPTH, 8);
    let deepest = written(&chain(8), 'a');
    let plan = Declarations::ecu_a().build(&[deepest.source()], &[]);
    assert!(plan.diagnostics().is_empty(), "{:?}", plan.diagnostics());
    let too_deep = written(&chain(9), 'b');
    let plan = Declarations::ecu_a().build(&[too_deep.source()], &[]);
    let found = binding_of(&plan, &too_deep.document);
    // The eighth group's call of the ninth is refused; every call above it has errors.
    let limit: Vec<_> = found
        .iter()
        .filter(|(_, _, kind)| kind == "expansion-limit")
        .collect();
    assert_eq!(limit, [&at(25, "call g9 psu=psu", "expansion-limit")]);
    let with_errors = found
        .iter()
        .filter(|(_, _, kind)| kind == "call-has-errors")
        .count();
    assert_eq!(with_errors, 8);
}

/// `inside` nested `repeat 1` lines in a group and `outside` in the test around its call.
fn loops(outside: usize, inside: usize) -> String {
    let mut text = String::from("uses supply main\ngroup deep\n  param psu supply\n");
    for depth in 0..inside {
        text.push_str(&format!("{}repeat 1\n", "  ".repeat(depth + 1)));
    }
    text.push_str(&format!("{}psu.off\n", "  ".repeat(inside + 1)));
    text.push_str("test T\n");
    for depth in 0..outside {
        text.push_str(&format!("{}repeat 1\n", "  ".repeat(depth + 1)));
    }
    text.push_str(&format!("{}call deep psu=main\n", "  ".repeat(outside + 1)));
    text
}

#[test]
fn loops_nest_to_max_loop_depth_counted_across_calls() {
    // S2-C decisions 31 item 9: the depth of the expanded plan, so that the deepest plan is 18
    // scopes (file, test, step, 8 calls, 8 loops) and the record's 64 hold it.
    assert_eq!(hbs_plan::MAX_LOOP_DEPTH, 8);
    let deepest = written(&loops(4, 4), 'a');
    let plan = Declarations::ecu_a().build(&[deepest.source()], &[]);
    assert!(plan.diagnostics().is_empty(), "{:?}", plan.diagnostics());
    let too_deep = written(&loops(4, 5), 'b');
    let plan = Declarations::ecu_a().build(&[too_deep.source()], &[]);
    let found = binding_of(&plan, &too_deep.document);
    let repeat_limit: Vec<usize> = found
        .iter()
        .filter(|(_, _, kind)| kind == "repeat-limit")
        .map(|(line, _, _)| *line)
        .collect();
    // The fifth `repeat` of the group (line 8) is the ninth loop of the expanded plan.
    assert_eq!(repeat_limit, [8]);
    assert!(found.contains(&at(15, "call deep psu=main", "call-has-errors")));
    // In one file the same depth is nine loops of the test's own lines.
    let mut text = String::from("uses supply main\ntest T\n");
    for depth in 0..9 {
        text.push_str(&format!("{}repeat 1\n", "  ".repeat(depth + 1)));
    }
    text.push_str(&format!("{}main.off\n", "  ".repeat(10)));
    let flat = written(&text, 'c');
    let plan = Declarations::ecu_a().build(&[flat.source()], &[]);
    let found = binding_of(&plan, &flat.document);
    assert_eq!(found.len(), 1);
    assert_eq!((found[0].0, found[0].2.as_str()), (11, "repeat-limit"));
}

#[test]
fn a_group_holding_a_step_called_inside_a_step_is_step_in_step() {
    let text = "uses supply main\ngroup stepped\n  param psu supply\n  step Inner\n    psu.off\ntest T\n  step Outer\n    call stepped psu=main\n  call stepped psu=main\n";
    let file = written(text, 'a');
    let plan = Declarations::ecu_a().build(&[file.source()], &[]);
    assert_eq!(
        binding_of(&plan, &file.document),
        [at(8, "call stepped psu=main", "step-in-step")]
    );
    // Outside a step the group's step is numbered in the group's file, under the call.
    let body = &plan.tests()[0].body;
    let PlanNodeKind::Call(call) = &body[1].kind else {
        panic!("the second line is the call");
    };
    assert_eq!(
        call.nodes[0].step.path,
        [
            ScopeSeg::File,
            ScopeSeg::Test(1),
            ScopeSeg::Call(9),
            ScopeSeg::Step(1)
        ]
    );
}

#[test]
fn a_finding_of_an_expanded_line_is_its_group_files_once_and_the_calls_have_errors() {
    let root = written(
        "import 'a.hbt'\nuses supply main\ntest T\n  call high psu=main\n  call high psu=main\n",
        'e',
    );
    let other = written(
        "group high\n  param psu supply\n  psu.set voltage=20V limit=2A\n",
        'a',
    );
    let files = [
        importing(&root, vec![ImportTarget::File(1)]),
        other.source(),
    ];
    let plan = Declarations::ecu_a().build(&files, &[]);
    assert_eq!(
        binding_of(&plan, &root.document),
        [
            at(4, "call high psu=main", "call-has-errors"),
            at(5, "call high psu=main", "call-has-errors"),
        ]
    );
    // The limit of the group's line, said once for both calls, in the group's file.
    let foreign = plan.foreign_diagnostics();
    assert_eq!(foreign.len(), 1);
    assert_eq!(foreign[0].0, 1);
    assert_eq!(
        named(&other.document, &[foreign[0].1.clone()]),
        [at(3, "20V", "limit-exceeded")]
    );
    // A limit finding keeps the line: both calls expand the `set`.
    for node in &plan.tests()[0].body {
        let PlanNodeKind::Call(call) = &node.kind else {
            panic!("a call");
        };
        assert_eq!(call.nodes.len(), 1);
    }
}

#[test]
fn a_procedure_is_called_in_the_profiles_file_and_every_listed_profile_must_have_it() {
    let root = written(
        "uses supply main\ntest T\n  duts ecu_a ecu_b\n  call dut.reset psu=main\n",
        'e',
    );
    let procedures = written("group reset\n  param psu supply\n  psu.off\n", 'd');
    let declarations = Declarations::ecu_a_with_b();
    let ecu_b = dut_ecu_b();
    let listed = [Listed::Profile(DutInput {
        profile: &ecu_b,
        procedures: None,
    })];
    let run = dut_ecu_a();
    let plan = build(&PlanInput {
        files: &[root.source(), procedures.source()],
        pack_groups: &[],
        registry: &declarations.registry,
        dut: Some(DutInput {
            profile: &run,
            procedures: Some(1),
        }),
        listed: &listed,
    });
    let found = plan.diagnostics();
    assert_eq!(
        named(&root.document, found),
        [at(4, "dut.reset", "unresolved")]
    );
    assert_eq!(
        found[0].data,
        DiagnosticData::Profile {
            profile: ecu_b.name.clone(),
            limit: None
        }
    );
    let PlanNodeKind::Call(call) = &plan.tests()[0].body[0].kind else {
        panic!("the call binds to the run's procedures");
    };
    assert_eq!(call.origin, CallOrigin::Procedure { file: 1 });
    // Profiles without a procedure file: the name is unresolved for the listed one (with its
    // name) and for the run's.
    let plan = declarations.build(&[root.source()], &[]);
    assert_eq!(
        binding_of(&plan, &root.document),
        [
            at(4, "dut.reset", "unresolved"),
            at(4, "dut.reset", "unresolved")
        ]
    );
}

#[test]
fn a_pack_group_whose_command_file_is_not_given_is_unresolved() {
    let fan = written(
        "uses demo.fan cooler\ntest T\n  call demo.spin_up fan=cooler speed=1200rpm\n",
        'f',
    );
    let demo = Declarations::demo();
    let plan = demo.build(&[fan.source()], &[]);
    assert_eq!(
        binding_of(&plan, &fan.document),
        [at(3, "demo.spin_up", "unresolved")]
    );
    // With the file, it expands; the speed is held against the group's declared range.
    let spin_up = written(
        "group spin_up\n  param fan demo.fan\n  param speed demo.rotation in 0 rpm .. 5000 rpm = 1000 rpm\n  fan.set_speed speed=$speed\n  fan.start\n",
        '5',
    );
    let fast = written(
        "uses demo.fan cooler\ntest T\n  call demo.spin_up fan=cooler speed=6000rpm\n  call demo.spin_up fan=cooler\n",
        '9',
    );
    let plan = demo.build(&[fast.source(), spin_up.source()], &[(spin_up_id(), 1)]);
    let found = binding_of(&plan, &fast.document);
    // The value is outside the declared range (the call stays), and above the profile's limit
    // in the group's line, so the call has errors.
    assert_eq!(
        found,
        [
            at(
                3,
                "call demo.spin_up fan=cooler speed=6000rpm",
                "call-has-errors"
            ),
            at(3, "6000rpm", "range-exceeded"),
        ]
    );
    assert_eq!(
        named(
            &spin_up.document,
            &[plan.foreign_diagnostics()[0].1.clone()]
        ),
        [at(4, "$speed", "limit-exceeded")]
    );
    // The default of the group (`= 1000 rpm`) is written in the group file: a literal.
    let PlanNodeKind::Call(call) = &plan.tests()[0].body[1].kind else {
        panic!("the second call binds");
    };
    let speed = call.args.iter().find(|(name, _)| name.as_str() == "speed");
    assert!(matches!(speed, Some((_, hbs_plan::PlanValue::Literal(_)))));
    assert_eq!(
        line_of(&fast.document, plan.tests()[0].body[1].source.range),
        4
    );
}
