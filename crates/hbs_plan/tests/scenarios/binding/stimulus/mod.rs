//! The flag `stimulus_unconfirmed` (description document, section 3.6; S2-C decisions 39
//! item 1): a `never` in a window under an action stands on an unconfirmed stimulus unless
//! the action's confirming reading rests on no capability group the DUT role does not need.
//! The groups it may rest on are the reading's own and every memberless group of the type
//! (`relay`'s `readback`): the type's ceiling is not enough.

use hbs_bench::DutProfile;
use hbs_bench::fixtures::dut_ecu_a;
use hbs_catalog::fixtures::std_registry;
use hbs_plan::{
    DutInput, ObserveMode, Plan, PlanInput, PlanNode, PlanNodeKind, WindowEntry, build,
};
use hbs_schema::fixtures::name;

use super::support::{Declarations, FileOf, every_node, written};

/// `(line, flag)` of every `never` in a window under an action of the tests' bodies.
fn never_flags(plan: &Plan) -> Vec<(u32, bool)> {
    let mut found = Vec::new();
    for test in plan.tests() {
        for node in every_node(&test.body) {
            let PlanNode {
                kind: PlanNodeKind::Invoke(invoke),
                ..
            } = node
            else {
                continue;
            };
            for window in &invoke.windows {
                for entry in &window.entries {
                    if let WindowEntry::Observer(observer) = entry
                        && observer.mode == ObserveMode::Never
                    {
                        found.push((observer.step.line, observer.stimulus_unconfirmed));
                    }
                }
            }
        }
    }
    found
}

/// `ecu_a` whose role `ign` needs the memberless group `readback`.
fn ecu_a_with_readback() -> DutProfile {
    let mut profile = dut_ecu_a();
    let Some(ign) = profile
        .roles
        .iter_mut()
        .find(|role| role.name.as_str() == "ign")
    else {
        panic!("ecu_a has the role ign");
    };
    ign.needs.push(name("readback"));
    profile
}

/// Three stimuli with a `never` each: `ign.close` (confirmed by `state`, a base reading of a
/// type that declares the memberless group `readback`), `main.on` (confirmed by `output`, a
/// base reading of a type without a memberless group) and `uart.send_line` (confirmed by
/// nothing).
const STIMULI: &str = "uses relay ign\nuses supply main\nuses console uart\ntest T\n  ign.close\n    within 0 s .. 1 s\n      never uart.line contains \"PANIC\"\n  ign.open\n  main.set voltage=12V limit=2A\n  main.on\n    within 0 s .. 1 s\n      never uart.line contains \"PANIC\"\n  main.off\n  uart.send_line text=\"ping\"\n    within 0 s .. 1 s\n      never uart.line contains \"ERR\"\n";

fn stimuli() -> FileOf {
    written(STIMULI, 'a')
}

#[test]
fn a_relay_without_readback_does_not_confirm_its_stimulus() {
    let file = stimuli();
    let plan = Declarations::ecu_a().build(&[file.source()], &[]);
    // `ecu_a`'s `ign` does not need `readback`: `close` is a commanded, unconfirmed stimulus
    // (design 3, design 6.7).
    assert_eq!(never_flags(&plan), [(7, true), (12, false), (16, true)]);
}

#[test]
fn a_relay_whose_role_needs_readback_confirms_its_stimulus() {
    let file = stimuli();
    let declarations = Declarations::example(ecu_a_with_readback(), Vec::new());
    let plan = declarations.build(&[file.source()], &[]);
    assert_eq!(never_flags(&plan), [(7, false), (12, false), (16, true)]);
}

#[test]
fn without_a_profile_no_group_is_guaranteed() {
    // Without a profile `ign` has no safe position and no `PlanRole`, but its lines are bound
    // to the type (description document, 4.10 item 18), so its window and flag are there.
    let file = stimuli();
    let registry = std_registry();
    let plan = build(&PlanInput {
        files: &[file.source()],
        pack_groups: &[],
        registry: &registry,
        dut: None,
        listed: &[],
    });
    assert_eq!(never_flags(&plan), [(7, true), (12, false), (16, true)]);
    // The same file with the profile that needs `readback`.
    let profile = ecu_a_with_readback();
    let with = build(&PlanInput {
        files: &[file.source()],
        pack_groups: &[],
        registry: &registry,
        dut: Some(DutInput {
            profile: &profile,
            procedures: None,
        }),
        listed: &[],
    });
    assert_eq!(never_flags(&with), [(7, false), (12, false), (16, true)]);
}
