//! Package FX-STD7 (FX-TWIN request 2, judgment 99): preflight holds the `on` of an answer rule
//! (`hbs_bench.md` 5.5) against the profile and the twins, as the world does when it is built
//! (`hbs_sim.md` 6.5): its role (`model-role-unknown`), its verb, a verb of the role's type with
//! a twin entry, and each argument it writes, a parameter of that verb (`model-name-unknown`).
//! Each test names the old answer it catches.

use hbs_bench::fixtures::dut_ecu_a;
use hbs_bench::{Rule, RuleEffect, SimModel};
use hbs_catalog::fixtures::std_registry;
use hbs_plan::{PreflightKind, model_name_refusals, model_refusals};
use hbs_schema::fixtures::name;
use hbs_schema::{Nanos, Spanned};
use hbs_text::ByteRange;

use super::{Planned, simulated};

fn text(value: &str) -> Spanned<String> {
    Spanned {
        value: value.to_owned(),
        range: ByteRange {
            start: 0,
            end: value.len(),
        },
    }
}

/// `on = { role = "<role>", <verb> = { <arg> = "<text>", … } }`.
fn on(role: &str, verb: &str, args: &[(&str, &str)]) -> RuleEffect {
    RuleEffect::On {
        role: name(role),
        verb: name(verb),
        args: args
            .iter()
            .map(|(arg, written)| (name(arg), text(written)))
            .collect(),
    }
}

/// `emit = { role = "uart", line = "<said>" }`.
fn answer(said: &str) -> RuleEffect {
    RuleEffect::Emit {
        role: name("uart"),
        reading: name("line"),
        fields: vec![(None, text(said))],
    }
}

/// An answer rule without conditions, 20 ms after the call.
fn rule(effects: Vec<RuleEffect>) -> Rule {
    Rule {
        when: Vec::new(),
        after: Nanos(20_000_000),
        effects,
    }
}

/// The example profile `ecu_a` (roles `main` supply, `ign` relay, `probe` debugger, `uart`
/// console, `bus` CAN) and the std pack: a model of answer rules, each wrong in one place.
///
/// - `on` of the role `shell`, which the profile does not have: `model-role-unknown: shell` (and
///   nothing about its names: there is no twin to look them up in);
/// - `uart.reboot`, a verb the console type does not declare: `uart.reboot`; its argument is not
///   looked at (a verb the type does not declare has no parameters to hold it against);
/// - `uart.set_dtr`, a verb of the type's group `control_lines` that the twin has no entry for
///   (never carried out, so never answered): `uart.set_dtr`, and its argument `levl`, which the
///   verb does not have: `uart.levl`;
/// - `uart.send_line txt=…`, an argument the verb does not have: `uart.txt` (its `text` is one);
/// - `uart.reboot` once more: no second refusal;
/// - `bus.send id=0x7E0` and `uart.send_line text="version?"`: names the twins have.
///
/// `model_name_refusals` and `model_refusals` give these in the model's order, and preflight on a
/// simulated target gives the same. A model of the right answer rules gives none, nor does the
/// example's own model. Catches the old answer (the `on` skipped: no refusal at all, and the
/// simulator refused to build its world after it started), a verb with no twin entry taken,
/// arguments not held against the verb, arguments of an unknown verb refused one by one, a
/// refusal given twice.
#[test]
fn an_answer_rule_s_role_verb_and_arguments_are_held_against_the_profile_and_the_twin() {
    let profile = dut_ecu_a();
    let registry = std_registry();
    let model = SimModel {
        initial: Vec::new(),
        rules: vec![
            rule(vec![
                on("shell", "send_line", &[("text", "version?")]),
                answer("version 1.0"),
            ]),
            rule(vec![
                on("uart", "reboot", &[("mode", "hard")]),
                answer("rebooting"),
            ]),
            rule(vec![
                on("uart", "set_dtr", &[("levl", "true")]),
                answer("dtr"),
            ]),
            rule(vec![
                on("uart", "send_line", &[("txt", "version?")]),
                answer("version 1.0"),
            ]),
            rule(vec![on("uart", "reboot", &[]), answer("again")]),
            rule(vec![
                on("bus", "send", &[("id", "0x7E0")]),
                RuleEffect::Emit {
                    role: name("bus"),
                    reading: name("frame"),
                    fields: vec![
                        (Some(name("id")), text("0x7E8")),
                        (Some(name("data")), text("hex\"02 50 01\"")),
                        (Some(name("dlc")), text("3")),
                    ],
                },
            ]),
            rule(vec![
                on("uart", "send_line", &[("text", "version?")]),
                answer("version 1.0"),
            ]),
        ],
    };
    let names = model_name_refusals(&profile, &registry, &model);
    assert_eq!(
        names
            .iter()
            .map(|refusal| (refusal.kind, refusal.subject.as_str(), refusal.source))
            .collect::<Vec<_>>(),
        ["uart.reboot", "uart.set_dtr", "uart.levl", "uart.txt"].map(|subject| (
            PreflightKind::ModelNameUnknown,
            subject,
            None
        ))
    );
    let roles = model_refusals(&profile, &model);
    assert_eq!(
        roles
            .iter()
            .map(|refusal| (refusal.kind, refusal.subject.as_str(), refusal.source))
            .collect::<Vec<_>>(),
        [(PreflightKind::ModelRoleUnknown, "shell", None)]
    );

    let planned = Planned::of("uses supply main\ntest T\n  main.off\n", &profile);
    let answer_of_preflight =
        simulated(&planned.runnable(), &registry, &profile, Some(&model), &[]);
    let expected: Vec<_> = roles.iter().chain(names.iter()).cloned().collect();
    assert_eq!(answer_of_preflight.refusals, expected);

    let fine = SimModel {
        initial: Vec::new(),
        rules: vec![
            rule(vec![
                on("uart", "send_line", &[("text", "version?")]),
                answer("version 1.0"),
            ]),
            rule(vec![on("uart", "send", &[]), answer("sent")]),
            rule(vec![
                on("main", "set", &[("voltage", "12 V"), ("limit", "1 A")]),
                answer("set"),
            ]),
        ],
    };
    assert!(model_name_refusals(&profile, &registry, &fine).is_empty());
    assert!(model_refusals(&profile, &fine).is_empty());
    let answer_of_preflight = simulated(&planned.runnable(), &registry, &profile, Some(&fine), &[]);
    assert_eq!(answer_of_preflight.refusals, []);
}
