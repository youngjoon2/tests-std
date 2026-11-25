//! The conditions of contract 24 (`docs/interfaces/hbs_sim.md` 7.3): a model condition reads
//! its reading with its arguments; integers and addresses compare by number, a text and bytes
//! by their bytes; a field without a value makes no test hold; a model condition over a word
//! its field declares "not known" holds for no test, while a twin condition, which reads a
//! variable, knows no such word; an integer variable is tested in a twin.

use hbs_bench::RuleEffect;
use hbs_bench::fixtures::{initial_state, rule, sim_ecu_a, sim_model};
use hbs_catalog::fixtures::{
    reading as declared_reading, reading_field, std_debugger_v1, std_supply_v1, twin_var,
};
use hbs_catalog::{DeviceType, ReadingClass, TwinEmit, TwinExpr, TwinReading, TwinRule};
use hbs_schema::fixtures::name;
use hbs_schema::{Nanos, Origin, Spanned, UnitTable, Value, ValueType};
use hbs_script::fixtures::{
    bytes as written_bytes, compare, condition, condition_of, in_range, integer, number,
    reading as reading_source, text as written_text, word as written_word,
};
use hbs_script::{CompareOp, Condition, Radix};

use crate::support::twin_mut;
use crate::support_s2::{
    MS, addr, advance, amount, build, built, done, event, frame_123, frame_700, int, path, pending,
    read_one, roles_e, text, word,
};

fn written(text: &str) -> Spanned<String> {
    Spanned {
        value: text.to_owned(),
        range: hbs_text::ByteRange { start: 0, end: 0 },
    }
}

/// `emit = { role = "probe", halted = { reason = "<reason>", pc = "<pc>" } }`.
fn halted_effect(reason: &str, pc: &str) -> RuleEffect {
    RuleEffect::Emit {
        role: name("probe"),
        reading: name("halted"),
        fields: vec![
            (Some(name("reason")), written(reason)),
            (Some(name("pc")), written(pc)),
        ],
    }
}

/// `probe.halted{reason = <reason>, pc = <pc>} @at`.
fn halted_event(reason: &str, pc: u64, at: u64) -> hbs_sim::TwinEvent {
    event(
        "probe",
        "halted",
        vec![("reason", word(reason)), ("pc", addr(pc))],
        at,
    )
}

/// `probe.var name="<symbol>" <op> <n>`.
fn symbol_is(symbol: &str, op: CompareOp, value: i128) -> Condition {
    let op_text = match op {
        CompareOp::Eq => "==",
        CompareOp::Ne => "!=",
        _ => panic!("only == and != here"),
    };
    let quoted = format!("\"{symbol}\"");
    let value_text = value.to_string();
    condition_of(
        &format!("probe.var name={quoted} {op_text} {value_text}"),
        reading_source(
            &["probe", "var"],
            vec![("name", written_text(&quoted, symbol))],
        ),
        compare(op, number(&value_text, value, 0)),
    )
}

/// Section 7.3: a model condition with reading arguments reads the reading with them. In S2,
/// `boot_state` becomes 3 at 500 ms (`M6`); a rule on `probe.var name="boot_state" == 3`
/// becomes active in the round after that write. A symbol nobody writes has no value, so
/// neither `== 0` nor `!= 0` holds on it.
#[test]
fn a_model_condition_reads_its_reading_with_its_arguments() {
    let mut model = sim_ecu_a();
    model.rules.push(rule(
        vec![symbol_is("boot_state", CompareOp::Eq, 3)],
        Nanos(0),
        vec![halted_effect("breakpoint", "1")],
    ));
    model.rules.push(rule(
        vec![symbol_is("never", CompareOp::Eq, 0)],
        Nanos(0),
        vec![halted_effect("fault", "2")],
    ));
    model.rules.push(rule(
        vec![symbol_is("never", CompareOp::Ne, 0)],
        Nanos(0),
        vec![halted_effect("fault", "3")],
    ));
    let mut world = built(build(&roles_e(), Some(&model), &UnitTable::product()));
    done(
        &mut world,
        "main",
        "set",
        &[
            ("voltage", amount(12, 0, "V")),
            ("limit", amount(2, 0, "A")),
        ],
    );
    done(&mut world, "main", "on", &[]);
    done(&mut world, "probe", "connect", &[]);
    done(
        &mut world,
        "probe",
        "load",
        &[("image", path("app.elf")), ("verify", Value::Bool(true))],
    );
    done(&mut world, "probe", "go", &[]);
    advance(&mut world, 500 * MS - 1);
    assert_eq!(pending(&world), [frame_700(0), frame_123(100 * MS)]);
    advance(&mut world, 500 * MS);
    assert_eq!(
        pending(&world),
        [
            frame_700(0),
            frame_123(100 * MS),
            halted_event("breakpoint", 1, 500 * MS)
        ]
    );
}

/// The debugger type with three levels whose twin entries give an address, a text and bytes.
fn debugger_with_levels() -> DeviceType {
    let mut debugger = std_debugger_v1();
    for (reading, value_type, given) in [
        ("pc_now", ValueType::Address, Value::Address(0x8000)),
        ("label", ValueType::Text, Value::Text("boot".to_owned())),
        ("sig", ValueType::Bytes, Value::Bytes(vec![0x01, 0x02])),
    ] {
        debugger.readings.push(declared_reading(
            name(reading),
            ReadingClass::Level,
            Origin::Measured,
            vec![reading_field(name(reading), value_type)],
        ));
        twin_mut(&mut debugger).readings.push(TwinReading {
            reading: name(reading),
            when: Vec::new(),
            values: vec![(name(reading), TwinExpr::Literal(given))],
            cases: Vec::new(),
            otherwise: None,
        });
    }
    debugger
}

/// Section 7.3: an address compares by number with the six comparisons and `in`; a text and
/// bytes take `==` and `!=` and compare by their bytes. Each holding rule produces its event at
/// the start, in rule order; the others produce none.
#[test]
fn addresses_compare_by_number_texts_and_bytes_by_their_bytes() {
    let hex = |text: &str, value: i128| integer(text, value, Radix::Hex);
    let rules = vec![
        (
            condition(
                "probe.pc_now >= 0x8000",
                &["probe", "pc_now"],
                compare(CompareOp::Ge, hex("0x8000", 0x8000)),
            ),
            "1",
        ),
        (
            condition(
                "probe.pc_now < 0x100",
                &["probe", "pc_now"],
                compare(CompareOp::Lt, hex("0x100", 0x100)),
            ),
            "2",
        ),
        (
            condition(
                "probe.pc_now in 0x7000 .. 0x9000",
                &["probe", "pc_now"],
                in_range(hex("0x7000", 0x7000), hex("0x9000", 0x9000)),
            ),
            "3",
        ),
        (
            condition(
                "probe.label == \"boot\"",
                &["probe", "label"],
                compare(CompareOp::Eq, written_text("\"boot\"", "boot")),
            ),
            "4",
        ),
        (
            condition(
                "probe.label != \"boot\"",
                &["probe", "label"],
                compare(CompareOp::Ne, written_text("\"boot\"", "boot")),
            ),
            "5",
        ),
        (
            condition(
                "probe.label == \"Boot\"",
                &["probe", "label"],
                compare(CompareOp::Eq, written_text("\"Boot\"", "Boot")),
            ),
            "6",
        ),
        (
            condition(
                "probe.sig == hex\"0102\"",
                &["probe", "sig"],
                compare(CompareOp::Eq, written_bytes("hex\"0102\"", &[0x01, 0x02])),
            ),
            "7",
        ),
        (
            condition(
                "probe.sig != hex\"01\"",
                &["probe", "sig"],
                compare(CompareOp::Ne, written_bytes("hex\"01\"", &[0x01])),
            ),
            "8",
        ),
    ];
    let model = sim_model(
        Vec::new(),
        rules
            .into_iter()
            .map(|(when, pc)| rule(vec![when], Nanos(0), vec![halted_effect("breakpoint", pc)]))
            .collect(),
    );
    let world = built(build(
        &[(name("probe"), debugger_with_levels())],
        Some(&model),
        &UnitTable::product(),
    ));
    let held: Vec<u64> = pending(&world)
        .iter()
        .filter_map(|event| match event.fields.as_slice() {
            [_, pc] => match pc.value {
                Value::Address(pc) => Some(pc),
                _ => None,
            },
            _ => None,
        })
        .collect();
    assert_eq!(held, [1, 3, 4, 7, 8]);
}

/// Section 7.3: an address is not below 0, and a text takes no order: such conditions are
/// refused when the world is built.
#[test]
fn an_address_below_zero_and_an_order_of_texts_are_refused() {
    let refused = |when: Condition| {
        build(
            &[(name("probe"), debugger_with_levels())],
            Some(&sim_model(
                Vec::new(),
                vec![rule(vec![when], Nanos(0), vec![halted_effect("step", "1")])],
            )),
            &UnitTable::product(),
        )
        .err()
    };
    let mismatch = |field: &str| {
        Some(hbs_sim::SimError::Mismatch {
            role: name("probe"),
            name: name(field),
        })
    };
    assert_eq!(
        refused(condition(
            "probe.pc_now > -1",
            &["probe", "pc_now"],
            compare(CompareOp::Gt, number("-1", -1, 0)),
        )),
        mismatch("pc_now")
    );
    assert_eq!(
        refused(condition(
            "probe.label < \"b\"",
            &["probe", "label"],
            compare(CompareOp::Lt, written_text("\"b\"", "b")),
        )),
        mismatch("label")
    );
    assert_eq!(
        refused(condition(
            "probe.sig == \"x\"",
            &["probe", "sig"],
            compare(CompareOp::Eq, written_text("\"x\"", "x")),
        )),
        mismatch("sig"),
        "bytes are no text"
    );
}

/// `emit = { role = "main", trip = "ovp" }`.
fn trip_ovp() -> RuleEffect {
    RuleEffect::Emit {
        role: name("main"),
        reading: name("trip"),
        fields: vec![(None, written("ovp"))],
    }
}

/// The world `[main: supply]` with `main`'s output starting at `start` and a model rule on the
/// output with this test, producing `trip{cause = ovp}`.
fn supply_starting(start: &str, when: Condition, kind: DeviceType) -> hbs_sim::World {
    let model = sim_model(
        vec![initial_state(
            name("main"),
            vec![(name("output"), word(start))],
        )],
        vec![rule(vec![when], Nanos(0), vec![trip_ovp()])],
    );
    built(build(
        &[(name("main"), kind)],
        Some(&model),
        &UnitTable::product(),
    ))
}

fn output_test(text: &str, op: CompareOp, value: &str) -> Condition {
    condition(text, &["main", "output"], compare(op, written_word(value)))
}

/// Section 7.3, "모름" 낱말: the supply's `output` declares `unknown` "not known". A model
/// condition over it holds for no test: neither `!= on` nor `== unknown`. Over `off`, `!= on`
/// holds.
#[test]
fn a_model_condition_over_a_not_known_word_holds_for_no_test() {
    let not_on = || output_test("main.output != on", CompareOp::Ne, "on");
    let world = supply_starting("unknown", not_on(), std_supply_v1());
    assert_eq!(world.pending_events(), 0, "!= on over unknown");
    let world = supply_starting(
        "unknown",
        output_test("main.output == unknown", CompareOp::Eq, "unknown"),
        std_supply_v1(),
    );
    assert_eq!(world.pending_events(), 0, "== unknown over unknown");
    let world = supply_starting("off", not_on(), std_supply_v1());
    assert_eq!(
        pending(&world),
        [event("main", "trip", vec![("cause", word("ovp"))], 0)],
        "!= on over off"
    );
}

/// Section 7.3 and section 16, item 30: a twin condition reads a variable, which declares no
/// "not known" word, so a twin rule on `output != on` holds over `unknown`.
#[test]
fn a_twin_condition_knows_no_not_known_word() {
    let mut supply = std_supply_v1();
    twin_mut(&mut supply).rules = vec![TwinRule {
        when: vec![condition(
            "output != on",
            &["output"],
            compare(CompareOp::Ne, written_word("on")),
        )],
        set: Vec::new(),
        emit: vec![TwinEmit {
            reading: name("trip"),
            fields: vec![(name("cause"), TwinExpr::Literal(word("unknown")))],
        }],
    }];
    let never = output_test("main.output == tripped", CompareOp::Eq, "tripped");
    let world = supply_starting("unknown", never, supply);
    assert_eq!(
        pending(&world),
        [event("main", "trip", vec![("cause", word("unknown"))], 0)]
    );
}

/// Section 7.3: an integer variable takes the six comparisons and `in`, compared by number. The
/// debugger's `reg` answers its mask while `count` is in `2 .. 3`, and 0 otherwise.
#[test]
fn an_integer_variable_is_tested_by_number_in_a_twin() {
    let mut debugger = std_debugger_v1();
    let twin = twin_mut(&mut debugger);
    twin.state.push(twin_var(name("count"), Value::Int(0)));
    twin.verbs.push(hbs_catalog::TwinVerb {
        verb: name("step"),
        set: vec![(name("count"), TwinExpr::Literal(Value::Int(2)))],
        put: Vec::new(),
        emit: Vec::new(),
        later: Vec::new(),
    });
    twin.verbs.push(hbs_catalog::TwinVerb {
        verb: name("break_set"),
        set: vec![(name("count"), TwinExpr::Literal(Value::Int(4)))],
        put: Vec::new(),
        emit: Vec::new(),
        later: Vec::new(),
    });
    twin.readings.push(TwinReading {
        reading: name("reg"),
        when: vec![condition(
            "count in 2 .. 3",
            &["count"],
            in_range(number("2", 2, 0), number("3", 3, 0)),
        )],
        values: vec![(name("reg"), TwinExpr::Param(name("mask")))],
        cases: Vec::new(),
        otherwise: Some(Value::Int(0)),
    });
    let mut world = crate::support_s2::one("probe", debugger);
    let reg = |world: &mut hbs_sim::World| {
        read_one(
            world,
            "probe",
            "reg",
            &[("name", text("r0")), ("mask", int(7))],
        )
    };
    assert_eq!(reg(&mut world), int(0));
    done(&mut world, "probe", "step", &[]);
    assert_eq!(reg(&mut world), int(7));
    done(&mut world, "probe", "break_set", &[("addr", addr(0x10))]);
    assert_eq!(reg(&mut world), int(0));
}
