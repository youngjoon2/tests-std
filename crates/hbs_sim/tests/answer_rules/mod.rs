//! The answer rules of the model (`docs/interfaces/hbs_sim.md` 6.5, package FX-TWIN, GEN-R-10
//! and GEN-V-11): a rule whose `on` names a verb of a role answers each call of it that the twin
//! carries out with the arguments it names, the rule's delay later, while its conditions hold
//! from the call to the answer. The clock is the world's virtual one, moved by `advance`; every
//! instant here is written by hand.

use std::num::NonZeroU32;

use hbs_bench::fixtures::{rule, sim_model};
use hbs_bench::{RuleEffect, SimModel};
use hbs_catalog::DeviceType;
use hbs_catalog::fixtures::{std_can_v1, std_console_v1, std_debugger_v1, std_supply_v1};
use hbs_catalog::{TwinEmit, TwinExpr};
use hbs_schema::fixtures::name;
use hbs_schema::{Name, Nanos, Spanned, UnitTable, Value};
use hbs_script::CompareOp;
use hbs_script::fixtures::{compare, condition, word as written_word};
use hbs_sim::{Fault, FaultAt, FaultKind, FaultPlan, SimError, TwinReply, World};

use crate::support::twin_mut;
use crate::support_s2::{
    MS, addr, advance, amount, build, built, bytes, call, done, event, int, pending, read_one, text,
};

/// The bound of the waiting answers, written by hand from the constant of the crate
/// (`answer.rs`, `MAX_PENDING_ANSWERS`): a bound one higher or lower fails here.
const LIMIT: usize = 4096;

fn written(text: &str) -> Spanned<String> {
    Spanned {
        value: text.to_owned(),
        range: hbs_text::ByteRange { start: 0, end: 0 },
    }
}

/// `on = { role = <role>, <verb> = { <args> } }`.
fn on(role: &str, verb: &str, args: &[(&str, &str)]) -> RuleEffect {
    RuleEffect::On {
        role: name(role),
        verb: name(verb),
        args: args
            .iter()
            .map(|(arg, value)| (name(arg), written(value)))
            .collect(),
    }
}

/// `emit = { role = "uart", line = <said> }`.
fn say(said: &str) -> RuleEffect {
    RuleEffect::Emit {
        role: name("uart"),
        reading: name("line"),
        fields: vec![(None, written(said))],
    }
}

/// `main.output == on`.
fn powered() -> hbs_script::Condition {
    condition(
        "main.output == on",
        &["main", "output"],
        compare(CompareOp::Eq, written_word("on")),
    )
}

/// The board model of these tests: the answers to `version?` (20 ms, while powered) and to a
/// request frame `0x7E0` (10 ms, while powered), an answer at once to `now?`, and an answer to a
/// setting of 12 V.
fn board() -> SimModel {
    sim_model(
        Vec::new(),
        vec![
            rule(
                vec![powered()],
                Nanos(20 * MS),
                vec![
                    on("uart", "send_line", &[("text", "version?")]),
                    say("v1.0"),
                ],
            ),
            rule(
                vec![powered()],
                Nanos(10 * MS),
                vec![
                    on("bus", "send", &[("id", "0x7E0")]),
                    RuleEffect::Emit {
                        role: name("bus"),
                        reading: name("frame"),
                        fields: vec![
                            (Some(name("id")), written("0x7E8")),
                            (Some(name("data")), written("hex\"02 50\"")),
                            (Some(name("dlc")), written("2")),
                        ],
                    },
                ],
            ),
            rule(
                Vec::new(),
                Nanos(0),
                vec![on("uart", "send_line", &[("text", "now?")]), say("at once")],
            ),
            rule(
                Vec::new(),
                Nanos(5 * MS),
                vec![on("main", "set", &[("voltage", "12 V")]), say("set 12")],
            ),
        ],
    )
}

/// The console twin whose `send_line(text)` produces its own `line{text = {text}}` (an echo), so
/// that the order of a verb's events and its answer's shows.
fn echoing_console() -> DeviceType {
    let mut console = std_console_v1();
    twin_mut(&mut console).verbs[1].emit = vec![TwinEmit {
        reading: name("line"),
        fields: vec![(name("text"), TwinExpr::Param(name("text")))],
    }];
    console
}

fn roles(console: DeviceType) -> Vec<(Name, DeviceType)> {
    vec![
        (name("main"), std_supply_v1()),
        (name("uart"), console),
        (name("bus"), std_can_v1()),
    ]
}

fn world_of(model: &SimModel) -> World {
    built(build(
        &roles(std_console_v1()),
        Some(model),
        &UnitTable::product(),
    ))
}

/// `main.set voltage=11 V limit=1 A` and `main.on` (11 V: the answer to a setting of 12 V does
/// not come).
fn power_on(world: &mut World) {
    let volts = amount(11, 0, "V");
    done(
        world,
        "main",
        "set",
        &[("voltage", volts), ("limit", amount(1, 0, "A"))],
    );
    done(world, "main", "on", &[]);
}

fn ask(world: &mut World, said: &str) {
    done(world, "uart", "send_line", &[("text", text(said))]);
}

fn line(said: &str, at: u64) -> hbs_sim::TwinEvent {
    event("uart", "line", vec![("text", text(said))], at)
}

/// The events waiting, taken.
fn taken(world: &mut World) -> Vec<hbs_sim::TwinEvent> {
    world.take_events(usize::MAX)
}

/// GEN-V-11: each call of `send_line text="version?"` gets one answer, 20 ms after it. A call at
/// 0 is answered at 20 ms and nothing comes before; a call at 20 ms is answered at 40 ms; two
/// calls at 40 ms are answered twice at 60 ms. Catches: an answer once per activation of a level
/// rule (the second send would go unanswered), answers of one instant merged into one, the
/// delay left out or counted from the start of the world.
#[test]
fn each_call_gets_one_answer_its_delay_after_it() {
    let mut world = world_of(&board());
    power_on(&mut world);
    taken(&mut world);
    ask(&mut world, "version?");
    assert_eq!(taken(&mut world), []);
    assert_eq!(world.next_event_time(Nanos(u64::MAX)), Some(Nanos(20 * MS)));
    advance(&mut world, 20 * MS - 1);
    assert_eq!(taken(&mut world), []);
    advance(&mut world, 20 * MS);
    assert_eq!(taken(&mut world), [line("v1.0", 20 * MS)]);
    assert_eq!(world.next_event_time(Nanos(u64::MAX)), None);

    ask(&mut world, "version?");
    advance(&mut world, 40 * MS);
    assert_eq!(taken(&mut world), [line("v1.0", 40 * MS)]);

    ask(&mut world, "version?");
    ask(&mut world, "version?");
    advance(&mut world, 100 * MS);
    assert_eq!(
        taken(&mut world),
        [line("v1.0", 60 * MS), line("v1.0", 60 * MS)]
    );
}

/// GEN-R-10: a request frame of id `0x7E0` is answered with the frame the rule writes, its
/// fields read by their types, 10 ms later; the call's other arguments (`data`) are not looked
/// at. Another id, another text, and the same text through another verb (`send`) get no answer.
/// Catches: a rule that answers every call of the verb, an argument compared to another
/// argument, the verb not compared.
#[test]
fn only_a_call_of_the_verb_with_the_arguments_of_the_rule_is_answered() {
    let mut world = world_of(&board());
    power_on(&mut world);
    taken(&mut world);
    let request = |id: i128| vec![("id", int(id)), ("data", bytes(&[0x02, 0x10, 0x01]))];
    done(&mut world, "bus", "send", &request(0x7E1));
    ask(&mut world, "version");
    done(&mut world, "uart", "send", &[("text", text("version?"))]);
    advance(&mut world, 50 * MS);
    assert_eq!(taken(&mut world), []);
    done(&mut world, "bus", "send", &request(0x7E0));
    advance(&mut world, 100 * MS);
    assert_eq!(
        taken(&mut world),
        [event(
            "bus",
            "frame",
            vec![
                ("id", int(0x7E8)),
                ("data", bytes(&[0x02, 0x50])),
                ("dlc", int(2)),
            ],
            60 * MS,
        )]
    );
}

/// A quantity argument is compared by number: `12000 mV` is the `12 V` the rule names, `12.5 V`
/// is not. Catches: arguments compared by their spelling.
#[test]
fn a_quantity_argument_is_compared_by_number() {
    let mut world = world_of(&board());
    let limit = || ("limit", amount(1, 0, "A"));
    done(
        &mut world,
        "main",
        "set",
        &[("voltage", amount(12000, 0, "mV")), limit()],
    );
    done(
        &mut world,
        "main",
        "set",
        &[("voltage", amount(125, 1, "V")), limit()],
    );
    advance(&mut world, 10 * MS);
    assert_eq!(taken(&mut world), [line("set 12", 5 * MS)]);
}

/// The conditions hold from the call to the answer: a call while the output is off is not
/// answered; a call answered while powered is dropped when the output goes off before the
/// answer's instant, and coming back on before it does not bring the answer back. Catches: the
/// conditions looked at only at the call (the dropped answer would come), only at the answer's
/// instant (the first call would be answered once the output is on).
#[test]
fn an_answer_comes_only_while_its_conditions_hold_from_the_call() {
    let mut world = world_of(&board());
    ask(&mut world, "version?");
    assert_eq!(world.next_event_time(Nanos(u64::MAX)), None);
    power_on(&mut world);
    advance(&mut world, 50 * MS);
    assert_eq!(taken(&mut world), []);

    ask(&mut world, "version?");
    advance(&mut world, 55 * MS);
    done(&mut world, "main", "off", &[]);
    assert_eq!(world.next_event_time(Nanos(u64::MAX)), None);
    done(&mut world, "main", "on", &[]);
    advance(&mut world, 200 * MS);
    assert_eq!(taken(&mut world), []);
}

/// An answer without a delay comes at the instant of the call, after the events of the verb
/// itself (the echo). Catches: an answer at once put before the verb's events, or left waiting
/// for the next instant.
#[test]
fn an_answer_without_a_delay_comes_at_the_call_after_the_verbs_events() {
    let mut world = built(build(
        &roles(echoing_console()),
        Some(&board()),
        &UnitTable::product(),
    ));
    advance(&mut world, 3 * MS);
    ask(&mut world, "now?");
    assert_eq!(
        taken(&mut world),
        [line("now?", 3 * MS), line("at once", 3 * MS)]
    );
    assert_eq!(world.next_event_time(Nanos(u64::MAX)), None);
}

/// The waiting answer is the next change instant, and advancing in steps gives the world of one
/// advance (section 9, guarantee 13). Catches: an answer that `next_event_time` does not report
/// (a host would never advance to it), an answer applied at the first step past the call.
#[test]
fn advancing_in_steps_gives_the_answers_of_one_advance() {
    let mut world = world_of(&board());
    power_on(&mut world);
    ask(&mut world, "version?");
    done(
        &mut world,
        "bus",
        "send",
        &[("id", int(0x7E0)), ("data", bytes(&[]))],
    );
    let mut stepped = world.clone();
    assert_eq!(world.next_event_time(Nanos(u64::MAX)), Some(Nanos(10 * MS)));
    advance(&mut world, 30 * MS);
    advance(&mut stepped, 5 * MS);
    assert_eq!(
        stepped.next_event_time(Nanos(u64::MAX)),
        Some(Nanos(10 * MS))
    );
    advance(&mut stepped, 10 * MS);
    assert_eq!(
        stepped.next_event_time(Nanos(u64::MAX)),
        Some(Nanos(20 * MS))
    );
    advance(&mut stepped, 30 * MS);
    assert_eq!(stepped, world);
}

/// A call the twin does not carry out has no answer: one refused for its arguments
/// (`Rejected`), and one a fault plan refuses as the device (`Refused`); the next call that is
/// carried out is answered. Catches: answers scheduled before the twin's checks.
#[test]
fn a_call_the_twin_does_not_carry_out_is_not_answered() {
    let plan = FaultPlan {
        faults: vec![Fault {
            at: FaultAt {
                role: name("uart"),
                member: name("send_line"),
                occurrence: NonZeroU32::MIN,
            },
            kind: FaultKind::Reject {
                detail: "the console refuses".to_owned(),
            },
        }],
    };
    let mut world = match world_of(&board()).with_faults(plan) {
        Ok(world) => world,
        Err(error) => panic!("the plan fits: {error:?}"),
    };
    power_on(&mut world);
    taken(&mut world);
    assert!(matches!(
        call(
            &mut world,
            "uart",
            "send_line",
            &[("text", text("version?"))]
        ),
        Ok(TwinReply::Refused { .. })
    ));
    assert!(matches!(
        call(&mut world, "uart", "send_line", &[]),
        Ok(TwinReply::Rejected { .. })
    ));
    assert_eq!(world.next_event_time(Nanos(u64::MAX)), None);
    ask(&mut world, "version?");
    advance(&mut world, 20 * MS);
    assert_eq!(taken(&mut world), [line("v1.0", 20 * MS)]);
}

/// An answer's `put` writes the table, and the value stays (the memory of the board). Catches:
/// the effects of an answer other than its events left out.
#[test]
fn an_answer_writes_a_table_and_the_value_stays() {
    let model = sim_model(
        Vec::new(),
        vec![rule(
            Vec::new(),
            Nanos(MS),
            vec![
                on("uart", "send_line", &[("text", "store")]),
                RuleEffect::Put {
                    role: name("probe"),
                    table: name("memory"),
                    key: written("0x100"),
                    value: written("7"),
                },
            ],
        )],
    );
    let mut world = built(build(
        &[
            (name("uart"), std_console_v1()),
            (name("probe"), std_debugger_v1()),
        ],
        Some(&model),
        &UnitTable::product(),
    ));
    let read = |world: &mut World| {
        read_one(
            world,
            "probe",
            "read32",
            &[("addr", addr(0x100)), ("mask", int(0xFFFF_FFFF))],
        )
    };
    ask(&mut world, "store");
    advance(&mut world, 10 * MS);
    assert_eq!(read(&mut world), int(7));
    advance(&mut world, 1000 * MS);
    assert_eq!(read(&mut world), int(7));
}

/// `World::new` refuses an answer rule that does not fit the world, at its first failing place:
/// a role it does not have, a verb the type does not have, a verb without a twin entry (it is
/// never carried out), an argument the verb does not have, one given twice, one whose text the
/// parameter's type does not read, a `draw`, and a second `on`. Catches: an answer rule that
/// could never answer taken silently, a draw that would stay applied.
#[test]
fn the_world_refuses_an_answer_rule_that_does_not_fit() {
    let one = |effects: Vec<RuleEffect>| {
        sim_model(Vec::new(), vec![rule(Vec::new(), Nanos(MS), effects)])
    };
    let cases = [
        (
            one(vec![on("aux", "send", &[]), say("x")]),
            SimError::UnknownRole(name("aux")),
        ),
        (
            one(vec![on("uart", "reboot", &[]), say("x")]),
            SimError::UnknownName {
                role: name("uart"),
                name: name("reboot"),
            },
        ),
        (
            one(vec![on("uart", "set_dtr", &[]), say("x")]),
            SimError::UnknownName {
                role: name("uart"),
                name: name("set_dtr"),
            },
        ),
        (
            one(vec![on("uart", "send_line", &[("txt", "a")]), say("x")]),
            SimError::UnknownName {
                role: name("uart"),
                name: name("txt"),
            },
        ),
        (
            one(vec![
                on("uart", "send_line", &[("text", "a"), ("text", "b")]),
                say("x"),
            ]),
            SimError::Mismatch {
                role: name("uart"),
                name: name("text"),
            },
        ),
        (
            one(vec![on("bus", "send", &[("id", "seven")]), say("x")]),
            SimError::Mismatch {
                role: name("bus"),
                name: name("id"),
            },
        ),
        (
            one(vec![
                on("uart", "send", &[]),
                RuleEffect::Draw {
                    role: name("main"),
                    input: name("current"),
                    value: hbs_schema::fixtures::amps(1, 0),
                },
            ]),
            SimError::Mismatch {
                role: name("main"),
                name: name("current"),
            },
        ),
        (
            one(vec![
                on("uart", "send", &[]),
                on("bus", "send", &[]),
                say("x"),
            ]),
            SimError::Mismatch {
                role: name("bus"),
                name: name("send"),
            },
        ),
    ];
    for (model, refused) in cases {
        assert_eq!(
            build(
                &roles(std_console_v1()),
                Some(&model),
                &UnitTable::product()
            )
            .err(),
            Some(refused.clone()),
            "{model:?}"
        );
    }
}

/// The waiting answers are bounded: a call that would leave one more than the bound waiting is
/// refused as a whole and the world is as it was, the answers and the time included; the bound
/// itself is kept. Catches: answers dropped behind the caller's back, a bound one off.
#[test]
fn more_waiting_answers_than_the_bound_refuse_the_call() {
    let model = sim_model(
        Vec::new(),
        vec![rule(
            Vec::new(),
            Nanos(1000 * MS),
            vec![on("uart", "send", &[]), say("late")],
        )],
    );
    let mut world = world_of(&model);
    for _ in 0..LIMIT {
        done(&mut world, "uart", "send", &[("text", text("x"))]);
    }
    let before = world.clone();
    assert_eq!(
        call(&mut world, "uart", "send", &[("text", text("x"))]),
        Err(SimError::AnswerOverflow { limit: LIMIT })
    );
    assert_eq!(world, before);
    advance(&mut world, 1000 * MS);
    assert_eq!(pending(&world).len(), LIMIT);
}

/// A model of answer rules alone keeps the rule list of the world as it was: a level rule beside
/// it still draws while its conditions hold. Catches: an answer rule taken into the rule list
/// (it would be settled as a level rule and answer once at the start).
#[test]
fn an_answer_rule_does_not_apply_at_the_start_or_as_a_level_rule() {
    let mut model = board();
    model.rules.push(rule(
        vec![powered()],
        Nanos(0),
        vec![RuleEffect::Draw {
            role: name("main"),
            input: name("current"),
            value: hbs_schema::fixtures::amps(25, 2),
        }],
    ));
    let mut world = world_of(&model);
    assert_eq!(world.pending_events(), 0);
    assert_eq!(world.next_event_time(Nanos(u64::MAX)), None);
    power_on(&mut world);
    advance(&mut world, 100 * MS);
    assert_eq!(taken(&mut world), []);
    assert_eq!(
        read_one(&mut world, "main", "current", &[]),
        amount(25, 2, "A")
    );
    assert_eq!(
        read_one(&mut world, "main", "output", &[]),
        Value::Word(name("on"))
    );
}
