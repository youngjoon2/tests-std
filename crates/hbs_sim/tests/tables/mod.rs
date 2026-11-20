//! Table 13.14 of `docs/interfaces/hbs_sim.md`: the tables, the mask and the events of the
//! debugger twin in `[probe: De]` without a model, and the identity word on the world `E`. A
//! key nobody wrote has no value, never 0; the arguments of a reading are checked as a verb's,
//! and the world fills no default; `halt` produces `halted` with its reason only; the two reset
//! modes go through the twin's rules; members without an entry are `Unsupported`.

use hbs_catalog::fixtures::std_debugger_v1;
use hbs_schema::{Origin, Value};
use hbs_sim::World;

use crate::support_s2::{
    addr, amount, call, done, halted, int, one, path, pending, read, read_one, rejected, text,
    unsupported, value, word, world_e,
};

fn debugger() -> World {
    one("probe", std_debugger_v1())
}

fn measured(field: &str, given: Value) -> Vec<hbs_sim::TwinValue> {
    vec![value(field, given, Origin::Measured)]
}

fn state(world: &mut World) -> Value {
    read_one(world, "probe", "state", &[])
}

/// Rows 1 and 2: the tables start empty, so a read of any key has no field: `Done { [] }`.
#[test]
fn a_key_nobody_wrote_has_no_value() {
    let mut world = debugger();
    assert_eq!(
        read(
            &mut world,
            "probe",
            "read32",
            &[("addr", addr(0x2000_0000)), ("mask", int(0xFFFF_FFFF))]
        ),
        [],
        "row 1"
    );
    assert_eq!(
        read(&mut world, "probe", "var", &[("name", text("boot_state"))]),
        [],
        "row 2"
    );
}

/// Rows 3 to 5: the mask the entry reads must be given (the default is not filled in), an
/// integer is not an address, and an argument the reading does not declare is refused.
#[test]
fn the_arguments_of_a_reading_are_checked_and_no_default_is_filled() {
    let mut world = debugger();
    rejected(
        &mut world,
        "probe",
        "read32",
        &[("addr", addr(0x2000_0000))],
    );
    rejected(
        &mut world,
        "probe",
        "read32",
        &[("addr", int(0x2000_0000)), ("mask", int(0xFFFF_FFFF))],
    );
    rejected(
        &mut world,
        "probe",
        "read32",
        &[
            ("addr", addr(0x2000_0000)),
            ("mask", int(0xFFFF_FFFF)),
            ("width", int(32)),
        ],
    );
    rejected(
        &mut world,
        "probe",
        "read32",
        &[
            ("addr", addr(0x2000_0000)),
            ("addr", addr(0x2000_0000)),
            ("mask", int(0xFFFF_FFFF)),
        ],
    );
    rejected(&mut world, "probe", "state", &[("mode", word("halt"))]);
}

/// Rows 6 to 8: the state starts disconnected; each `halt` produces `halted{reason = request}`
/// at its instant, without `pc`.
#[test]
fn halt_produces_halted_with_its_reason_only() {
    let mut world = debugger();
    assert_eq!(state(&mut world), word("disconnected"), "row 6");
    done(&mut world, "probe", "halt", &[]);
    assert_eq!(state(&mut world), word("halted"), "row 7");
    assert_eq!(pending(&world), [halted(0)], "row 7");
    done(&mut world, "probe", "go", &[]);
    done(&mut world, "probe", "halt", &[]);
    assert_eq!(pending(&world), [halted(0), halted(0)], "row 8");
}

/// Row 9: members without a twin entry are `Unsupported`, whatever their arguments.
#[test]
fn members_without_an_entry_are_unsupported() {
    let mut world = debugger();
    unsupported(
        &mut world,
        "probe",
        "wait_halt",
        &[("timeout", amount(1, 0, "s"))],
    );
    unsupported(
        &mut world,
        "probe",
        "write32",
        &[("addr", addr(0x2000_0000)), ("value", int(1))],
    );
    unsupported(&mut world, "probe", "step", &[]);
}

/// Rows 9a to 9c: `reset` keeps its mode, and the twin's rules turn it into the state at the
/// same instant and rest again, so the same mode works again. No reset produces an event.
#[test]
fn the_two_reset_modes_go_through_the_twin_rules() {
    let mut world = debugger();
    done(&mut world, "probe", "reset", &[("mode", word("halt"))]);
    assert_eq!(state(&mut world), word("halted"), "row 9a");
    assert_eq!(world.pending_events(), 0, "row 9a");

    let mut world = debugger();
    done(&mut world, "probe", "reset", &[("mode", word("run"))]);
    assert_eq!(state(&mut world), word("running"), "row 9b");
    assert_eq!(world.pending_events(), 0, "row 9b");

    let mut world = debugger();
    done(&mut world, "probe", "reset", &[("mode", word("halt"))]);
    done(&mut world, "probe", "go", &[]);
    done(&mut world, "probe", "reset", &[("mode", word("halt"))]);
    assert_eq!(state(&mut world), word("halted"), "row 9c");
    assert_eq!(world.pending_events(), 0, "row 9c");
}

/// Row 9d: a mode outside the list and a missing mode are refused; the state stays.
#[test]
fn a_reset_without_a_mode_of_the_list_is_refused() {
    let mut world = debugger();
    rejected(&mut world, "probe", "reset", &[("mode", word("stop"))]);
    rejected(&mut world, "probe", "reset", &[]);
    assert_eq!(state(&mut world), word("disconnected"), "row 9d");
}

/// Row 10: `load` takes a path for its image argument and marks the image loaded.
#[test]
fn load_marks_the_image_loaded() {
    let mut world = debugger();
    done(
        &mut world,
        "probe",
        "load",
        &[("image", path("app.elf")), ("verify", Value::Bool(true))],
    );
    assert_eq!(
        read(&mut world, "probe", "image", &[]),
        [value("image", word("loaded"), Origin::Commanded)],
        "row 10"
    );
}

/// Rows 11 to 14 on `E`: the mask is a bitwise and of the one entry of an address; a read of a
/// neighbouring address is not a part of that entry.
#[test]
fn the_mask_cuts_the_one_entry_of_an_address() {
    let mut world = world_e();
    let read_at = |world: &mut World, reading: &str, at: u64, mask: i128| {
        read(
            world,
            "probe",
            reading,
            &[("addr", addr(at)), ("mask", int(mask))],
        )
    };
    assert_eq!(
        read_at(&mut world, "read32", 0x1FFF_0000, 0xFFFF),
        measured("read32", int(0x0001)),
        "row 11"
    );
    assert_eq!(
        read_at(&mut world, "read8", 0x1FFF_0000, 0xFF),
        measured("read8", int(0x01)),
        "row 12"
    );
    assert_eq!(
        read_at(&mut world, "read64", 0x1FFF_0000, 0xFFFF_FFFF_FFFF_FFFF),
        measured("read64", int(0xEC0A_0001)),
        "row 13"
    );
    assert_eq!(
        read_at(&mut world, "read16", 0x1FFF_0002, 0xFFFF),
        [],
        "row 14"
    );
}

/// An event reading and a derived reading are no members a call reads (section 5.5, item 5):
/// `probe.halted` and `uart.number` are `Unsupported`.
#[test]
fn an_event_reading_and_a_derived_reading_are_unsupported() {
    let mut world = world_e();
    unsupported(&mut world, "probe", "halted", &[]);
    unsupported(&mut world, "uart", "line", &[]);
    unsupported(&mut world, "uart", "number", &[("pattern", text("V=*"))]);
    let answer = call(&mut world, "bus", "frame", &[]);
    assert_eq!(answer, Ok(hbs_sim::TwinReply::Unsupported));
}
