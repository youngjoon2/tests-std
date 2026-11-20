//! Property tests of the world (`docs/interfaces/hbs_sim.md` section 14; guarantees 2, 4, 5 and
//! 7 of section 9). They run with `failure_persistence: None`, so no failure file appears next
//! to the sources.
//!
//! The first three mix the calls the scenarios make: `set` with a few voltages, `on`, `off`,
//! the four readings and advances forward, in the worlds of the tables and in the two worlds of
//! table 13.5 whose verb or advance cannot be settled. The fourth builds worlds from types and
//! models changed at random, many of which `World::new` refuses, and makes any call of them.
//! The submodule `contract_24` widens them to the world `E` of contract 24 (section 14.1).

use hbs_bench::fixtures::{initial_state, rule, sim_board_a, sim_board_a_foreign, sim_model};
use hbs_bench::{InitialState, Rule, RuleEffect, SimModel};
use hbs_catalog::fixtures::supply_v1;
use hbs_catalog::{DeviceType, ReadingClass, TwinExpr};
use hbs_schema::fixtures::{amps, decimal, name, seconds, unit, volts};
use hbs_schema::{Name, Nanos, Quantity, Spanned, UnitTable, Value, ValueType};
use hbs_script::{CompareOp, Condition, ConditionTest, Operand, ValueExpr};
use hbs_sim::{SimError, SimRole, TwinReply, World};
use hbs_text::ByteRange;
use proptest::collection::vec;
use proptest::option;
use proptest::prelude::*;
use proptest::sample::select;
use proptest::test_runner::TestCaseError;

use crate::support::{P, quantity, twin_mut, word};

mod contract_24;

/// One call of a sequence.
#[derive(Clone, Debug)]
enum Call {
    /// `set(voltage, 2 A)`.
    Set(Quantity),
    /// `on` or `off`.
    Verb(&'static str),
    /// One of the four readings.
    Read(&'static str),
    /// An advance this many nanoseconds forward.
    Advance(u64),
    /// An advance this many nanoseconds back from the current time (to 0 at most).
    Back(u64),
    /// Any member of any role with any arguments.
    Member(Member),
    /// A call of table 13.4 that is not carried out, with the answer it must give.
    Odd(Member, OddAnswer),
}

/// `invoke(role, member, args)`.
#[derive(Clone, Debug)]
struct Member {
    role: &'static str,
    member: &'static str,
    args: Vec<(&'static str, Value)>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum OddAnswer {
    Unsupported,
    Rejected,
    UnknownRole,
}

/// What a call answered.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Answer {
    Reply(TwinReply),
    Time(Nanos),
}

fn voltage() -> impl Strategy<Value = Quantity> {
    select(vec![
        (0, 0, "V"),
        (5, 0, "V"),
        (8999, 0, "mV"),
        (9, 0, "V"),
        (9000, 0, "mV"),
        (12, 0, "V"),
        (120, 1, "V"),
        (12000, 0, "mV"),
        (30, 0, "V"),
    ])
    .prop_map(|(mantissa, scale, symbol)| quantity(mantissa, scale, symbol))
}

/// A step of the clock: around the delay of the board rule, and anything up to 2 s.
fn step() -> impl Strategy<Value = u64> {
    prop_oneof![
        Just(0u64),
        Just(1u64),
        Just(P / 2),
        Just(P),
        Just(299_999_999u64),
        Just(3 * P),
        Just(10 * P),
        0..=20 * P,
    ]
}

fn odd() -> impl Strategy<Value = Call> {
    let volts_12 = || Value::Quantity(volts(12, 0));
    let amps_2 = || Value::Quantity(amps(2, 0));
    let odd = |member, args, answer| {
        Call::Odd(
            Member {
                role: "main",
                member,
                args,
            },
            answer,
        )
    };
    select(vec![
        odd("trip", Vec::new(), OddAnswer::Unsupported),
        odd("set", vec![("voltage", volts_12())], OddAnswer::Rejected),
        odd(
            "set",
            vec![
                ("voltage", volts_12()),
                ("limit", amps_2()),
                ("ramp", Value::Quantity(seconds(1, 0))),
            ],
            OddAnswer::Rejected,
        ),
        odd(
            "set",
            vec![
                ("voltage", volts_12()),
                ("voltage", volts_12()),
                ("limit", amps_2()),
            ],
            OddAnswer::Rejected,
        ),
        odd(
            "set",
            vec![("voltage", amps_2()), ("limit", amps_2())],
            OddAnswer::Rejected,
        ),
        odd(
            "set",
            vec![("voltage", word("on")), ("limit", amps_2())],
            OddAnswer::Rejected,
        ),
        odd("on", vec![("voltage", volts_12())], OddAnswer::Rejected),
        odd("output", vec![("output", word("on"))], OddAnswer::Rejected),
        Call::Odd(
            Member {
                role: "aux",
                member: "output",
                args: Vec::new(),
            },
            OddAnswer::UnknownRole,
        ),
    ])
}

/// The calls of the scenarios: `set`, `on`, `off`, the readings, advances forward.
fn plain_call() -> impl Strategy<Value = Call> {
    prop_oneof![
        voltage().prop_map(Call::Set),
        select(vec!["on", "off"]).prop_map(Call::Verb),
        select(vec!["voltage", "current", "setpoint", "output"]).prop_map(Call::Read),
        step().prop_map(Call::Advance),
    ]
}

/// The calls of the scenarios and calls that are not carried out.
fn any_call() -> impl Strategy<Value = Call> {
    prop_oneof![
        6 => plain_call(),
        1 => (1..=3 * P).prop_map(Call::Back),
        2 => odd(),
    ]
}

fn run(world: &mut World, call: &Call) -> Result<Answer, SimError> {
    let main = name("main");
    match call {
        Call::Set(voltage) => world
            .invoke(
                &main,
                &name("set"),
                &[
                    (name("voltage"), Value::Quantity(voltage.clone())),
                    (name("limit"), Value::Quantity(amps(2, 0))),
                ],
            )
            .map(Answer::Reply),
        Call::Verb(member) | Call::Read(member) => {
            world.invoke(&main, &name(member), &[]).map(Answer::Reply)
        }
        Call::Advance(step) => {
            let to = world.now().0.saturating_add(*step);
            world.advance(Nanos(to)).map(Answer::Time)
        }
        Call::Back(step) => {
            let to = world.now().0.saturating_sub(*step);
            world.advance(Nanos(to)).map(Answer::Time)
        }
        Call::Member(call) | Call::Odd(call, _) => {
            let args: Vec<(Name, Value)> = call
                .args
                .iter()
                .map(|(arg, value)| (name(arg), value.clone()))
                .collect();
            world
                .invoke(&name(call.role), &name(call.member), &args)
                .map(Answer::Reply)
        }
    }
}

/// Whether a call with this answer may change the world: a verb that is done, an advance that
/// is taken. Every other answer leaves the world as it was (guarantee 5).
fn may_change(verbs: &[&str], member: Option<&str>, answer: &Result<Answer, SimError>) -> bool {
    match answer {
        Ok(Answer::Time(_)) => true,
        Ok(Answer::Reply(TwinReply::Done { .. })) => member.is_some_and(|m| verbs.contains(&m)),
        _ => false,
    }
}

/// The member a call names, when it names one.
fn member(call: &Call) -> Option<&'static str> {
    match call {
        Call::Set(_) => Some("set"),
        Call::Verb(member) | Call::Read(member) => Some(member),
        Call::Member(call) | Call::Odd(call, _) => Some(call.member),
        Call::Advance(_) | Call::Back(_) => None,
    }
}

/// Runs any call and checks what holds for every answer: a reading, `Unsupported`, `Rejected`
/// and every error leave the world as it was; an advance answers the time it was asked for and
/// the clock stands there; the clock never goes back. Gives the time before the call and the
/// answer.
fn run_any(
    world: &mut World,
    call: &Call,
) -> Result<(Nanos, Result<Answer, SimError>), TestCaseError> {
    let before = world.clone();
    let answer = run(world, call);
    if !may_change(&["set", "on", "off"], member(call), &answer) {
        prop_assert_eq!(&*world, &before, "{:?} answered {:?}", call, answer);
    }
    prop_assert!(world.now() >= before.now());
    if let Ok(Answer::Time(to)) = &answer {
        prop_assert_eq!(world.now(), *to);
    }
    Ok((before.now(), answer))
}

/// Runs a call of the tables with the checks of `run_any`, and checks its answer: a reading is
/// done or an error, a step back is refused, a call that is not carried out gives the answer of
/// its row.
fn run_checked(world: &mut World, call: &Call) -> Result<(), TestCaseError> {
    let (before, answer) = run_any(world, call)?;
    match (call, &answer) {
        (Call::Read(_), answer) => {
            prop_assert!(
                matches!(answer, Ok(Answer::Reply(TwinReply::Done { .. })) | Err(_)),
                "a reading answered {:?}",
                answer
            );
        }
        (Call::Back(_), answer) if before > Nanos(0) => {
            prop_assert!(
                matches!(answer, Err(SimError::TimeBackwards { .. })),
                "a step back answered {:?}",
                answer
            );
        }
        (Call::Odd(odd, expected), answer) => {
            let given = match answer {
                Ok(Answer::Reply(TwinReply::Unsupported)) => Some(OddAnswer::Unsupported),
                Ok(Answer::Reply(TwinReply::Rejected { .. })) => Some(OddAnswer::Rejected),
                Err(SimError::UnknownRole(_)) => Some(OddAnswer::UnknownRole),
                _ => None,
            };
            prop_assert_eq!(given, Some(*expected), "{:?} answered {:?}", odd, answer);
        }
        _ => {}
    }
    Ok(())
}

/// The world of table 13.5, row 23: its `on` cannot be settled.
fn self_switching() -> SimModel {
    sim_model(
        Vec::new(),
        vec![rule(
            vec![field_condition(
                "current",
                None,
                CompareOp::Lt,
                quantity_expr(1, 1, "A"),
            )],
            Nanos(0),
            vec![draw("main", "current", quantity(250, 0, "mA"))],
        )],
    )
}

/// The world of table 13.5, row 24: an advance over 300 ms after `on` cannot be settled.
fn switching_each_other() -> SimModel {
    sim_model(
        Vec::new(),
        vec![
            rule(
                vec![field_condition(
                    "output",
                    None,
                    CompareOp::Eq,
                    ValueExpr::Word(name("on")),
                )],
                Nanos(300_000_000),
                vec![draw("main", "current", quantity(250, 0, "mA"))],
            ),
            rule(
                vec![field_condition(
                    "current",
                    None,
                    CompareOp::Ge,
                    quantity_expr(1, 1, "A"),
                )],
                Nanos(0),
                vec![draw("main", "current", quantity(-250, 0, "mA"))],
            ),
        ],
    )
}

/// The models of the tables.
fn table_model() -> impl Strategy<Value = Option<SimModel>> {
    select(vec![Some(sim_board_a()), Some(sim_board_a_foreign()), None])
}

/// The models of the tables and the two that cannot always be settled.
fn any_table_model() -> impl Strategy<Value = Option<SimModel>> {
    select(vec![
        Some(sim_board_a()),
        Some(sim_board_a_foreign()),
        None,
        Some(self_switching()),
        Some(switching_each_other()),
    ])
}

fn table_world(model: Option<&SimModel>) -> Result<World, TestCaseError> {
    crate::support::build_with(&supply_v1(), model)
        .map_err(|error| TestCaseError::fail(format!("the world cannot be built: {error:?}")))
}

fn spanned<T>(value: T) -> Spanned<T> {
    Spanned {
        value,
        range: ByteRange { start: 0, end: 0 },
    }
}

fn quantity_expr(mantissa: i128, scale: u8, symbol: &str) -> ValueExpr {
    ValueExpr::Quantity {
        number: decimal(mantissa, scale),
        unit: spanned(symbol.to_owned()),
    }
}

/// `main.<reading>[.<field>] OP value`, built as a value: the ranges are not looked at.
fn field_condition(
    reading: &str,
    field: Option<&str>,
    op: CompareOp,
    value: ValueExpr,
) -> Condition {
    Condition {
        range: ByteRange { start: 0, end: 0 },
        left: Operand::Reading {
            role: spanned(name("main")),
            reading: spanned(name(reading)),
            field: field.map(|field| spanned(name(field))),
            args: Vec::new(),
        },
        test: ConditionTest::Compare {
            op: spanned(op),
            value: spanned(value),
        },
    }
}

fn draw(role: &str, input: &str, value: Quantity) -> RuleEffect {
    RuleEffect::Draw {
        role: name(role),
        input: name(input),
        value,
    }
}

// Random types and models for guarantee 7: names the twin has and does not have, values of
// every kind (numbers at the ends of the range among them), conditions and expressions of
// every form.

fn mantissa() -> impl Strategy<Value = i128> {
    prop_oneof![
        select(vec![
            0,
            1,
            -1,
            9,
            250,
            -250,
            9000,
            12000,
            i128::MAX,
            i128::MIN
        ]),
        -100_000i128..100_000,
    ]
}

fn scale() -> impl Strategy<Value = u8> {
    select(vec![0u8, 1, 3, 30])
}

fn symbol() -> impl Strategy<Value = &'static str> {
    select(vec![
        "V", "mV", "kV", "A", "mA", "uA", "s", "ms", "%", "ohm",
    ])
}

fn any_quantity() -> impl Strategy<Value = Quantity> {
    (mantissa(), scale(), symbol()).prop_map(|(mantissa, scale, symbol)| Quantity {
        value: decimal(mantissa, scale),
        unit: unit(symbol),
    })
}

fn word_text() -> impl Strategy<Value = &'static str> {
    select(vec!["on", "off", "running", "tripped", "unknown"])
}

fn any_value() -> impl Strategy<Value = Value> {
    prop_oneof![
        4 => any_quantity().prop_map(Value::Quantity),
        3 => word_text().prop_map(word),
        1 => Just(Value::Int(0)),
        1 => Just(Value::Bool(true)),
        1 => Just(Value::Text(String::from("x"))),
    ]
}

fn role_text() -> impl Strategy<Value = &'static str> {
    prop_oneof![4 => Just("main"), 1 => Just("aux")]
}

fn var_text() -> impl Strategy<Value = &'static str> {
    select(vec!["voltage", "limit", "output", "current", "foo"])
}

fn reading_text() -> impl Strategy<Value = &'static str> {
    select(vec![
        "voltage",
        "current",
        "setpoint",
        "output",
        "temperature",
    ])
}

fn op() -> impl Strategy<Value = CompareOp> {
    select(vec![
        CompareOp::Eq,
        CompareOp::Ne,
        CompareOp::Lt,
        CompareOp::Le,
        CompareOp::Gt,
        CompareOp::Ge,
    ])
}

fn value_expr() -> impl Strategy<Value = ValueExpr> {
    prop_oneof![
        4 => (mantissa(), scale(), prop_oneof![4 => symbol(), 1 => Just("Ms")]).prop_map(
            |(mantissa, scale, symbol)| ValueExpr::Quantity {
                number: decimal(mantissa, scale),
                unit: spanned(symbol.to_owned()),
            }
        ),
        3 => word_text().prop_map(|text| ValueExpr::Word(name(text))),
        1 => (mantissa(), scale()).prop_map(|(mantissa, scale)| ValueExpr::Number(decimal(mantissa, scale))),
        // A value form this crate does not take: a string of contract 22 (plan W-4 (3)).
        1 => Just(ValueExpr::Text("on".to_owned())),
    ]
}

fn test_of() -> impl Strategy<Value = ConditionTest> {
    prop_oneof![
        3 => (op(), value_expr()).prop_map(|(op, value)| ConditionTest::Compare {
            op: spanned(op),
            value: spanned(value),
        }),
        1 => (value_expr(), value_expr()).prop_map(|(low, high)| ConditionTest::InRange {
            low: spanned(low),
            high: spanned(high),
        }),
    ]
}

/// A condition of either form, on names the world has or does not have.
fn any_condition() -> impl Strategy<Value = Condition> {
    let reading = (
        role_text(),
        reading_text(),
        option::of(select(vec!["voltage", "limit", "output", "current"])),
    )
        .prop_map(|(role, reading, field)| Operand::Reading {
            role: spanned(name(role)),
            reading: spanned(name(reading)),
            field: field.map(|field| spanned(name(field))),
            args: Vec::new(),
        });
    let bare = var_text().prop_map(|var| Operand::Bare(spanned(name(var))));
    (prop_oneof![3 => reading, 1 => bare], test_of()).prop_map(|(left, test)| Condition {
        range: ByteRange { start: 0, end: 0 },
        left,
        test,
    })
}

/// Conditions of the model that `World::new` takes, so that many random worlds are built.
fn fitting_condition() -> impl Strategy<Value = Condition> {
    prop_oneof![
        Just(field_condition(
            "output",
            None,
            CompareOp::Eq,
            ValueExpr::Word(name("on"))
        )),
        Just(field_condition(
            "output",
            None,
            CompareOp::Ne,
            ValueExpr::Word(name("off"))
        )),
        (op(), mantissa(), scale(), select(vec!["V", "mV"])).prop_map(
            |(op, mantissa, scale, symbol)| field_condition(
                "voltage",
                None,
                op,
                quantity_expr(mantissa, scale, symbol)
            )
        ),
        (op(), mantissa(), scale(), select(vec!["A", "mA"])).prop_map(
            |(op, mantissa, scale, symbol)| field_condition(
                "current",
                None,
                op,
                quantity_expr(mantissa, scale, symbol)
            )
        ),
        (op(), mantissa(), select(vec!["voltage", "limit"])).prop_map(|(op, mantissa, field)| {
            let symbol = if field == "voltage" { "V" } else { "A" };
            field_condition(
                "setpoint",
                Some(field),
                op,
                quantity_expr(mantissa, 0, symbol),
            )
        }),
    ]
}

fn any_draw() -> impl Strategy<Value = RuleEffect> {
    prop_oneof![
        3 => (mantissa(), scale(), select(vec!["A", "mA"]))
            .prop_map(|(mantissa, scale, symbol)| draw("main", "current", Quantity {
                value: decimal(mantissa, scale),
                unit: unit(symbol),
            })),
        1 => (role_text(), var_text(), any_quantity())
            .prop_map(|(role, input, value)| draw(role, input, value)),
    ]
}

fn any_rule() -> impl Strategy<Value = Rule> {
    (
        vec(
            prop_oneof![3 => fitting_condition(), 1 => any_condition()],
            0..3,
        ),
        select(vec![0, 100_000_000, 300_000_000, u64::MAX]),
        vec(any_draw(), 0..3),
    )
        .prop_map(|(when, after, effects)| rule(when, Nanos(after), effects))
}

fn any_initial() -> impl Strategy<Value = InitialState> {
    (role_text(), vec((var_text(), any_value()), 0..3)).prop_map(|(role, values)| {
        initial_state(
            name(role),
            values
                .into_iter()
                .map(|(var, value)| (name(var), value))
                .collect(),
        )
    })
}

fn any_model() -> impl Strategy<Value = Option<SimModel>> {
    option::of(
        (vec(any_initial(), 0..2), vec(any_rule(), 0..3))
            .prop_map(|(initial, rules)| sim_model(initial, rules)),
    )
}

fn any_twin_expr() -> impl Strategy<Value = TwinExpr> {
    prop_oneof![
        select(vec!["voltage", "limit", "ramp"]).prop_map(|param| TwinExpr::Param(name(param))),
        var_text().prop_map(|var| TwinExpr::Var(name(var))),
        any_value().prop_map(TwinExpr::Literal),
    ]
}

/// One change of the std type: a value, an expression, a condition or an entry of its twin, or
/// the class or type of a reading.
#[derive(Clone, Debug)]
enum Twist {
    StateValue(usize, Value),
    InputValue(Value),
    VerbSet(usize, usize, TwinExpr),
    ReadingValue(usize, TwinExpr),
    Otherwise(usize, Option<Value>),
    When(usize, Vec<Condition>),
    DropVerbEntry(usize),
    DropReadingEntry(usize),
    RepeatReadingEntry(usize),
    Event(usize),
    WordsOfOutput(Vec<&'static str>),
}

impl Twist {
    fn apply(self, supply: &mut DeviceType) {
        let twin = twin_mut(supply);
        match self {
            Twist::StateValue(at, value) => {
                if let Some(var) = twin.state.get_mut(at) {
                    var.initial = value;
                }
            }
            Twist::InputValue(value) => {
                if let Some(var) = twin.inputs.get_mut(0) {
                    var.initial = value;
                }
            }
            Twist::VerbSet(at, entry, expr) => {
                if let Some(set) = twin
                    .verbs
                    .get_mut(at)
                    .and_then(|verb| verb.set.get_mut(entry))
                {
                    set.1 = expr;
                }
            }
            Twist::ReadingValue(at, expr) => {
                if let Some(value) = twin
                    .readings
                    .get_mut(at)
                    .and_then(|reading| reading.values.get_mut(0))
                {
                    value.1 = expr;
                }
            }
            Twist::Otherwise(at, otherwise) => {
                if let Some(reading) = twin.readings.get_mut(at) {
                    reading.otherwise = otherwise;
                }
            }
            Twist::When(at, when) => {
                if let Some(reading) = twin.readings.get_mut(at) {
                    reading.when = when;
                }
            }
            Twist::DropVerbEntry(at) => {
                if at < twin.verbs.len() {
                    twin.verbs.remove(at);
                }
            }
            Twist::DropReadingEntry(at) => {
                if at < twin.readings.len() {
                    twin.readings.remove(at);
                }
            }
            Twist::RepeatReadingEntry(at) => {
                if let Some(reading) = twin.readings.get(at).cloned() {
                    twin.readings.push(reading);
                }
            }
            Twist::Event(at) => {
                if let Some(reading) = supply.readings.get_mut(at) {
                    reading.class = ReadingClass::Event;
                }
            }
            Twist::WordsOfOutput(words) => {
                if let Some(field) = supply
                    .readings
                    .get_mut(3)
                    .and_then(|reading| reading.fields.get_mut(0))
                {
                    field.value_type = ValueType::Enum(words.into_iter().map(name).collect());
                }
            }
        }
    }
}

fn twist() -> impl Strategy<Value = Twist> {
    let twin_when = vec(
        (var_text(), test_of()).prop_map(|(var, test)| Condition {
            range: ByteRange { start: 0, end: 0 },
            left: Operand::Bare(spanned(name(var))),
            test,
        }),
        0..2,
    );
    let values = prop_oneof![
        (0..3usize, any_value()).prop_map(|(at, value)| Twist::StateValue(at, value)),
        any_value().prop_map(Twist::InputValue),
        (0..3usize, 0..2usize, any_twin_expr())
            .prop_map(|(at, entry, expr)| Twist::VerbSet(at, entry, expr)),
        (0..4usize, any_twin_expr()).prop_map(|(at, expr)| Twist::ReadingValue(at, expr)),
        (0..4usize, option::of(any_value())).prop_map(|(at, value)| Twist::Otherwise(at, value)),
        (0..4usize, twin_when).prop_map(|(at, when)| Twist::When(at, when)),
    ];
    let entries = prop_oneof![
        (0..3usize).prop_map(Twist::DropVerbEntry),
        (0..4usize).prop_map(Twist::DropReadingEntry),
        (0..4usize).prop_map(Twist::RepeatReadingEntry),
        (0..4usize).prop_map(Twist::Event),
        vec(word_text(), 0..3).prop_map(Twist::WordsOfOutput),
    ];
    prop_oneof![3 => values, 1 => entries]
}

fn any_supply() -> impl Strategy<Value = DeviceType> {
    prop_oneof![
        2 => Just(supply_v1()),
        3 => vec(twist(), 1..3).prop_map(|twists| {
            let mut supply = supply_v1();
            for twist in twists {
                twist.apply(&mut supply);
            }
            supply
        }),
    ]
}

/// Any call: a role the world has or not, any member, any arguments, any step of the clock.
fn raw_call() -> impl Strategy<Value = Call> {
    let member = select(vec![
        "set", "on", "off", "voltage", "current", "setpoint", "output", "trip", "erase",
    ]);
    let args = vec(
        (
            select(vec!["voltage", "limit", "ramp", "output"]),
            any_value(),
        ),
        0..3,
    );
    prop_oneof![
        4 => (role_text(), member, args)
            .prop_map(|(role, member, args)| Call::Member(Member { role, member, args })),
        2 => plain_call(),
        1 => (1..=3 * P).prop_map(Call::Back),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]

    /// Guarantee 2: the same calls on two worlds built alike give the same answers and the same
    /// worlds, call after call.
    #[test]
    fn the_same_calls_give_the_same_answers_and_worlds(
        model in any_table_model(),
        calls in vec(any_call(), 0..40),
    ) {
        let mut first = table_world(model.as_ref())?;
        let mut second = table_world(model.as_ref())?;
        prop_assert_eq!(&first, &second);
        for call in &calls {
            let answer = run(&mut first, call);
            prop_assert_eq!(&run(&mut second, call), &answer, "{:?}", call);
            prop_assert_eq!(&first, &second, "after {:?}", call);
        }
    }

    /// Guarantee 4: after any calls, advancing to `a` and then to `b` gives the world that
    /// advancing to `b` gives (`a <= b`).
    #[test]
    fn advancing_in_two_steps_gives_the_world_of_one_advance(
        model in table_model(),
        calls in vec(plain_call(), 0..30),
        first_step in step(),
        second_step in step(),
    ) {
        let mut world = table_world(model.as_ref())?;
        for call in &calls {
            run_checked(&mut world, call)?;
        }
        let a = Nanos(world.now().0 + first_step);
        let b = Nanos(a.0 + second_step);
        let mut stepped = world.clone();
        prop_assert_eq!(stepped.advance(a), Ok(a));
        prop_assert_eq!(stepped.advance(b), Ok(b));
        let mut once = world;
        prop_assert_eq!(once.advance(b), Ok(b));
        prop_assert_eq!(&stepped, &once);
        for reading in ["voltage", "current", "setpoint", "output"] {
            prop_assert_eq!(
                stepped.invoke(&name("main"), &name(reading), &[]),
                once.invoke(&name("main"), &name(reading), &[])
            );
        }
    }

    /// Guarantee 5: a reading, `Unsupported`, `Rejected` and every error leave the world as it
    /// was, among them the verb and the advance that cannot be settled (table 13.5, rows 23 and
    /// 24) and an advance back.
    #[test]
    fn readings_refusals_and_errors_leave_the_world_as_it_was(
        model in any_table_model(),
        calls in vec(any_call(), 0..40),
    ) {
        let mut world = table_world(model.as_ref())?;
        for call in &calls {
            run_checked(&mut world, call)?;
        }
    }

    /// Guarantee 7: no type, model or call makes the world panic, also when built by hand at
    /// random; building twice gives the same answer, and any call of a world that was built
    /// keeps the rules of every answer.
    #[test]
    fn no_type_model_or_call_makes_the_world_panic(
        supply in any_supply(),
        roles in select(vec![vec!["main"], vec!["main", "aux"], Vec::new()]),
        model in any_model(),
        calls in vec(raw_call(), 0..30),
    ) {
        let plain = supply_v1();
        let names: Vec<Name> = roles.iter().map(|role| name(role)).collect();
        let roles: Vec<SimRole<'_>> = names
            .iter()
            .map(|role| SimRole {
                role,
                device_type: if role.as_str() == "main" { &supply } else { &plain },
            })
            .collect();
        let units = UnitTable::product();
        let built = World::new(&roles, model.as_ref(), &units);
        prop_assert_eq!(&World::new(&roles, model.as_ref(), &units), &built);
        if let Ok(mut world) = built {
            for call in &calls {
                let (_before, _answer) = run_any(&mut world, call)?;
            }
        }
    }
}
