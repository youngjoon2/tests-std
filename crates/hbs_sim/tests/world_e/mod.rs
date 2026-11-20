//! The reference tables of the world `E` (`docs/interfaces/hbs_sim.md` 13.7 to 13.11): the five
//! std twins with the example model `M`, its start and what an open reports, the calls of the
//! scenarios S1, S2 and S3 with the events of each call and advance, and the trip of the supply
//! twin with the order of the events at one instant. Values are compared with `==`: the
//! spelling of quantities, the origins, the order of fields, the instants and order of events.

use hbs_schema::fixtures::{amps, name, volts};
use hbs_schema::{Nanos, Origin, Rating};
use hbs_sim::TwinOpened;

use crate::support_s2::{
    MS, addr, advance, amount, boot_line, done, frame_123, frame_700, halted, int, path, pending,
    read, read_one, text, trip, value, word, world_e,
};

/// `main.set(12 V, 2 A)`.
fn set_12_volts(world: &mut hbs_sim::World) {
    done(
        world,
        "main",
        "set",
        &[
            ("voltage", amount(12, 0, "V")),
            ("limit", amount(2, 0, "A")),
        ],
    );
}

/// `probe.read32(addr = <at>, mask = 0xFFFFFFFF)`.
fn read32(world: &mut hbs_sim::World, at: u64) -> Vec<hbs_sim::TwinValue> {
    read(
        world,
        "probe",
        "read32",
        &[("addr", addr(at)), ("mask", int(0xFFFF_FFFF))],
    )
}

/// `probe.var(name = "boot_state")`.
fn boot_state(world: &mut hbs_sim::World) -> Vec<hbs_sim::TwinValue> {
    read(world, "probe", "var", &[("name", text("boot_state"))])
}

fn measured(field: &str, given: hbs_schema::Value) -> Vec<hbs_sim::TwinValue> {
    vec![value(field, given, Origin::Measured)]
}

/// Table 13.7: `World::new` settles at 0, `M3` and `M4` write the identity word and
/// `boot_state` at once, no rule else changes and no event is produced.
#[test]
fn the_start_of_e_writes_the_identity_and_the_boot_state_and_nothing_else() {
    let mut world = world_e();
    assert_eq!(world.now(), Nanos(0));
    assert_eq!(world.pending_events(), 0);
    assert_eq!(world.next_event_time(Nanos(u64::MAX)), None);
    assert_eq!(
        read_one(&mut world, "main", "voltage", &[]),
        amount(0, 0, "V")
    );
    assert_eq!(
        read_one(&mut world, "main", "current", &[]),
        amount(0, 0, "A")
    );
    assert_eq!(
        read(&mut world, "main", "setpoint", &[]),
        [
            value("voltage", amount(0, 0, "V"), Origin::SetpointReadback),
            value("limit", amount(0, 0, "A"), Origin::SetpointReadback),
        ]
    );
    assert_eq!(read_one(&mut world, "main", "output", &[]), word("off"));
    assert_eq!(read_one(&mut world, "ign", "state", &[]), word("open"));
    assert_eq!(read_one(&mut world, "uart", "state", &[]), word("open"));
    assert_eq!(read_one(&mut world, "bus", "state", &[]), word("on"));
    assert_eq!(
        read(&mut world, "probe", "state", &[]),
        measured("state", word("disconnected"))
    );
    assert_eq!(
        read(&mut world, "probe", "image", &[]),
        [value("image", word("none"), Origin::Commanded)]
    );
    assert_eq!(
        read32(&mut world, 0x1FFF_0000),
        measured("read32", int(0xEC0A_0001))
    );
    assert_eq!(boot_state(&mut world), measured("var", int(0)));
    assert_eq!(read32(&mut world, 0x2000_0000), [], "a key never written");
}

/// Table 13.7: what an open reports is what each twin declares, the channel `1` for a type with
/// channels, and an unknown role is `UnknownRole`.
#[test]
fn opened_reports_the_groups_channels_and_ratings_each_twin_declares() {
    let world = world_e();
    let before = world.clone();
    let opened = |role: &str| world.opened(&name(role));
    let names = |texts: &[&str]| texts.iter().map(|text| name(text)).collect::<Vec<_>>();
    assert_eq!(
        opened("main"),
        Ok(TwinOpened {
            groups: names(&["protection", "watchdog", "remote_sense"]),
            channels: vec!["1".to_owned()],
            rating: vec![
                Rating {
                    kind: name("voltage"),
                    min: None,
                    max: volts(30, 0),
                },
                Rating {
                    kind: name("current"),
                    min: None,
                    max: amps(5, 0),
                },
            ],
        })
    );
    assert_eq!(
        opened("ign"),
        Ok(TwinOpened {
            groups: names(&["readback", "pulse"]),
            channels: vec!["1".to_owned()],
            rating: Vec::new(),
        })
    );
    assert_eq!(
        opened("probe"),
        Ok(TwinOpened {
            groups: names(&["flash", "symbols"]),
            channels: Vec::new(),
            rating: Vec::new(),
        })
    );
    let nothing = TwinOpened {
        groups: Vec::new(),
        channels: Vec::new(),
        rating: Vec::new(),
    };
    assert_eq!(opened("uart"), Ok(nothing.clone()));
    assert_eq!(opened("bus"), Ok(nothing));
    assert_eq!(
        opened("aux"),
        Err(hbs_sim::SimError::UnknownRole(name("aux")))
    );
    assert_eq!(world, before);
}

/// Table 13.8, rows 1 to 3: S1 switches on and closes the ignition at 0.
fn s1_to_row_3() -> hbs_sim::World {
    let mut world = world_e();
    set_12_volts(&mut world);
    assert_eq!(pending(&world), [], "row 1");
    done(&mut world, "main", "on", &[]);
    assert_eq!(pending(&world), [frame_700(0)], "row 2");
    done(&mut world, "ign", "close", &[]);
    assert_eq!(pending(&world), [frame_700(0)], "row 3");
    world
}

/// Table 13.8: the calls of S1. The frames come at 0 and 100 ms, the banner and the current at
/// 300 ms, taking leaves the rest, and the teardown stops the rules.
#[test]
fn s1_boots_without_a_debugger_and_produces_its_events_in_order() {
    let mut world = s1_to_row_3();
    assert_eq!(
        world.next_event_time(Nanos(3_000_000_000)),
        Some(Nanos(100 * MS)),
        "row 4"
    );
    advance(&mut world, 100 * MS);
    assert_eq!(
        pending(&world),
        [frame_700(0), frame_123(100 * MS)],
        "row 5"
    );
    assert_eq!(
        world.next_event_time(Nanos(3_000_000_000)),
        Some(Nanos(300 * MS)),
        "row 6"
    );
    advance(&mut world, 299_999_999);
    assert_eq!(
        read_one(&mut world, "main", "current", &[]),
        amount(0, 0, "A"),
        "row 7"
    );
    advance(&mut world, 300 * MS);
    assert_eq!(
        read_one(&mut world, "main", "current", &[]),
        amount(25, 2, "A"),
        "row 8"
    );
    assert_eq!(world.pending_events(), 3, "row 9");
    assert_eq!(
        world.take_events(2),
        [frame_700(0), frame_123(100 * MS)],
        "row 9"
    );
    assert_eq!(world.pending_events(), 1, "row 10");
    assert_eq!(world.take_events(10), [boot_line(300 * MS)], "row 10");
    done(&mut world, "ign", "open", &[]);
    assert_eq!(
        read_one(&mut world, "main", "current", &[]),
        amount(0, 0, "A"),
        "row 11"
    );
    done(&mut world, "main", "off", &[]);
    assert_eq!(world.next_event_time(Nanos(u64::MAX)), None, "row 12");
    done(&mut world, "uart", "close", &[]);
    done(&mut world, "bus", "bus_off", &[]);
    assert_eq!(
        read_one(&mut world, "uart", "state", &[]),
        word("closed"),
        "row 13"
    );
    assert_eq!(
        read_one(&mut world, "bus", "state", &[]),
        word("off"),
        "row 13"
    );
    assert_eq!(world.pending_events(), 0);
}

/// Table 13.8, the note under it: after row 3, one advance to 300 ms gives the world that rows
/// 4 to 8 give, and both queues hold the three events in order.
#[test]
fn s1_advanced_at_once_equals_s1_advanced_in_steps() {
    let mut stepped = s1_to_row_3();
    advance(&mut stepped, 100 * MS);
    advance(&mut stepped, 299_999_999);
    advance(&mut stepped, 300 * MS);
    let mut once = s1_to_row_3();
    advance(&mut once, 300 * MS);
    assert_eq!(stepped, once);
    assert_eq!(
        pending(&once),
        [frame_700(0), frame_123(100 * MS), boot_line(300 * MS)]
    );
}

/// Table 13.9, rows 1 to 4: S2 switches on, connects the debugger, reads the identity and
/// loads the image.
fn s2_to_row_4() -> hbs_sim::World {
    let mut world = world_e();
    set_12_volts(&mut world);
    done(&mut world, "main", "on", &[]);
    assert_eq!(pending(&world), [frame_700(0)], "row 1");
    done(&mut world, "probe", "connect", &[]);
    assert_eq!(
        read_one(&mut world, "probe", "state", &[]),
        word("halted"),
        "row 2"
    );
    assert_eq!(
        read32(&mut world, 0x1FFF_0000),
        measured("read32", int(0xEC0A_0001)),
        "row 3"
    );
    done(
        &mut world,
        "probe",
        "load",
        &[
            ("image", path("../build/ecu_a/app.elf")),
            ("verify", hbs_schema::Value::Bool(true)),
        ],
    );
    assert_eq!(
        read_one(&mut world, "probe", "image", &[]),
        word("loaded"),
        "row 4"
    );
    world
}

/// Table 13.9: the calls of S2 and of the second test of design 14. The image runs from `go`,
/// the RAM mark comes at 400 ms and `boot_state` 3 at 500 ms; `halt` produces `halted` with
/// its reason only, and the written values stay after the rules rest.
#[test]
fn s2_flashes_runs_and_the_written_values_stay() {
    let mut world = s2_to_row_4();
    done(&mut world, "probe", "go", &[]);
    assert_eq!(boot_state(&mut world), measured("var", int(0)), "row 6");
    assert_eq!(
        world.next_event_time(Nanos(5_000_000_000)),
        Some(Nanos(100 * MS)),
        "row 7"
    );
    advance(&mut world, 100 * MS);
    assert_eq!(
        pending(&world),
        [frame_700(0), frame_123(100 * MS)],
        "row 8"
    );
    advance(&mut world, 400 * MS);
    assert_eq!(boot_state(&mut world), measured("var", int(0)), "row 9");
    assert_eq!(
        read32(&mut world, 0x2000_0000),
        measured("read32", int(0xCAFE_0001)),
        "row 9"
    );
    advance(&mut world, 500 * MS);
    assert_eq!(boot_state(&mut world), measured("var", int(3)), "row 10");
    done(&mut world, "probe", "halt", &[]);
    assert_eq!(
        read_one(&mut world, "probe", "state", &[]),
        word("halted"),
        "row 11"
    );
    assert_eq!(
        pending(&world),
        [frame_700(0), frame_123(100 * MS), halted(500 * MS)],
        "row 11"
    );
    done(&mut world, "main", "off", &[]);
    assert_eq!(boot_state(&mut world), measured("var", int(3)), "row 12");
    assert_eq!(
        read32(&mut world, 0x2000_0000),
        measured("read32", int(0xCAFE_0001)),
        "row 12"
    );
    assert_eq!(world.pending_events(), 3, "row 12: no event");
}

/// Table 13.9, the note under it: the samples of `wait until probe.var name="boot_state" == 3`
/// at 0, 100 ms, ..., 400 ms are `0`, and at 500 ms `3`.
#[test]
fn s2_boot_state_is_0_until_500_ms() {
    let mut world = s2_to_row_4();
    done(&mut world, "probe", "go", &[]);
    for step in 0..=4 {
        advance(&mut world, step * 100 * MS);
        assert_eq!(
            boot_state(&mut world),
            measured("var", int(0)),
            "at {step}00 ms"
        );
    }
    advance(&mut world, 500 * MS);
    assert_eq!(boot_state(&mut world), measured("var", int(3)), "at 500 ms");
}

/// Table 13.9, row 13: `probe.reset(mode = halt)` after row 4 leaves the debugger halted (`Dh`
/// takes the mode to the state at once and rests again), produces no event, and the rest of
/// the table is the same from row 5 on.
#[test]
fn s2_with_a_reset_before_go_is_halted_and_then_the_same() {
    let mut world = s2_to_row_4();
    done(&mut world, "probe", "reset", &[("mode", word("halt"))]);
    assert_eq!(
        read_one(&mut world, "probe", "state", &[]),
        word("halted"),
        "row 13"
    );
    assert_eq!(pending(&world), [frame_700(0)], "row 13: no event");
    let mut plain = s2_to_row_4();
    for each in [&mut world, &mut plain] {
        done(each, "probe", "go", &[]);
        advance(each, 500 * MS);
    }
    assert_eq!(boot_state(&mut world), measured("var", int(3)));
    assert_eq!(read_one(&mut world, "probe", "state", &[]), word("running"));
    assert_eq!(pending(&world), pending(&plain));
}

/// Table 13.10: the calls of S3. Each `on` produces the frame `0x700` at once and `0x123`
/// 100 ms later; an `off` before that removes the wait; a send changes nothing.
#[test]
fn s3_cycles_the_supply_and_every_on_produces_its_frames() {
    let mut world = world_e();
    set_12_volts(&mut world);
    done(&mut world, "main", "on", &[]);
    assert_eq!(pending(&world), [frame_700(0)], "row 1");
    done(&mut world, "main", "off", &[]);
    assert_eq!(world.next_event_time(Nanos(u64::MAX)), None, "row 2");
    advance(&mut world, 100 * MS);
    assert_eq!(world.pending_events(), 1, "row 3");
    done(&mut world, "main", "on", &[]);
    assert_eq!(
        pending(&world),
        [frame_700(0), frame_700(100 * MS)],
        "row 4"
    );
    assert_eq!(
        world.next_event_time(Nanos(600 * MS)),
        Some(Nanos(200 * MS)),
        "row 5"
    );
    advance(&mut world, 200 * MS);
    assert_eq!(
        pending(&world),
        [frame_700(0), frame_700(100 * MS), frame_123(200 * MS)],
        "row 6"
    );
    done(&mut world, "main", "off", &[]);
    advance(&mut world, 1_200 * MS);
    done(&mut world, "main", "on", &[]);
    advance(&mut world, 1_300 * MS);
    assert_eq!(
        world.take_events(10),
        [
            frame_700(0),
            frame_700(100 * MS),
            frame_123(200 * MS),
            frame_700(1_200 * MS),
            frame_123(1_300 * MS),
        ],
        "rows 7 and 8"
    );
    let before = world.clone();
    done(
        &mut world,
        "bus",
        "send",
        &[
            ("id", int(0x123)),
            ("data", crate::support_s2::bytes(&[0x01])),
        ],
    );
    assert_eq!(world, before, "row 9: sending changes nothing");
}

/// Table 13.11: the trip. At 300 ms the banner's rule becomes active in the first round, the
/// current it draws trips the supply in the second, the third rests every rule that needs the
/// output on; `clear_trip` starts it all again from 300 ms.
#[test]
fn the_supply_trips_on_its_over_current_rule_in_the_order_of_the_rounds() {
    let mut world = world_e();
    set_12_volts(&mut world);
    done(
        &mut world,
        "main",
        "set_ocp",
        &[("current", amount(100, 0, "mA"))],
    );
    done(&mut world, "main", "on", &[]);
    assert_eq!(pending(&world), [frame_700(0)], "row 1");
    done(&mut world, "ign", "close", &[]);
    advance(&mut world, 300 * MS);
    assert_eq!(
        pending(&world),
        [
            frame_700(0),
            frame_123(100 * MS),
            boot_line(300 * MS),
            trip(300 * MS)
        ],
        "row 3"
    );
    assert_eq!(
        read_one(&mut world, "main", "output", &[]),
        word("tripped"),
        "row 4"
    );
    assert_eq!(
        read_one(&mut world, "main", "current", &[]),
        amount(0, 0, "A"),
        "row 4"
    );
    assert_eq!(
        read_one(&mut world, "main", "voltage", &[]),
        amount(0, 0, "V"),
        "row 4"
    );
    assert_eq!(
        world.take_events(10),
        [
            frame_700(0),
            frame_123(100 * MS),
            boot_line(300 * MS),
            trip(300 * MS)
        ],
        "row 5"
    );
    done(&mut world, "main", "clear_trip", &[]);
    assert_eq!(pending(&world), [frame_700(300 * MS)], "row 6");
    advance(&mut world, 600 * MS);
    assert_eq!(
        pending(&world),
        [
            frame_700(300 * MS),
            frame_123(400 * MS),
            boot_line(600 * MS),
            trip(600 * MS)
        ],
        "row 7"
    );
    done(&mut world, "main", "off", &[]);
    assert_eq!(
        read_one(&mut world, "main", "output", &[]),
        word("off"),
        "row 8"
    );
}

/// Table 13.11: with the over-current threshold at its start value 5 A the drawn 250 mA does
/// not trip, so the banner comes and the output stays on. A trip rule that ignored `$ocp`, or
/// compared it with the spelling, fails here.
#[test]
fn the_trip_rule_compares_the_current_with_the_threshold_set_now() {
    let mut world = world_e();
    set_12_volts(&mut world);
    done(&mut world, "main", "on", &[]);
    done(&mut world, "ign", "close", &[]);
    advance(&mut world, 300 * MS);
    assert_eq!(read_one(&mut world, "main", "output", &[]), word("on"));
    assert_eq!(
        read_one(&mut world, "main", "current", &[]),
        amount(25, 2, "A")
    );
    done(
        &mut world,
        "main",
        "set_ocp",
        &[("current", amount(250, 0, "mA"))],
    );
    assert_eq!(
        read_one(&mut world, "main", "output", &[]),
        word("on"),
        "250 mA is not above 250 mA"
    );
    done(
        &mut world,
        "main",
        "set_ocp",
        &[("current", amount(249, 0, "mA"))],
    );
    assert_eq!(read_one(&mut world, "main", "output", &[]), word("tripped"));
    assert_eq!(pending(&world).last(), Some(&trip(300 * MS)));
}
