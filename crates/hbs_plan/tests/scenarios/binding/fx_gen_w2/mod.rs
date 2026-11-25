//! The plan's part of package FX-GEN-W2 (FX-GEN-W request 3, judgment D-22): the completion and
//! the form of a line read the procedure files of the farther layers of the run's profile
//! (`ProcedureLayers`), as the binding does. Each test names the change it catches.

use hbs_bench::fixtures::dut_ecu_a;
use hbs_catalog::fixtures::std_registry;
use hbs_plan::{
    CallOrigin, CandidateKind, CompletionInput, DutInput, FormAnswer, FormCommand, PlanInput,
    ProcedureLayers, complete, form,
};

use super::support::written;

/// The leaf layer's procedure file: `boot`, and `settle` through its import.
const LEAF: &str = "import 'family.hbt'\ngroup boot\n  param psu supply\n  psu.on\n";
/// The file the leaf's procedure file imports.
const FAMILY: &str = "group settle\n  wait 12 ms\n";
/// The parent layer's procedure file: a `boot` the leaf's stands for, and `purge`.
const PARENT: &str =
    "group boot\n  param psu supply\n  psu.off\ngroup purge\n  param psu supply\n  psu.off\n";

/// The `dut.` candidates after `call dut.` come from every layer's procedure file, nearest
/// first, each with the groups its imports give, each name once: the leaf's `boot`, `settle`
/// from its import, then the parent's `purge` (its `boot` is the leaf's). Without the farther
/// layer the parent's `purge` is not offered. Catches: the candidates of the nearest procedure
/// file alone (no `purge`, the code before FX-GEN-W2), a procedure file's import not read (no
/// `settle`), a name of two layers offered twice.
#[test]
fn the_dut_candidates_are_those_of_every_layer_nearest_first() {
    let root = written("uses supply main\ntest T\n  call dut.", 'a');
    let leaf = written(LEAF, 'b');
    let family = written(FAMILY, 'c');
    let parent = written(PARENT, 'd');
    let files = [
        root.source(),
        leaf.importing(2),
        family.source(),
        parent.source(),
    ];
    let registry = std_registry();
    let run = dut_ecu_a();
    let offset = root.document.as_str().len();
    let dut_labels = |layers: ProcedureLayers<'_>| -> Vec<String> {
        complete(&CompletionInput {
            files: &files,
            file: 0,
            offset,
            pack_groups: &[],
            registry: &registry,
            dut: Some(DutInput {
                profile: &run,
                procedures: Some(1),
            }),
            layers,
        })
        .candidates
        .into_iter()
        .filter(|candidate| candidate.kind == CandidateKind::Group)
        .map(|candidate| candidate.label)
        .collect()
    };
    assert_eq!(
        dut_labels(ProcedureLayers {
            run: &[3],
            listed: &[],
        }),
        ["dut.boot", "dut.settle", "dut.purge"]
    );
    assert_eq!(
        dut_labels(ProcedureLayers::default()),
        ["dut.boot", "dut.settle"]
    );
}

/// The form of `call dut.purge`, whose group only the parent layer's procedure file has, is
/// that group's (its parameter `psu`, the procedure file as its origin) when the form is given
/// the farther layer, and `Unresolved` without it. Catches: a form that binds without
/// `ProcedureLayers` (the call is unresolved although the plan runs it).
#[test]
fn the_form_of_a_call_of_a_farther_layers_group_is_that_group() {
    let root = written("uses supply main\ntest T\n  call dut.purge psu=main\n", 'a');
    let leaf = written("group boot\n  param psu supply\n  psu.on\n", 'b');
    let parent = written(PARENT, 'c');
    let files = [root.source(), leaf.source(), parent.source()];
    let registry = std_registry();
    let run = dut_ecu_a();
    let input = PlanInput {
        files: &files,
        pack_groups: &[],
        registry: &registry,
        dut: Some(DutInput {
            profile: &run,
            procedures: Some(1),
        }),
        listed: &[],
    };
    let line = root.document.lines()[2].id;
    let answer = form(
        &input,
        ProcedureLayers {
            run: &[2],
            listed: &[],
        },
        0,
        line,
    );
    let Ok(FormAnswer::Resolved(resolved)) = answer else {
        panic!("{answer:?}");
    };
    assert!(
        matches!(
            &resolved.command,
            FormCommand::Call { name, origin: CallOrigin::Procedure { file: 2 } }
                if name.as_str() == "dut.purge"
        ),
        "{:?}",
        resolved.command
    );
    assert_eq!(
        resolved
            .fields
            .iter()
            .map(|field| field.name.as_str())
            .collect::<Vec<_>>(),
        ["psu"]
    );
    assert!(matches!(
        form(&input, ProcedureLayers::default(), 0, line),
        Ok(FormAnswer::Unresolved { .. })
    ));
}
