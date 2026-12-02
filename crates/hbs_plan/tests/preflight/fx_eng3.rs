//! Package FX-ENG3 (FR judgment 96): preflight of a code command declared `host_only` on a
//! simulated target (judgment D-8, FR-FNA-16) and of the names a simulation model gives the
//! twins (FX-MRG request 2). Each test names the old answer it catches.

use hbs_bench::fixtures::dut_ecu_a;
use hbs_bench::{Rule, RuleEffect, SimModel};
use hbs_catalog::fixtures::{parts_two_dimensions, std_registry};
use hbs_catalog::{
    CodeDeclaration, CodeOutput, ManifestPart, PackPart, PackPlace, PackState, PinFit, Registry,
    RegistryParts,
};
use hbs_plan::{
    Preflight, PreflightInput, PreflightKind, PreflightTarget, RunnablePlan, Selection,
    model_name_refusals, preflight,
};
use hbs_schema::fixtures::{decimal, digest, name, type_name, unit};
use hbs_schema::{EffectClass, Nanos, Origin, Quantity, Spanned, UnitTable};
use hbs_script::CompareOp;
use hbs_script::fixtures::{compare, condition, word};
use hbs_text::ByteRange;

use super::{Planned, simulated};

/// A pack `acme` (enabled) with the code command `acme.speed@1`, which reads `fan.speed` of a
/// role of `alpha.fan` and gives `value` in rpm, `host_only` as given; beside it the pack
/// `alpha` of `alpha.fan@1`.
fn code_registry(host_only: bool) -> Registry {
    let token = |text: &str| Spanned {
        value: text.to_owned(),
        range: ByteRange {
            start: 0,
            end: text.len(),
        },
    };
    let pack = PackPart {
        place: PackPlace::Project,
        folder: "acme".to_owned(),
        manifest: Some(ManifestPart {
            csv_map: None,
            id: type_name("acme"),
            version: "0.1.0".to_owned(),
            license: "MIT".to_owned(),
            has_program_driver: false,
            code_commands: vec![CodeDeclaration {
                id: token("acme.speed@1"),
                roles: vec![(name("fan"), type_name("alpha.fan"))],
                params: Vec::new(),
                outputs: vec![CodeOutput {
                    name: name("value"),
                    kind: Some(hbs_catalog::CodeOutputKind::Unit("rpm".into())),
                    origin: Origin::Measured,
                    class: token("level"),
                }],
                effects: vec![EffectClass::Observe],
                host_only,
                source: "independent test declaration".into(),
            }],
            drivers: Vec::new(),
        }),
        state: PackState::Enabled,
        digest: Some(digest('d')),
        pin: PinFit::NotPinned,
        types: Vec::new(),
        groups: Vec::new(),
        problems: Vec::new(),
    };
    let Some(alpha) = parts_two_dimensions().packs.into_iter().next() else {
        panic!("the fixture has the pack alpha");
    };
    Registry::build(
        RegistryParts {
            packs: vec![alpha, pack],
            vendor: Vec::new(),
            type_pins: Vec::new(),
            unmatched_pins: Vec::new(),
            not_read: Vec::new(),
            problems: Vec::new(),
        },
        UnitTable::product(),
    )
}

const CODE: &str =
    "uses alpha.fan fan\ntest Code\n  expect call acme.speed fan=fan in 1100 rpm .. 1300 rpm\n";

/// `preflight` of `runnable` on `target`, with no image fact and no selection.
fn on(
    runnable: &RunnablePlan,
    registry: &Registry,
    profile: &hbs_bench::DutProfile,
    target: PreflightTarget<'_>,
) -> Preflight {
    let selection = Selection::default();
    preflight(
        runnable,
        &PreflightInput {
            target,
            registry,
            dut: profile,
            images: &[],
            selection: &selection,
        },
    )
}

/// FR-FNA-16, judgment D-8 (design 5: a code command runs in a simulated session only when it
/// declares `sim = "host_only"`): on a simulated target a `host_only` code command the host
/// admitted (`SimulatedCommands`) is not refused; one it did not admit is `code-host-unavailable`
/// on its line, as on a bench, and so on the target without code commands (`Simulated`). A code
/// command without `host_only` stays `cannot-simulate` on its line whatever the host admitted.
/// Catches: the old answer, `cannot-simulate` for every code command on a simulated target, and
/// a `host_only` command let through that no host admitted.
#[test]
fn a_host_only_code_command_runs_on_a_simulated_target_the_host_admitted_it_to() {
    let profile = {
        let mut profile = dut_ecu_a();
        profile.roles.push(hbs_bench::fixtures::role(
            name("fan"),
            type_name("alpha.fan"),
            Vec::new(),
        ));
        profile
    };
    let id = |registry: &Registry| match registry.command(&type_name("acme.speed")) {
        hbs_catalog::CommandLookup::Found(def) => def.id.clone(),
        other => panic!("the registry has acme.speed: {other:?}"),
    };
    let line = Some("expect call acme.speed fan=fan in 1100 rpm .. 1300 rpm".to_owned());

    let registry = code_registry(true);
    let admitted = [id(&registry)];
    let planned = Planned::with_registry(CODE, &profile, &registry);
    let runnable = planned.runnable();
    let answer = on(
        &runnable,
        &registry,
        &profile,
        PreflightTarget::SimulatedCommands {
            model: None,
            admitted: &admitted,
        },
    );
    assert!(answer.refusals.is_empty(), "{:?}", answer.refusals);
    for target in [
        PreflightTarget::SimulatedCommands {
            model: None,
            admitted: &[],
        },
        PreflightTarget::Simulated { model: None },
    ] {
        let answer = on(&runnable, &registry, &profile, target);
        assert_eq!(
            planned.said(&answer.refusals),
            [(
                PreflightKind::CodeHostUnavailable,
                "acme.speed@1",
                line.clone()
            )]
        );
    }

    let registry = code_registry(false);
    let admitted = [id(&registry)];
    let planned = Planned::with_registry(CODE, &profile, &registry);
    let runnable = planned.runnable();
    for target in [
        PreflightTarget::SimulatedCommands {
            model: None,
            admitted: &admitted,
        },
        PreflightTarget::Simulated { model: None },
    ] {
        let answer = on(&runnable, &registry, &profile, target);
        assert_eq!(
            planned.said(&answer.refusals),
            [(PreflightKind::CannotSimulate, "acme.speed@1", line.clone())]
        );
    }
    assert_eq!(
        PreflightKind::ModelNameUnknown.as_str(),
        "model-name-unknown"
    );
}

/// `<role>.<reading>[.<field>] == <word>`.
fn is(left: &[&str], value: &str) -> hbs_script::Condition {
    condition(
        &format!("{} == {value}", left.join(".")),
        left,
        compare(CompareOp::Eq, word(value)),
    )
}

fn text(value: &str) -> Spanned<String> {
    Spanned {
        value: value.to_owned(),
        range: ByteRange {
            start: 0,
            end: value.len(),
        },
    }
}

/// FX-MRG request 2: preflight holds the names a simulation model gives the twins against the
/// twin of each role's type, as the world does when it is built: a state variable of a start
/// state, the reading and the field of a rule's condition, the input of a draw, the table of a
/// `put`. Each name the twin does not have there is `model-name-unknown` with `role.name`,
/// once, in the model's order; `model_name_refusals` gives the same answer without a plan. A
/// model whose names the twins have is not refused, and an input named as a start state's
/// variable is no state variable. Before, nothing looked at them: the check was clean and the
/// simulator refused to serve (FX-MRG). Catches: a name not held against the twin, a name of
/// another place taken (an input as a state variable), a refusal given twice, a role the profile
/// does not have looked up (that is `model-role-unknown`).
#[test]
fn a_model_name_the_twin_does_not_have_is_refused_with_role_and_name() {
    let profile = dut_ecu_a();
    let registry = std_registry();
    let draw = |input: &str| RuleEffect::Draw {
        role: name("main"),
        input: name(input),
        value: Quantity {
            value: decimal(250, 0),
            unit: unit("mA"),
        },
    };
    let put = |table: &str| RuleEffect::Put {
        role: name("probe"),
        table: name(table),
        key: text("0x1FFF0000"),
        value: text("1"),
    };
    let model = SimModel {
        initial: vec![hbs_bench::InitialState {
            role: name("main"),
            values: vec![
                (name("output"), hbs_schema::Value::Word(name("off"))),
                (name("current"), hbs_schema::Value::Word(name("off"))),
                (name("powr"), hbs_schema::Value::Word(name("on"))),
            ],
        }],
        rules: vec![
            Rule {
                when: vec![
                    is(&["main", "output"], "on"),
                    is(&["main", "outptu"], "on"),
                    is(&["main", "output", "level"], "on"),
                    is(&["nope", "output"], "on"),
                    is(&["uart", "line"], "on"),
                ],
                after: Nanos(0),
                effects: vec![
                    draw("current"),
                    draw("curent"),
                    put("memory"),
                    put("memroy"),
                ],
            },
            Rule {
                when: Vec::new(),
                after: Nanos(0),
                effects: vec![draw("curent")],
            },
        ],
    };
    let expected = [
        "main.current",
        "main.powr",
        "main.outptu",
        "main.level",
        "main.curent",
        "probe.memroy",
    ];
    let refusals = model_name_refusals(&profile, &registry, &model);
    assert_eq!(
        refusals
            .iter()
            .map(|refusal| (refusal.kind, refusal.subject.as_str(), refusal.source))
            .collect::<Vec<_>>(),
        expected
            .iter()
            .map(|subject| (PreflightKind::ModelNameUnknown, *subject, None))
            .collect::<Vec<_>>()
    );
    let planned = Planned::of("uses supply main\ntest T\n  main.off\n", &profile);
    let answer = simulated(&planned.runnable(), &registry, &profile, Some(&model), &[]);
    let names: Vec<_> = answer
        .refusals
        .iter()
        .filter(|refusal| refusal.kind == PreflightKind::ModelNameUnknown)
        .cloned()
        .collect();
    assert_eq!(names, refusals);
    assert!(
        answer
            .refusals
            .iter()
            .any(|refusal| refusal.kind == PreflightKind::ModelRoleUnknown
                && refusal.subject == "nope"),
        "{:?}",
        answer.refusals
    );

    let fine = SimModel {
        initial: vec![hbs_bench::InitialState {
            role: name("main"),
            values: vec![(name("output"), hbs_schema::Value::Word(name("off")))],
        }],
        rules: vec![Rule {
            when: vec![is(&["main", "output"], "on")],
            after: Nanos(0),
            effects: vec![draw("current"), put("memory")],
        }],
    };
    assert!(model_name_refusals(&profile, &registry, &fine).is_empty());
    assert!(model_name_refusals(&profile, &registry, &hbs_bench::fixtures::sim_ecu_a()).is_empty());
}

/// FX-ENG3 request 5 (judgment 2 widened to preflight): the line checks look only at the parts
/// the run applies, the tests the selection chose that are not skipped and their files' setup
/// and teardown, as the engine's fit does. A code command the host did not admit, in a test the
/// selection leaves out, refuses nothing; chosen, it is `code-host-unavailable` on its line.
/// Catches: preflight looking at every line of the plan (`code-host-unavailable` for the test
/// left out), and one that drops the chosen test's line.
#[test]
fn a_line_of_a_test_the_selection_left_out_refuses_nothing() {
    let profile = {
        let mut profile = dut_ecu_a();
        profile.roles.push(hbs_bench::fixtures::role(
            name("fan"),
            type_name("alpha.fan"),
            Vec::new(),
        ));
        profile
    };
    let registry = code_registry(true);
    let planned = Planned::with_registry(
        "uses alpha.fan fan\ntest Pause\n  wait 1 ms\ntest Code\n  expect call acme.speed fan=fan in 1100 rpm .. 1300 rpm\n",
        &profile,
        &registry,
    );
    let runnable = planned.runnable();
    let with = |tests: &[&str]| {
        let selection = Selection {
            tests: tests.iter().map(|test| (*test).to_owned()).collect(),
            tags: Vec::new(),
        };
        preflight(
            &runnable,
            &PreflightInput {
                target: PreflightTarget::Simulated { model: None },
                registry: &registry,
                dut: &profile,
                images: &[],
                selection: &selection,
            },
        )
    };
    let left_out = with(&["Pause"]);
    assert!(left_out.refusals.is_empty(), "{:?}", left_out.refusals);
    assert_eq!(left_out.selected, [0]);
    let line = Some("expect call acme.speed fan=fan in 1100 rpm .. 1300 rpm".to_owned());
    for tests in [&["Code"][..], &[]] {
        let chosen = with(tests);
        assert_eq!(
            planned.said(&chosen.refusals),
            [(
                PreflightKind::CodeHostUnavailable,
                "acme.speed@1",
                line.clone()
            )],
            "{tests:?}"
        );
    }
}
