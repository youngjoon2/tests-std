//! The declarations of section 16.2 item 3 as the engine now honours them (description
//! document, sections 16.5 L5, 16.11 step 1 and 16.12), on the twins of `ecu_a`: the "not
//! known" word of a field (a window line, a check, the confirm read: `confirm_not_known`), the
//! declared `safe_order` (`safe_order_declared`, `safe_order_partial`), a position that sends
//! nothing (`position_sends_nothing`), the effect of a verb by the role's safe side, and a safe
//! verb with a required parameter, which this engine does not run (decision 47's C10). The
//! state pairs are `release_*` (`scopes`), `[identify]` and `allow_unguarded` are in `guard`.

use hbs_bench::fixtures::dut_ecu_a;
use hbs_catalog::Param;
use hbs_engine::{CallReply, EngineError, Input, UnsupportedCause, roles_to_open};
use hbs_schema::fixtures::{name, seconds};
use hbs_schema::{Dimension, EffectClass, Nanos, Origin, TimeSpan, Value, ValueType};

use super::{Case, answer, assert_lines, between, runnable};
use crate::harness::{Hooked, observed};

/// Every answer of `main.output` at or after `from` is the word `word`.
fn output_from(
    from: u64,
    word: &'static str,
) -> impl FnMut(&hbs_engine::CallParts, Nanos) -> Hooked {
    move |call, now| {
        if call.member.as_str() == "output" && now >= Nanos(from) {
            Hooked::Instead(Input::Reply {
                serial: call.serial,
                reply: CallReply::Done {
                    values: vec![observed(
                        "output",
                        Value::Word(name(word)),
                        Origin::SetpointReadback,
                        now,
                    )],
                },
                at: TimeSpan {
                    start: now,
                    end: now,
                },
            })
        } else {
            Hooked::Twin
        }
    }
}

/// L5: the field `supply.output` declares `unknown` "not known". A check and a window line over
/// it are inconclusive (weak ground), never a fail, though `unknown` is no `on`. Catches: the
/// word compared as a plain word (a fail).
#[test]
fn a_not_known_word_makes_a_condition_neither_true_nor_false() {
    let text = "\
uses supply main

test Not known
  expect main.output == on
  main.set voltage=12V limit=2A
    within 200 ms
      always main.output == on
";
    let lines = Case::ecu(&[text]).hook(output_from(0, "unknown")).lines();
    assert!(
        lines.contains(&"verdict expect file/test:1 inconclusive:weak_origin samples=1".to_owned()),
        "{lines:#?}"
    );
    assert!(
        lines.contains(
            &"verdict always file/test:1 inconclusive:weak_origin [0,200] samples=1".to_owned()
        ),
        "{lines:#?}"
    );
    assert!(
        lines.iter().all(|line| !line.contains(" fail")),
        "{lines:#?}"
    );
}

/// `confirm_not_known` (section 16.12): a confirm read that gives the "not known" word is the
/// row of a read that cannot be used: commanded (unconfirmed) when the safe request ended
/// `done` and the channel was commanded, never failed. The same read with `on` fails, with
/// `off` confirms. Catches: the word held against the confirm condition.
#[test]
fn a_confirm_read_that_is_not_known_is_never_a_failure() {
    let text = "uses supply main\n\ntest Plain\n  main.set voltage=12V limit=2A\n";
    let end = |word| {
        Case::ecu(&[text])
            .hook(output_from(0, word))
            .lines()
            .into_iter()
            .filter(|line| line.starts_with("end main"))
            .collect::<Vec<_>>()
    };
    assert_eq!(end("unknown"), ["end main 1 commanded"]);
    assert_eq!(end("on"), ["end main 1 failed"]);
    assert_eq!(end("off"), ["end main 1 confirmed"]);
}

const TWO: &str = "\
uses supply main
uses relay ign
uses console uart

test Powered
  main.set voltage=12V limit=2A
  main.on
  ign.close
  teardown
    ign.open
    main.off
";

fn safe_lines(lines: &[String]) -> Vec<String> {
    lines
        .iter()
        .filter(|line| line.starts_with("safe_plan") || line.starts_with("safe "))
        .cloned()
        .collect()
}

/// `safe_order_declared` (section 16.12): a declared `safe_order` orders the stored safe plans
/// (its opened roles first, then the open order) and the end safing (its roles first, then the
/// reverse of the first `energize` calls, then the open order), here against the reverse of
/// power. Catches: a declared order ignored (the end safing would safe `ign` first, the plans
/// would be stored in open order).
#[test]
fn a_declared_safe_order_orders_the_safe_plans_and_the_safing() {
    let lines = Case::ecu(&[TWO])
        .dut(|dut| dut.safe_order = Some(vec![name("uart"), name("main"), name("ign")]))
        .lines();
    let expected = [
        "safe_plan uart [twin:close] -",
        "safe_plan main [1:off] -",
        "safe_plan ign [1:open] -",
        "safe uart done",
        "safe main done",
        "safe ign done",
    ];
    assert_lines(&safe_lines(&lines), &expected);
    // Without a declared order: open order, then the reverse of power, then the open order.
    let lines = Case::ecu(&[TWO]).dut(|dut| dut.safe_order = None).lines();
    let expected = [
        "safe_plan main [1:off] -",
        "safe_plan ign [1:open] -",
        "safe_plan uart [twin:close] -",
        "safe ign done",
        "safe main done",
        "safe uart done",
    ];
    assert_lines(&safe_lines(&lines), &expected);
}

/// `safe_order_partial` (OD-65 (a)): the roles the order names come first, then the roles it
/// leaves out in the order of section 5.7. Catches: roles left out of the order never safed, or
/// safed in open order.
#[test]
fn a_partial_safe_order_puts_the_rest_in_the_order_of_power() {
    let lines = Case::ecu(&[TWO])
        .dut(|dut| dut.safe_order = Some(vec![name("uart")]))
        .lines();
    let expected = [
        "safe_plan uart [twin:close] -",
        "safe_plan main [1:off] -",
        "safe_plan ign [1:open] -",
        "safe uart done",
        "safe ign done",
        "safe main done",
    ];
    assert_lines(&safe_lines(&lines), &expected);
}

/// `position_sends_nothing` (OD-64 (a)): the debugger's position `leave` sends nothing: its
/// safe plan is stored without entries and says why, and it has no `safe`, no confirm read and
/// no end state. Catches: a made-up safe verb, an end state of a role nothing was sent to.
#[test]
fn a_position_that_sends_nothing_has_no_safing() {
    let text =
        "uses supply main\nuses debugger probe\n\ntest Probe\n  probe.connect\n  probe.halt\n";
    let lines = Case::ecu(&[text]).lines();
    assert!(
        lines.contains(&"safe_plan probe [] position".to_owned()),
        "{lines:#?}"
    );
    assert!(
        lines
            .iter()
            .filter(|line| line.contains("probe"))
            .all(|line| {
                !line.starts_with("safe ")
                    && !line.starts_with("end ")
                    && !line.contains("safe_confirm")
            }),
        "{lines:#?}"
    );
    assert!(
        lines.contains(&"end main 1 confirmed".to_owned()),
        "{lines:#?}"
    );
}

/// The effect class of a verb whose effect depends on the role's safe side is the role's
/// (`effect_of`): for `ign` (position `open`) `close` energizes and `open` goes toward safe.
/// Catches: a guard that takes one side for every role, or refuses such a verb.
#[test]
fn the_effect_of_a_verb_by_safe_side_is_the_roles() {
    let run = Case::ecu(&[TWO]).run();
    let effect = |verb: &str| {
        run.calls
            .iter()
            .find(|call| call.role.as_str() == "ign" && call.member.as_str() == verb)
            .map(|call| call.effect)
    };
    assert_eq!(effect("close"), Some(EffectClass::Energize));
    assert_eq!(effect("open"), Some(EffectClass::DeEnergize));
    let lines: Vec<String> = run.lines.iter().map(super::describe).collect();
    let part = between(&lines, "action main.on", "action ign.close");
    assert_eq!(part.len(), 2, "{lines:#?}");
}

/// C10 of decision 47 (section 3): the engine calls a role's safe verb without arguments (the
/// releases of H2, the safe plan it stores), so a type whose safe verb declares a required
/// parameter is one it does not run: `Engine::new` and `roles_to_open` answer `Unsupported` with
/// the role and the verb, before anything is opened. A parameter with a default is not
/// required, and such a plan runs. Catches: a safe verb left to be called without its required
/// argument, an answer that names no declaration (`ContextMismatch`, an internal fault), a
/// parameter with a default taken for a required one.
#[test]
fn a_safe_verb_with_a_required_parameter_is_not_run() {
    let text = "uses supply main\n\ntest Plain\n  expect main.output == off\n";
    let off_with = |required: bool| {
        super::guard::std_with(|types| {
            let off = types
                .iter_mut()
                .filter(|declared| declared.id.name.as_str() == "supply")
                .flat_map(|declared| declared.verbs.iter_mut())
                .find(|verb| verb.name.as_str() == "off");
            let Some(off) = off else {
                panic!("the std supply has no off");
            };
            off.params.push(Param {
                name: name("ramp"),
                value_type: ValueType::Quantity(Dimension::Duration),
                limit: None,
                required,
                default: (!required).then(|| Value::Quantity(seconds(1, 0))),
                primary: false,
                range: None,
                filter: None,
                help: None,
            });
        })
    };
    let unsupported = EngineError::Unsupported {
        role: name("main"),
        member: name("off"),
        cause: UnsupportedCause::SafeVerbParams,
    };
    let registry = off_with(true);
    let plan = runnable(&[text], &registry, &dut_ecu_a());
    assert_eq!(
        roles_to_open(&plan, &registry, &dut_ecu_a()),
        Err(unsupported.clone())
    );
    assert_eq!(answer(plan, registry, dut_ecu_a()), Err(unsupported));
    let registry = off_with(false);
    let plan = runnable(&[text], &registry, &dut_ecu_a());
    assert_eq!(answer(plan, registry, dut_ecu_a()), Ok(()));
}
