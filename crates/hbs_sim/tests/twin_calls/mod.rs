//! The calls of contract 24 on hand-built twins (`docs/interfaces/hbs_sim.md` 3.1 and 5.5;
//! annex B D-3.5, items 1, 2 and 4) that the reference tables do not show: variables of an
//! integer, a truth value and a text; a verb's expressions all on the state before it, also
//! for `put` and `emit`; a `put` the later of which wins at one key; a value a table does not
//! take refused when it is written; an event field without a value left out; blocks of one
//! instant in the order they were scheduled; the keys of a quantity table compared by number.

use hbs_bench::RuleEffect;
use hbs_bench::fixtures::{rule, sim_model};
use hbs_catalog::fixtures::{std_console_v1, std_debugger_v1, std_relay_v1, twin_var};
use hbs_catalog::{DeviceType, TwinEmit, TwinExpr, TwinLater, TwinPut, TwinTable, TwinVerb};
use hbs_schema::fixtures::{millis, name, volts};
use hbs_schema::{Dimension, Nanos, Spanned, UnitTable, Value, ValueType};
use hbs_script::CompareOp;
use hbs_script::fixtures::{compare, condition, text as written_text, word as written_word};
use hbs_sim::SimError;

use crate::support::twin_mut;
use crate::support_s2::{
    MS, addr, advance, amount, build, built, call, done, event, int, one, pending, read, read_one,
    text, value, word,
};

fn entry(verb: &str) -> TwinVerb {
    TwinVerb {
        verb: name(verb),
        set: Vec::new(),
        put: Vec::new(),
        emit: Vec::new(),
        later: Vec::new(),
    }
}

fn literal(given: Value) -> TwinExpr {
    TwinExpr::Literal(given)
}

fn param(text: &str) -> TwinExpr {
    TwinExpr::Param(name(text))
}

fn var(text: &str) -> TwinExpr {
    TwinExpr::Var(name(text))
}

fn masked(value: TwinExpr, mask: TwinExpr) -> TwinExpr {
    TwinExpr::Masked {
        value: Box::new(value),
        mask: Box::new(mask),
    }
}

fn lookup(table: &str, key: TwinExpr) -> TwinExpr {
    TwinExpr::Lookup {
        table: name(table),
        key: Box::new(key),
    }
}

fn entry_of<'a>(kind: &'a mut DeviceType, verb: &str) -> &'a mut TwinVerb {
    let twin = twin_mut(kind);
    if twin.verbs.iter().all(|entry| entry.verb.as_str() != verb) {
        twin.verbs.push(entry(verb));
    }
    match twin
        .verbs
        .iter_mut()
        .find(|entry| entry.verb.as_str() == verb)
    {
        Some(found) => found,
        None => panic!("no entry {verb}"),
    }
}

fn reading_of<'a>(kind: &'a mut DeviceType, reading: &str) -> &'a mut hbs_catalog::TwinReading {
    match twin_mut(kind)
        .readings
        .iter_mut()
        .find(|entry| entry.reading.as_str() == reading)
    {
        Some(found) => found,
        None => panic!("no entry {reading}"),
    }
}

/// The console twin whose `state` reads `open` exactly when `condition` holds.
fn console_open_when(condition: hbs_script::Condition) -> DeviceType {
    let mut console = std_console_v1();
    let state = reading_of(&mut console, "state");
    state.when = vec![condition];
    state.values = vec![(name("state"), literal(word("open")))];
    state.otherwise = Some(word("closed"));
    console
}

/// Section 3.1: a truth value is a variable's kind. `set_dtr(level)` keeps the level in `dtr`,
/// and the console reads `open` while `dtr == true`.
#[test]
fn a_truth_value_variable_takes_the_argument_and_is_tested() {
    let mut console = console_open_when(condition(
        "dtr == true",
        &["dtr"],
        compare(CompareOp::Eq, written_word("true")),
    ));
    twin_mut(&mut console)
        .state
        .push(twin_var(name("dtr"), Value::Bool(false)));
    entry_of(&mut console, "set_dtr").set = vec![(name("dtr"), param("level"))];
    let mut world = one("uart", console);
    assert_eq!(read_one(&mut world, "uart", "state", &[]), word("closed"));
    done(
        &mut world,
        "uart",
        "set_dtr",
        &[("level", Value::Bool(true))],
    );
    assert_eq!(read_one(&mut world, "uart", "state", &[]), word("open"));
    done(
        &mut world,
        "uart",
        "set_dtr",
        &[("level", Value::Bool(false))],
    );
    assert_eq!(read_one(&mut world, "uart", "state", &[]), word("closed"));
}

/// Section 3.1: a text is a variable's kind. `send(text)` keeps the text, compared by its
/// bytes, and the event of `send` carries the text kept before the call (section 5.5, item 3:
/// every expression on the state before the verb).
#[test]
fn a_text_variable_is_compared_by_its_bytes_and_events_see_the_state_before() {
    let mut console = console_open_when(condition(
        "last == \"go\"",
        &["last"],
        compare(CompareOp::Eq, written_text("\"go\"", "go")),
    ));
    twin_mut(&mut console)
        .state
        .push(twin_var(name("last"), text("none")));
    let send = entry_of(&mut console, "send");
    send.set = vec![(name("last"), param("text"))];
    send.emit = vec![TwinEmit {
        reading: name("line"),
        fields: vec![(name("text"), var("last"))],
    }];
    let mut world = one("uart", console);
    done(&mut world, "uart", "send", &[("text", text("go"))]);
    assert_eq!(read_one(&mut world, "uart", "state", &[]), word("open"));
    done(&mut world, "uart", "send", &[("text", text("Go"))]);
    assert_eq!(read_one(&mut world, "uart", "state", &[]), word("closed"));
    let line = |said: &str| event("uart", "line", vec![("text", text(said))], 0);
    assert_eq!(pending(&world), [line("none"), line("go")]);
}

/// The debugger twin with an integer variable `count`, read by `reg` as `count & {mask}`; `step`
/// writes the symbol `count` from the variable before it sets the variable to 5 (section 5.5,
/// item 3: the `put` sees the state before the verb).
fn debugger_counting() -> DeviceType {
    let mut debugger = std_debugger_v1();
    twin_mut(&mut debugger)
        .state
        .push(twin_var(name("count"), Value::Int(0)));
    let step = entry_of(&mut debugger, "step");
    step.set = vec![(name("count"), literal(Value::Int(5)))];
    step.put = vec![TwinPut {
        table: name("symbol"),
        key: literal(text("count")),
        value: var("count"),
    }];
    twin_mut(&mut debugger)
        .readings
        .push(hbs_catalog::TwinReading {
            reading: name("reg"),
            when: Vec::new(),
            values: vec![(name("reg"), masked(var("count"), param("mask")))],
            cases: Vec::new(),
            otherwise: None,
        });
    debugger
}

/// Section 3.1: an integer is a variable's kind, masked like any integer; a verb's `put` is
/// computed on the state before the verb.
#[test]
fn an_integer_variable_and_a_put_on_the_state_before_the_verb() {
    let mut world = one("probe", debugger_counting());
    let reg = |world: &mut hbs_sim::World| {
        read_one(
            world,
            "probe",
            "reg",
            &[("name", text("r0")), ("mask", int(0b110))],
        )
    };
    let symbol =
        |world: &mut hbs_sim::World| read(world, "probe", "var", &[("name", text("count"))]);
    assert_eq!(reg(&mut world), int(0));
    assert_eq!(symbol(&mut world), []);
    done(&mut world, "probe", "step", &[]);
    assert_eq!(reg(&mut world), int(5 & 0b110));
    assert_eq!(
        symbol(&mut world),
        [value("var", int(0), hbs_schema::Origin::Measured)]
    );
    done(&mut world, "probe", "step", &[]);
    assert_eq!(
        symbol(&mut world),
        [value("var", int(5), hbs_schema::Origin::Measured)]
    );
}

/// Section 5.5, item 3: a verb's `put` writes its table, and of two writes of one key the later
/// in the list stays. The written value is then what the reading answers.
#[test]
fn a_put_writes_its_table_and_the_later_write_of_a_key_stays() {
    let mut debugger = std_debugger_v1();
    entry_of(&mut debugger, "write32").put = vec![
        TwinPut {
            table: name("memory"),
            key: param("addr"),
            value: param("value"),
        },
        TwinPut {
            table: name("memory"),
            key: param("addr"),
            value: masked(param("value"), literal(Value::Int(0xFF))),
        },
    ];
    let mut world = one("probe", debugger);
    done(
        &mut world,
        "probe",
        "write32",
        &[("addr", addr(0x100)), ("value", int(0x1234))],
    );
    let read32 = |world: &mut hbs_sim::World, at: u64| {
        read(
            world,
            "probe",
            "read32",
            &[("addr", addr(at)), ("mask", int(0xFFFF_FFFF))],
        )
    };
    assert_eq!(
        read32(&mut world, 0x100),
        [value("read32", int(0x34), hbs_schema::Origin::Measured)]
    );
    assert_eq!(read32(&mut world, 0x104), []);
}

/// Section 5.5, item 3: a value written into a table must be of its type. A word variable
/// outside the table's words is refused when it is written: an error, and the world as it was.
#[test]
fn a_value_the_table_does_not_take_is_refused_when_it_is_written() {
    let mut debugger = std_debugger_v1();
    twin_mut(&mut debugger).tables.push(TwinTable {
        name: name("modes"),
        key: ValueType::Text,
        value: ValueType::Enum(vec![name("halt"), name("run")]),
    });
    entry_of(&mut debugger, "disconnect").put = vec![TwinPut {
        table: name("modes"),
        key: literal(text("last")),
        value: var("state"),
    }];
    let mut world = one("probe", debugger);
    let before = world.clone();
    assert_eq!(
        call(&mut world, "probe", "disconnect", &[]),
        Err(SimError::Mismatch {
            role: name("probe"),
            name: name("modes"),
        })
    );
    assert_eq!(world, before);
}

/// Section 5.5, item 4: a field whose table has no entry for the key is left out of the event
/// (never 0); once the model wrote the entry, the field is carried.
#[test]
fn an_event_field_without_a_value_is_left_out() {
    let debugger = || {
        let mut debugger = std_debugger_v1();
        twin_mut(&mut debugger).tables.push(TwinTable {
            name: name("pcs"),
            key: ValueType::Text,
            value: ValueType::Address,
        });
        entry_of(&mut debugger, "halt").emit = vec![TwinEmit {
            reading: name("halted"),
            fields: vec![
                (name("reason"), literal(word("request"))),
                (name("pc"), lookup("pcs", literal(text("pc")))),
            ],
        }];
        debugger
    };
    let mut bare = one("probe", debugger());
    done(&mut bare, "probe", "halt", &[]);
    assert_eq!(
        pending(&bare),
        [event(
            "probe",
            "halted",
            vec![("reason", word("request"))],
            0
        )]
    );
    let written = |text: &str| Spanned {
        value: text.to_owned(),
        range: hbs_text::ByteRange { start: 0, end: 0 },
    };
    let model = sim_model(
        Vec::new(),
        vec![rule(
            Vec::new(),
            Nanos(0),
            vec![RuleEffect::Put {
                role: name("probe"),
                table: name("pcs"),
                key: written("pc"),
                value: written("0x8000"),
            }],
        )],
    );
    let mut world = built(build(
        &[(name("probe"), debugger())],
        Some(&model),
        &UnitTable::product(),
    ));
    done(&mut world, "probe", "halt", &[]);
    assert_eq!(
        pending(&world),
        [event(
            "probe",
            "halted",
            vec![("reason", word("request")), ("pc", addr(0x8000))],
            0
        )]
    );
}

/// Section 3.1 and 6.4: blocks of one instant are applied in the order they were scheduled.
/// Two blocks of one pulse at its width: the later one in the list decides the state; and of
/// two verbs' blocks due at one instant the one scheduled later decides.
#[test]
fn blocks_of_one_instant_apply_in_the_order_they_were_scheduled() {
    let relay = |first: &str, second: &str| {
        let mut relay = std_relay_v1();
        let block = |state: &str| TwinLater {
            after: param("width"),
            set: vec![(name("state"), literal(word(state)))],
            emit: Vec::new(),
        };
        entry_of(&mut relay, "pulse").later = vec![block(first), block(second)];
        relay
    };
    for (first, second) in [("open", "closed"), ("closed", "open")] {
        let mut world = one("ign", relay(first, second));
        done(
            &mut world,
            "ign",
            "pulse",
            &[("width", amount(10, 0, "ms"))],
        );
        advance(&mut world, 10 * MS);
        assert_eq!(read_one(&mut world, "ign", "state", &[]), word(second));
    }

    let mut relay = std_relay_v1();
    entry_of(&mut relay, "close").later = vec![TwinLater {
        after: literal(Value::Quantity(millis(30, 0))),
        set: vec![(name("state"), literal(word("closed")))],
        emit: Vec::new(),
    }];
    let mut world = one("ign", relay);
    done(&mut world, "ign", "close", &[]);
    advance(&mut world, 20 * MS);
    done(
        &mut world,
        "ign",
        "pulse",
        &[("width", amount(10, 0, "ms"))],
    );
    advance(&mut world, 30 * MS);
    assert_eq!(
        read_one(&mut world, "ign", "state", &[]),
        word("open"),
        "the pulse's block was scheduled after the close's"
    );
}

/// The debugger twin with a table `levels` keyed by voltage: `power_on(voltage)` writes 1 at
/// the given voltage, `power_off` writes 2 at `9 V`, and `reg` reads the entry at `9 V`.
fn debugger_with_levels() -> DeviceType {
    let mut debugger = std_debugger_v1();
    twin_mut(&mut debugger).tables.push(TwinTable {
        name: name("levels"),
        key: ValueType::Quantity(Dimension::Voltage),
        value: ValueType::Int,
    });
    entry_of(&mut debugger, "power_on").put = vec![TwinPut {
        table: name("levels"),
        key: param("voltage"),
        value: literal(Value::Int(1)),
    }];
    entry_of(&mut debugger, "power_off").put = vec![TwinPut {
        table: name("levels"),
        key: literal(Value::Quantity(volts(9, 0))),
        value: literal(Value::Int(2)),
    }];
    twin_mut(&mut debugger)
        .readings
        .push(hbs_catalog::TwinReading {
            reading: name("reg"),
            when: Vec::new(),
            values: vec![(
                name("reg"),
                masked(
                    lookup("levels", literal(Value::Quantity(volts(9, 0)))),
                    param("mask"),
                ),
            )],
            cases: Vec::new(),
            otherwise: None,
        });
    debugger
}

/// Section 3.1, "열쇠 하나에 값 하나": the keys of a quantity table are compared by number, as
/// a condition compares quantities (section 16, item 36): `9000 mV` and `9 V` are one key, so
/// the later write replaces the value.
#[test]
fn the_keys_of_a_quantity_table_are_compared_by_number() {
    let mut world = one("probe", debugger_with_levels());
    let reg = |world: &mut hbs_sim::World| {
        read(
            world,
            "probe",
            "reg",
            &[("name", text("r0")), ("mask", int(0xFF))],
        )
    };
    assert_eq!(reg(&mut world), []);
    done(
        &mut world,
        "probe",
        "power_on",
        &[("voltage", amount(9000, 0, "mV"))],
    );
    assert_eq!(
        reg(&mut world),
        [value("reg", int(1), hbs_schema::Origin::Measured)]
    );
    done(&mut world, "probe", "power_off", &[]);
    assert_eq!(
        reg(&mut world),
        [value("reg", int(2), hbs_schema::Origin::Measured)]
    );
}

/// Section 5.5, item 1: a reading's argument that its entry does not read and the type does not
/// require may be left out; one the type requires may not, also when the entry does not read
/// it.
#[test]
fn a_reading_needs_its_required_arguments_and_the_ones_its_entry_reads() {
    let mut world = one("probe", debugger_counting());
    assert_eq!(
        read_one(
            &mut world,
            "probe",
            "reg",
            &[("name", text("r0")), ("mask", int(1))]
        ),
        int(0)
    );
    crate::support_s2::rejected(&mut world, "probe", "reg", &[("mask", int(1))]);
    crate::support_s2::rejected(&mut world, "probe", "reg", &[("name", text("r0"))]);
}

/// Annex B D-3.5, item 1: a variable's kind does not change: a model start value of another
/// kind is refused, of the same kind taken.
#[test]
fn a_start_value_of_the_model_keeps_the_kind_of_its_variable() {
    let model = |given: Value| {
        sim_model(
            vec![hbs_bench::fixtures::initial_state(
                name("probe"),
                vec![(name("count"), given)],
            )],
            Vec::new(),
        )
    };
    let built_with = |given: Value| {
        build(
            &[(name("probe"), debugger_counting())],
            Some(&model(given)),
            &UnitTable::product(),
        )
    };
    let mut world = built(built_with(Value::Int(6)));
    assert_eq!(
        read_one(
            &mut world,
            "probe",
            "reg",
            &[("name", text("r0")), ("mask", int(0xFF))]
        ),
        int(6)
    );
    assert_eq!(
        built_with(word("six")).err(),
        Some(SimError::Mismatch {
            role: name("probe"),
            name: name("count"),
        })
    );
}
