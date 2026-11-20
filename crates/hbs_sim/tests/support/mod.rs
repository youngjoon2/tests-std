//! What the tests of the world share: the world of the reference tables, the calls they make
//! and the values they expect, written by hand from `docs/interfaces/hbs_sim.md` section 13
//! ("적는 법").

use hbs_bench::SimModel;
use hbs_bench::fixtures::{sim_board_a, sim_board_a_foreign};
use hbs_catalog::fixtures::supply_v1;
use hbs_catalog::{DeviceType, Twin};
use hbs_schema::fixtures::{amps, decimal, name, unit, volts};
use hbs_schema::{Name, Nanos, Origin, Quantity, UnitTable, Value};
use hbs_sim::{SimError, SimRole, TwinReply, TwinValue, World};

/// `p` of the tables: 100 ms in nanoseconds.
pub const P: u64 = 100_000_000;

/// The twin of a type that has one. Every stage-1 type has one; contract 24 made the member
/// optional (`twin = "none"`).
pub fn twin_of(kind: &DeviceType) -> &Twin {
    kind.twin
        .as_ref()
        .unwrap_or_else(|| panic!("{:?} has no twin", kind.id))
}

/// The twin of a type that has one, to change it.
pub fn twin_mut(kind: &mut DeviceType) -> &mut Twin {
    let id = kind.id.clone();
    kind.twin
        .as_mut()
        .unwrap_or_else(|| panic!("{id:?} has no twin"))
}

/// The model a world of the tables is built with.
#[derive(Clone, Copy, Debug)]
pub enum Model {
    /// `sim_board_a()`.
    A,
    /// `sim_board_a_foreign()`.
    F,
    /// No model.
    Without,
}

impl Model {
    pub fn model(self) -> Option<SimModel> {
        match self {
            Model::A => Some(sim_board_a()),
            Model::F => Some(sim_board_a_foreign()),
            Model::Without => None,
        }
    }
}

/// `mantissa / 10^scale` in the unit of the product table with this symbol.
pub fn quantity(mantissa: i128, scale: u8, symbol: &str) -> Quantity {
    Quantity {
        value: decimal(mantissa, scale),
        unit: unit(symbol),
    }
}

pub fn word(text: &str) -> Value {
    Value::Word(name(text))
}

/// `World::new(&[SimRole { role: main, device_type }], model, &UnitTable::product())`.
pub fn build_with(device_type: &DeviceType, model: Option<&SimModel>) -> Result<World, SimError> {
    let main = name("main");
    World::new(
        &[SimRole {
            role: &main,
            device_type,
        }],
        model,
        &UnitTable::product(),
    )
}

/// The world of the tables: `main` of type `supply_v1()`, with the model, or a test failure
/// when it cannot be built.
pub fn world(model: Model) -> World {
    match build_with(&supply_v1(), model.model().as_ref()) {
        Ok(world) => world,
        Err(error) => panic!("the world of {model:?} cannot be built: {error:?}"),
    }
}

/// `invoke(main, member, args)`.
pub fn invoke(
    world: &mut World,
    member: &str,
    args: &[(&str, Value)],
) -> Result<TwinReply, SimError> {
    let args: Vec<(Name, Value)> = args
        .iter()
        .map(|(arg, value)| (name(arg), value.clone()))
        .collect();
    world.invoke(&name("main"), &name(member), &args)
}

/// `invoke(main, member, [])`.
pub fn call(world: &mut World, member: &str) -> Result<TwinReply, SimError> {
    invoke(world, member, &[])
}

/// `set(voltage, limit)`: `invoke(main, set, [(voltage, ..), (limit, ..)])`.
pub fn set(world: &mut World, voltage: Quantity, limit: Quantity) -> Result<TwinReply, SimError> {
    invoke(
        world,
        "set",
        &[
            ("voltage", Value::Quantity(voltage)),
            ("limit", Value::Quantity(limit)),
        ],
    )
}

/// The answer of a verb: done, with no value.
pub fn done() -> Result<TwinReply, SimError> {
    Ok(TwinReply::Done { values: Vec::new() })
}

/// A verb that must answer `Done { [] }`.
pub fn verb(world: &mut World, member: &str) {
    assert_eq!(call(world, member), done(), "the verb `{member}`");
}

/// `set(12 V, 2 A)`, which must answer `Done { [] }`.
pub fn set_12_volts(world: &mut World) {
    assert_eq!(
        set(world, volts(12, 0), amps(2, 0)),
        done(),
        "set(12 V, 2 A)"
    );
}

/// The values a reading answers, or a test failure for any other answer.
pub fn read(world: &mut World, reading: &str) -> Vec<TwinValue> {
    match call(world, reading) {
        Ok(TwinReply::Done { values }) => values,
        other => panic!("the reading `{reading}` answered {other:?}"),
    }
}

/// The one value of a single-valued reading.
pub fn read_one(world: &mut World, reading: &str) -> Value {
    match read(world, reading).as_slice() {
        [value] => {
            assert_eq!(value.name.as_str(), reading, "the field of `{reading}`");
            value.value.clone()
        }
        other => panic!("the reading `{reading}` answered {other:?}"),
    }
}

/// The `current` reading, which must answer this quantity.
pub fn assert_current(world: &mut World, expected: Quantity, at: &str) {
    assert_eq!(
        read_one(world, "current"),
        Value::Quantity(expected),
        "current {at}"
    );
}

/// The `voltage` reading, which must answer this quantity.
pub fn assert_voltage(world: &mut World, expected: Quantity, at: &str) {
    assert_eq!(
        read_one(world, "voltage"),
        Value::Quantity(expected),
        "voltage {at}"
    );
}

/// `advance(Nanos(to))`, which must answer `Ok(Nanos(to))`.
pub fn advance(world: &mut World, to: u64) {
    assert_eq!(world.advance(Nanos(to)), Ok(Nanos(to)), "advance({to})");
    assert_eq!(world.now(), Nanos(to));
}

/// A field with the origin `measured`, as `voltage` and `current` declare it.
pub fn measured(field: &str, value: Quantity) -> TwinValue {
    TwinValue {
        name: name(field),
        value: Value::Quantity(value),
        origin: Origin::Measured,
    }
}

/// A field with the origin `setpoint_readback`, as `setpoint` and `output` declare it.
pub fn readback(field: &str, value: Value) -> TwinValue {
    TwinValue {
        name: name(field),
        value,
        origin: Origin::SetpointReadback,
    }
}

/// The answer of `setpoint`: `voltage = ..`, `limit = ..`, in that order.
pub fn setpoint(voltage: Quantity, limit: Quantity) -> Vec<TwinValue> {
    vec![
        readback("voltage", Value::Quantity(voltage)),
        readback("limit", Value::Quantity(limit)),
    ]
}

/// The answer of `output`.
pub fn output(text: &str) -> Vec<TwinValue> {
    vec![readback("output", word(text))]
}
