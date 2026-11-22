//! The million-cycle loop of `hbs_plan::fixtures` (description document 18.8, row C1) against
//! the binding of its text: the hand plan is what `build` gives the text with the std pack and
//! `ecu_a`, it runs, and its loop is one node with the count, the body once (RS-9).

use hbs_bench::fixtures::dut_ecu_a;
use hbs_catalog::fixtures::std_registry;
use hbs_plan::fixtures::{
    TEXT_MANY_CYCLES, digest_many_cycles, document_many_cycles, plan_many_cycles,
    runnable_many_cycles,
};
use hbs_plan::{DutInput, MAX_REPEAT, PlanInput, PlanNodeKind, PlanValue, SourceFile, build};
use hbs_schema::Value;

#[test]
fn the_big_loop_is_what_the_binding_gives_its_text() {
    let document = document_many_cycles();
    let script = hbs_script::parse(&document);
    assert_eq!(script.diagnostics, []);
    let digest = digest_many_cycles();
    let registry = std_registry();
    let profile = dut_ecu_a();
    let files = [SourceFile::new(&document, &script, &digest)];
    let plan = build(&PlanInput {
        files: &files,
        pack_groups: &[],
        registry: &registry,
        dut: Some(DutInput {
            profile: &profile,
            procedures: None,
        }),
        listed: &[],
    });
    assert_eq!(plan, plan_many_cycles());
    assert_eq!(plan.diagnostics(), []);
    let Ok(runnable) = plan.into_runnable() else {
        panic!("the big loop runs");
    };
    assert_eq!(runnable, runnable_many_cycles());
}

/// The loop is one node: the count is the highest the plan takes, and the body is there once.
#[test]
fn the_loop_is_one_node_with_its_count() {
    let plan = plan_many_cycles();
    let body = &plan.tests()[0].body;
    assert_eq!(body.len(), 2);
    let PlanNodeKind::Repeat { count, nodes } = &body[1].kind else {
        panic!("the second line is the repeat");
    };
    assert_eq!(
        *count,
        PlanValue::Literal(Value::Int(i128::from(MAX_REPEAT)))
    );
    assert_eq!(nodes.len(), 3);
}

/// The text is an LF text without a byte order mark, ending with a line feed (TS-8).
#[test]
fn the_text_of_the_big_loop_is_an_lf_text() {
    assert!(!TEXT_MANY_CYCLES.contains('\r'));
    assert!(!TEXT_MANY_CYCLES.starts_with('\u{feff}'));
    assert!(TEXT_MANY_CYCLES.ends_with('\n'));
    assert_eq!(document_many_cycles().lines().len(), 8);
}
