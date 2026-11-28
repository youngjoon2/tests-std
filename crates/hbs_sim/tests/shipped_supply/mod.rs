//! The supply of the std pack this build ships (std 0.7.1, whose supply file is the one of
//! 0.7.0: package FX-STD7, the rest of GEN-V-12, `hbs_catalog.md` 17.6 and 17.7): its twin
//! holds its load at its current limit, with the
//! further cases of a twin reading (`hbs_sim.md` 5.6), and trips on the current that flows. The
//! type is the hand-made value of the shipped file (`product_supply_v1`, which `hbs_catalog`'s
//! tests decode the file to). The board draws 150 mA once powered. The clock is the world's
//! virtual one; every instant is written by hand.

use hbs_bench::RuleEffect;
use hbs_bench::fixtures::{rule, sim_model};
use hbs_catalog::DeviceType;
use hbs_catalog::fixtures::{product_supply_v1, std_supply_v1};
use hbs_schema::fixtures::{amps, name};
use hbs_schema::{Nanos, Origin, UnitTable, Value};
use hbs_script::CompareOp;
use hbs_script::fixtures::{compare, condition, word as written_word};
use hbs_sim::{SimError, TwinValue, World};

use crate::support_s2::{
    MS, advance, amount, build, built, call, done, pending, read, trip, value, word,
};

/// `main.output == on` of a model.
fn powered() -> hbs_script::Condition {
    condition(
        "main.output == on",
        &["main", "output"],
        compare(CompareOp::Eq, written_word("on")),
    )
}

/// A world of the role `main` of `supply` and a board that draws 150 mA from it, `after` its
/// conditions `when` hold.
fn drawing(supply: DeviceType, when: Vec<hbs_script::Condition>, after: Nanos) -> World {
    let model = sim_model(
        Vec::new(),
        vec![rule(
            when,
            after,
            vec![RuleEffect::Draw {
                role: name("main"),
                input: name("current"),
                value: amps(15, 2),
            }],
        )],
    );
    built(build(
        &[(name("main"), supply)],
        Some(&model),
        &UnitTable::product(),
    ))
}

/// A world of the role `main` of `supply` and a board that draws 150 mA from it while its
/// output is on.
fn board(supply: DeviceType) -> World {
    drawing(supply, vec![powered()], Nanos(0))
}

/// `main.set voltage=12V limit=<limit>`, then `main.set_ocp current=<ocp>` when given, then
/// `main.on`, at instant 0.
fn power(world: &mut World, limit: Value, ocp: Option<Value>) {
    done(
        world,
        "main",
        "set",
        &[("voltage", amount(12, 0, "V")), ("limit", limit)],
    );
    if let Some(ocp) = ocp {
        done(world, "main", "set_ocp", &[("current", ocp)]);
    }
    done(world, "main", "on", &[]);
}

fn measured(field: &str, given: Value) -> TwinValue {
    value(field, given, Origin::Measured)
}

fn readback(field: &str, given: Value) -> TwinValue {
    value(field, given, Origin::SetpointReadback)
}

/// Within its limit the shipped supply reads the board's load and its set voltage (`0.15 A`,
/// `12 V`); above it the current reads the limit in the field's unit (`0.1 A`) and the voltage
/// answers no field; with the output off, `otherwise` (`0 A`, `0 V`). The frozen supply (std
/// 0.3.0 to 0.6.0) still reads the load above the limit. Catches the shipped twin left without
/// its cases (`0.15 A` and `12 V` above the limit), a voltage made up while the current is
/// limited, the case applied while the output is off.
#[test]
fn the_shipped_supply_reads_its_limit_above_it_and_no_voltage() {
    let mut world = board(product_supply_v1());
    power(&mut world, amount(1, 0, "A"), None);
    assert_eq!(
        read(&mut world, "main", "current", &[]),
        [measured("current", amount(15, 2, "A"))]
    );
    assert_eq!(
        read(&mut world, "main", "voltage", &[]),
        [measured("voltage", amount(12, 0, "V"))]
    );

    let mut world = board(product_supply_v1());
    power(&mut world, amount(100, 0, "mA"), None);
    assert_eq!(
        read(&mut world, "main", "current", &[]),
        [measured("current", amount(1, 1, "A"))]
    );
    assert_eq!(read(&mut world, "main", "voltage", &[]), []);
    assert_eq!(
        read(&mut world, "main", "output", &[]),
        [readback("output", word("on"))]
    );
    done(&mut world, "main", "off", &[]);
    assert_eq!(
        read(&mut world, "main", "current", &[]),
        [measured("current", amount(0, 0, "A"))]
    );
    assert_eq!(
        read(&mut world, "main", "voltage", &[]),
        [measured("voltage", amount(0, 0, "V"))]
    );

    let mut frozen = board(std_supply_v1());
    power(&mut frozen, amount(100, 0, "mA"), None);
    assert_eq!(
        read(&mut frozen, "main", "current", &[]),
        [measured("current", amount(15, 2, "A"))]
    );
}

/// The trip rule holds while the current that flows, the smaller of the board's 150 mA and the
/// limit, is above the OCP: under a limit of 100 mA and an OCP of 50 mA the supply trips at the
/// power-up (the output reads `tripped`, the event `trip{cause = ocp}` at 0, and the board's draw
/// stops with the output, so the current reads `otherwise`); under a limit of 40 mA and the same
/// OCP the supply holds the board at its limit and does not trip (the output stays on, the
/// current reads `0.04 A`, no event, also 1 s later); under a limit of 1 A the board's 150 mA
/// trips an OCP of 100 mA and not the default OCP of 5 A. Catches the trip rule of the frozen
/// file (`current > $ocp` alone: it trips under the limit of 40 mA, where no more than 40 mA
/// flows), and a rule that looks at the limit alone (a trip under 1 A with an OCP of 5 A).
#[test]
fn the_shipped_supply_trips_on_the_current_that_flows() {
    let mut world = board(product_supply_v1());
    power(&mut world, amount(100, 0, "mA"), Some(amount(50, 0, "mA")));
    assert_eq!(
        read(&mut world, "main", "output", &[]),
        [readback("output", word("tripped"))]
    );
    assert_eq!(pending(&world), [trip(0)]);
    assert_eq!(
        read(&mut world, "main", "current", &[]),
        [measured("current", amount(0, 0, "A"))]
    );

    let mut world = board(product_supply_v1());
    power(&mut world, amount(40, 0, "mA"), Some(amount(50, 0, "mA")));
    advance(&mut world, 1000 * MS);
    assert_eq!(
        read(&mut world, "main", "output", &[]),
        [readback("output", word("on"))]
    );
    assert_eq!(
        read(&mut world, "main", "current", &[]),
        [measured("current", amount(4, 2, "A"))]
    );
    assert_eq!(pending(&world), []);

    let mut world = board(product_supply_v1());
    power(&mut world, amount(1, 0, "A"), Some(amount(100, 0, "mA")));
    assert_eq!(
        read(&mut world, "main", "output", &[]),
        [readback("output", word("tripped"))]
    );
    assert_eq!(pending(&world), [trip(0)]);

    let mut world = board(product_supply_v1());
    power(&mut world, amount(1, 0, "A"), None);
    advance(&mut world, 1000 * MS);
    assert_eq!(
        read(&mut world, "main", "output", &[]),
        [readback("output", word("on"))]
    );
    assert_eq!(pending(&world), []);

    let mut frozen = board(std_supply_v1());
    power(&mut frozen, amount(40, 0, "mA"), Some(amount(50, 0, "mA")));
    assert_eq!(
        read(&mut frozen, "main", "output", &[]),
        [readback("output", word("tripped"))]
    );
}

/// A board whose draw needs the voltage the limit takes away (`hbs_catalog.md` 17.6, "값 없는
/// 전압의 하류"): it draws 150 mA while `main.voltage >= 9 V`, and the supply's limit is 100 mA.
/// With a delay of 10 ms the rule draws at 10 ms and goes idle at that instant (the voltage it
/// reads has no value), then waits again: at every instant after a settling the board draws
/// nothing, so the supply reads `0 A` and its set `12 V`, and the next change is at 20 ms. With
/// no delay the rule turns itself on and off at one instant: `on` is refused with
/// `Unsettled { at: 0 }` and the world stays as it was (the output off). Catches a world that
/// takes a made-up voltage for the unknown one (the board would draw and the current read the
/// limit), and one that settles a rule that undoes itself without a delay.
#[test]
fn a_board_whose_draw_needs_the_voltage_its_limit_takes_away_is_never_settled_drawing() {
    let needs_voltage = || {
        vec![
            powered(),
            condition(
                "main.voltage >= 9 V",
                &["main", "voltage"],
                compare(
                    CompareOp::Ge,
                    hbs_script::fixtures::quantity("9 V", 9, 0, "V"),
                ),
            ),
        ]
    };
    let mut world = drawing(product_supply_v1(), needs_voltage(), Nanos(10 * MS));
    power(&mut world, amount(100, 0, "mA"), None);
    advance(&mut world, 15 * MS);
    assert_eq!(
        read(&mut world, "main", "current", &[]),
        [measured("current", amount(0, 0, "A"))]
    );
    assert_eq!(
        read(&mut world, "main", "voltage", &[]),
        [measured("voltage", amount(12, 0, "V"))]
    );
    assert_eq!(
        world.next_event_time(Nanos(1000 * MS)),
        Some(Nanos(20 * MS))
    );

    let mut world = drawing(product_supply_v1(), needs_voltage(), Nanos(0));
    done(
        &mut world,
        "main",
        "set",
        &[
            ("voltage", amount(12, 0, "V")),
            ("limit", amount(100, 0, "mA")),
        ],
    );
    let before = world.clone();
    assert_eq!(
        call(&mut world, "main", "on", &[]),
        Err(SimError::Unsettled { at: Nanos(0) })
    );
    assert_eq!(world, before);
    assert_eq!(
        read(&mut world, "main", "output", &[]),
        [readback("output", word("off"))]
    );
}
