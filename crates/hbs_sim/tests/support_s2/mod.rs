//! What the tests of contract 24 share: the world `E` of table 13.6 and the one-role worlds of
//! tables 13.12 to 13.14, calls by role, and the values and events the tables write, written by
//! hand from `docs/interfaces/hbs_sim.md` 13.6 ("적는 법").

use hbs_bench::SimModel;
use hbs_bench::fixtures::sim_ecu_a;
use hbs_catalog::DeviceType;
use hbs_catalog::fixtures::{
    std_can_v1, std_console_v1, std_debugger_v1, std_relay_v1, std_supply_v1,
};
use hbs_schema::fixtures::name;
use hbs_schema::{Name, Nanos, Origin, UnitTable, Value};
use hbs_sim::{SimError, SimRole, TwinEvent, TwinReply, TwinValue, World};

use crate::support::quantity;

/// One millisecond in nanoseconds: the tables write `100 ms` for `100 * MS`.
pub const MS: u64 = 1_000_000;

/// The roles of the world `E` in the order of `dut_ecu_a()`: `main: Sp`, `ign: Re`,
/// `probe: De`, `uart: Co`, `bus: Ca`.
pub fn roles_e() -> Vec<(Name, DeviceType)> {
    vec![
        (name("main"), std_supply_v1()),
        (name("ign"), std_relay_v1()),
        (name("probe"), std_debugger_v1()),
        (name("uart"), std_console_v1()),
        (name("bus"), std_can_v1()),
    ]
}

/// `World::new` of these roles, in this order, with the model and the unit table.
pub fn build(
    roles: &[(Name, DeviceType)],
    model: Option<&SimModel>,
    units: &UnitTable,
) -> Result<World, SimError> {
    let sim_roles: Vec<SimRole<'_>> = roles
        .iter()
        .map(|(role, device_type)| SimRole { role, device_type })
        .collect();
    World::new(&sim_roles, model, units)
}

/// A world that must be built.
pub fn built(result: Result<World, SimError>) -> World {
    match result {
        Ok(world) => world,
        Err(error) => panic!("the world cannot be built: {error:?}"),
    }
}

/// The world `E`: the five std twins with the example model `M` and the product unit table.
pub fn world_e() -> World {
    built(build(&roles_e(), Some(&sim_ecu_a()), &UnitTable::product()))
}

/// A world of one role of this type, without a model, with the product unit table.
pub fn one(role: &str, kind: DeviceType) -> World {
    built(build(&[(name(role), kind)], None, &UnitTable::product()))
}

/// `invoke(role, member, args)`.
pub fn call(
    world: &mut World,
    role: &str,
    member: &str,
    args: &[(&str, Value)],
) -> Result<TwinReply, SimError> {
    let args: Vec<(Name, Value)> = args
        .iter()
        .map(|(arg, value)| (name(arg), value.clone()))
        .collect();
    world.invoke(&name(role), &name(member), &args)
}

/// A verb that must answer `Done { [] }`.
pub fn done(world: &mut World, role: &str, member: &str, args: &[(&str, Value)]) {
    assert_eq!(
        call(world, role, member, args),
        Ok(TwinReply::Done { values: Vec::new() }),
        "{role}.{member} {args:?}"
    );
}

/// A call that must answer `Rejected` and change nothing.
pub fn rejected(world: &mut World, role: &str, member: &str, args: &[(&str, Value)]) {
    let before = world.clone();
    let answer = call(world, role, member, args);
    assert!(
        matches!(answer, Ok(TwinReply::Rejected { .. })),
        "{role}.{member} {args:?} answered {answer:?}"
    );
    assert_eq!(*world, before, "{role}.{member} {args:?} changed the world");
}

/// A call that must answer `OutsideRating` (the twin's own rating refuses it, section 2.2) with
/// a text, and change nothing.
pub fn outside_rating(world: &mut World, role: &str, member: &str, args: &[(&str, Value)]) {
    let before = world.clone();
    let answer = call(world, role, member, args);
    assert!(
        matches!(&answer, Ok(TwinReply::OutsideRating { detail }) if !detail.english.is_empty()),
        "{role}.{member} {args:?} answered {answer:?}"
    );
    assert_eq!(*world, before, "{role}.{member} {args:?} changed the world");
}

/// A call that must answer `Unsupported` and change nothing.
pub fn unsupported(world: &mut World, role: &str, member: &str, args: &[(&str, Value)]) {
    let before = world.clone();
    assert_eq!(
        call(world, role, member, args),
        Ok(TwinReply::Unsupported),
        "{role}.{member} {args:?}"
    );
    assert_eq!(*world, before, "{role}.{member} {args:?} changed the world");
}

/// The values a reading answers, or a test failure for any other answer. A reading changes
/// nothing.
pub fn read(world: &mut World, role: &str, member: &str, args: &[(&str, Value)]) -> Vec<TwinValue> {
    let before = world.clone();
    let values = match call(world, role, member, args) {
        Ok(TwinReply::Done { values }) => values,
        other => panic!("{role}.{member} {args:?} answered {other:?}"),
    };
    assert_eq!(
        *world, before,
        "the reading {role}.{member} changed the world"
    );
    values
}

/// The one value of a single-valued reading, whose field has the reading's name.
pub fn read_one(world: &mut World, role: &str, member: &str, args: &[(&str, Value)]) -> Value {
    match read(world, role, member, args).as_slice() {
        [value] => {
            assert_eq!(value.name.as_str(), member, "the field of {role}.{member}");
            value.value.clone()
        }
        other => panic!("{role}.{member} {args:?} answered {other:?}"),
    }
}

/// `advance(Nanos(to))`, which must answer `Ok(Nanos(to))`.
pub fn advance(world: &mut World, to: u64) {
    assert_eq!(world.advance(Nanos(to)), Ok(Nanos(to)), "advance({to})");
}

/// The events waiting, oldest first, without taking them.
pub fn pending(world: &World) -> Vec<TwinEvent> {
    world.clone().take_events(usize::MAX)
}

pub fn addr(value: u64) -> Value {
    Value::Address(value)
}

pub fn int(value: i128) -> Value {
    Value::Int(value)
}

pub fn text(value: &str) -> Value {
    Value::Text(value.to_owned())
}

pub fn path(value: &str) -> Value {
    Value::Path(value.to_owned())
}

pub fn bytes(value: &[u8]) -> Value {
    Value::Bytes(value.to_vec())
}

pub fn word(value: &str) -> Value {
    Value::Word(name(value))
}

/// `mantissa / 10^scale` in the unit of the product table with this symbol, as a value.
pub fn amount(mantissa: i128, scale: u8, symbol: &str) -> Value {
    Value::Quantity(quantity(mantissa, scale, symbol))
}

pub fn value(field: &str, value: Value, origin: Origin) -> TwinValue {
    TwinValue {
        name: name(field),
        value,
        origin,
    }
}

/// An event `role.reading{fields} @at` with the origin `measured`, as `line`, `frame`, `halted`,
/// `trip` and `alarm` declare it. The fields are written in the type's order.
pub fn event(role: &str, reading: &str, fields: Vec<(&str, Value)>, at: u64) -> TwinEvent {
    TwinEvent {
        role: name(role),
        reading: name(reading),
        at: Nanos(at),
        fields: fields
            .into_iter()
            .map(|(field, given)| value(field, given, Origin::Measured))
            .collect(),
    }
}

/// `bus.frame{id = 0x700, data = hex"01", dlc = 1} @at` (`M7`).
pub fn frame_700(at: u64) -> TwinEvent {
    event(
        "bus",
        "frame",
        vec![
            ("id", int(0x700)),
            ("data", bytes(&[0x01])),
            ("dlc", int(1)),
        ],
        at,
    )
}

/// `bus.frame{id = 0x123, data = hex"0102", dlc = 2} @at` (`M8`).
pub fn frame_123(at: u64) -> TwinEvent {
    event(
        "bus",
        "frame",
        vec![
            ("id", int(0x123)),
            ("data", bytes(&[0x01, 0x02])),
            ("dlc", int(2)),
        ],
        at,
    )
}

/// `uart.line{text = "BOOT OK"} @at` (`M1`, `M2`).
pub fn boot_line(at: u64) -> TwinEvent {
    event("uart", "line", vec![("text", text("BOOT OK"))], at)
}

/// `main.trip{cause = ocp} @at` (`T`).
pub fn trip(at: u64) -> TwinEvent {
    event("main", "trip", vec![("cause", word("ocp"))], at)
}

/// `probe.halted{reason = request} @at`: `pc` is not carried.
pub fn halted(at: u64) -> TwinEvent {
    event("probe", "halted", vec![("reason", word("request"))], at)
}
