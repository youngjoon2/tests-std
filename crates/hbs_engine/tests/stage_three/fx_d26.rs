//! FX-D26 (FR judgment 99, D-26, GEN-R-12): arming knows hardware protection and the
//! instrument's watchdog only from what the type declares (`[group.<g>]`'s `protects` and
//! `armed`, `hbs_catalog.md` 16.5.1), never from a group's name. Each test names the
//! name-based behaviour it catches.
//!
//! - A group named `protection` or `watchdog` that declares nothing is an ordinary group: it
//!   neither blocks arming (as a type outside a verified product pack did, `pack_not_allowed`)
//!   nor is written, nor fills a kick lane.
//! - A group of another name that declares is armed as the std supply's are.
//! - The std supply this build ships arms with the calls, readbacks and kicks it had.
//! - A watchdog without its armed state declared is refused for that reason, before any write;
//!   the armed state read back is the declared field and word.

use hbs_catalog::fixtures::{
    product_supply_v1, std_registry, std_registry_declared, std_registry_with_supply,
};
use hbs_catalog::{DeviceType, Protects, Registry, WatchdogArmed};
use hbs_engine::*;
use hbs_record::EventBody;
use hbs_schema::fixtures::{name, seconds};
use hbs_schema::{Name, Value};

use super::arming::{
    answer, arm, armed, description, engine_in, kicked_devices, opened_in, protection, refusal,
    request, through_protection, watchdog, watchdog_fixture_in,
};

const TEXT: &str = "uses supply main\n\ntest Power\n  main.set voltage=12V limit=2A\n  main.on\n";

/// The session of `description()` whose one role offers, and whose driver declares, `groups`.
fn offering(groups: &[&str]) -> SessionDescription {
    let mut description = description();
    let groups: Vec<Name> = groups.iter().map(|group| name(group)).collect();
    description.devices[0].roles[0].groups = groups.clone();
    description.devices[0].declared_groups = groups;
    description
}

/// An opened session of [`TEXT`] over `registry`, the role offering `groups`.
fn opened_over(registry: Registry, groups: &[&str]) -> Engine {
    opened_in(engine_in(registry, TEXT), offering(groups))
}

/// `kind` with each group `from` named `to`: in its groups, its members, its declarations and
/// its twin.
fn renamed(mut kind: DeviceType, names: &[(&str, &str)]) -> DeviceType {
    let rename = |group: &Name| {
        names
            .iter()
            .find(|(from, _)| group.as_str() == *from)
            .map_or_else(|| group.clone(), |(_, to)| name(to))
    };
    kind.groups = kind.groups.iter().map(rename).collect();
    for verb in &mut kind.verbs {
        verb.group = verb.group.as_ref().map(rename);
    }
    for reading in &mut kind.readings {
        reading.group = reading.group.as_ref().map(rename);
    }
    for stream in &mut kind.streams {
        stream.group = stream.group.as_ref().map(rename);
    }
    for protection in &mut kind.protections {
        protection.group = rename(&protection.group);
    }
    if let Some(twin) = kind.twin.as_mut() {
        twin.groups = twin.groups.iter().map(rename).collect();
    }
    kind
}

/// The shipped supply with the watchdog's declaration replaced by `armed`.
fn supply_with_armed(armed: Option<WatchdogArmed>) -> DeviceType {
    let mut kind = product_supply_v1();
    for protection in &mut kind.protections {
        if let Protects::Watchdog { armed: declared } = &mut protection.protects {
            *declared = armed.clone();
        }
    }
    kind
}

fn calls(effects: &[Effect]) -> usize {
    effects
        .iter()
        .filter(|effect| matches!(effect, Effect::Call { .. }))
        .count()
}

/// The text of the arming record's reason (the refusal, or the checks of the arming).
fn arm_text(effects: &[Effect]) -> String {
    effects
        .iter()
        .find_map(|effect| match effect {
            Effect::Record(EventBody::Arm(arm)) => arm.reason.as_ref().and_then(|r| r.text.clone()),
            _ => None,
        })
        .unwrap_or_default()
}

/// The frozen std supply's groups `protection` and `watchdog` declare nothing. In the std pack
/// (`Product`) and in no pack at all, arming neither refuses them nor writes them: it arms with
/// no call. The name-based arming wrote OVP and OCP in the first case and refused the whole
/// arming as `pack_not_allowed` in the second (`a_type_without_a_verified_product_owner_
/// cannot_write_during_arming` is that refusal for a type that declares).
#[test]
fn ordinary_groups_named_protection_and_watchdog_neither_block_arming_nor_are_written() {
    let frozen = std_registry();
    let unowned = Registry::new(frozen.types().to_vec(), frozen.units().clone())
        .unwrap_or_else(|error| panic!("{error:?}"));
    for (label, registry) in [("std pack", frozen), ("no pack", unowned)] {
        let mut engine = opened_over(registry, &["protection", "watchdog"]);
        let out = arm(&mut engine, request());
        assert_eq!(refusal(&out), None, "{label}");
        assert!(armed(&out), "{label}: {out:?}");
        assert_eq!(calls(&out), 0, "{label}");
        assert!(kicked_devices(&out).is_empty(), "{label}");
        let checks = arm_text(&out);
        for member in [
            "set_ovp",
            "set_ocp",
            "arm",
            "protection_state",
            "watchdog_state",
        ] {
            assert!(!checks.contains(member), "{label}: {member} in {checks}");
        }
    }
}

/// Nine devices on one connection whose only group is an ordinary one named `watchdog` need
/// no kick: the eight slots of a connection's kick lane (`kick_capacity`) are not filled by a
/// name. The name-based count refused the ninth (`eight_watchdog_devices_fit_and_the_ninth_is_
/// refused_without_dropping_one` is that refusal for declared watchdogs).
#[test]
fn ordinary_groups_named_watchdog_fill_no_kick_lane() {
    let mut engine = watchdog_fixture_in(std_registry(), 9, &[], None);
    let out = arm(&mut engine, request());
    assert_eq!(refusal(&out), None);
    assert!(armed(&out), "{out:?}");
    assert_eq!(calls(&out), 0);
    assert!(kicked_devices(&out).is_empty());
}

/// The std supply's declarations under the names `guard` (hardware) and `dog` (watchdog):
/// arming writes and reads back each protection and the watchdog as it does the std supply's,
/// and kicks the device from the confirmed watchdog onward. The name-based arming wrote nothing
/// for these names and armed at once.
#[test]
fn a_group_of_another_name_that_declares_what_it_protects_is_armed_as_protection() {
    let kind = renamed(
        product_supply_v1(),
        &[("protection", "guard"), ("watchdog", "dog")],
    );
    assert_eq!(kind.protects(&name("guard")), Some(&Protects::Hardware));
    assert_eq!(kind.protects(&name("protection")), None);
    let mut engine = opened_over(std_registry_with_supply(kind), &["guard", "dog"]);
    let effects = arm(&mut engine, request());
    assert!(!armed(&effects));
    let effects = through_protection(&mut engine, effects);
    let effects = answer(&mut engine, effects, "watchdog_state", watchdog(0));
    let effects = answer(&mut engine, effects, "arm", Vec::new());
    let effects = answer(&mut engine, effects, "watchdog_state", watchdog(2));
    assert!(armed(&effects), "{effects:?}");
    assert_eq!(kicked_devices(&effects), ["psu"]);
}

/// The std supply this build ships arms with the sequence of the name-based arming: the
/// prior read, write and readback of OVP and of OCP, then of the watchdog, its first kick, and
/// the same checks text. The whole arming suite of `stage_three` runs on the same registry
/// (`std_registry_declared`) unchanged.
#[test]
fn the_shipped_std_supply_arms_with_the_calls_it_had() {
    let mut engine = opened_over(std_registry_declared(), &["protection", "watchdog"]);
    let mut members = Vec::new();
    let mut effects = arm(&mut engine, request());
    for (member, values) in [
        ("protection_state", protection(30, 5)),
        ("set_ovp", Vec::new()),
        ("protection_state", protection(16, 5)),
        ("protection_state", protection(16, 5)),
        ("set_ocp", Vec::new()),
        ("protection_state", protection(16, 3)),
        ("watchdog_state", watchdog(0)),
        ("arm", Vec::new()),
        ("watchdog_state", watchdog(2)),
    ] {
        assert!(!armed(&effects), "armed before {member}");
        members.push(member);
        effects = answer(&mut engine, effects, member, values);
    }
    assert!(armed(&effects));
    assert_eq!(kicked_devices(&effects), ["psu"]);
    let checks = arm_text(&effects);
    for written in [
        "main.set_ovp: Done",
        "main.set_ocp: Done",
        "main.arm: Done",
        "main.arm accepted",
    ] {
        assert!(checks.contains(written), "{written} in {checks}");
    }
    assert_eq!(members.len(), 9);
}

/// A watchdog group whose armed state is not declared: whether the watchdog is armed is not
/// known, and arming refuses that reason (`protection_unconfirmed`) before any call, also when
/// the device's readback is unavailable and approved. The name-based arming took the field
/// `state` and the word `armed` from nowhere in the type.
#[test]
fn a_watchdog_without_a_declared_armed_state_refuses_arming_for_that_reason() {
    for approved in [false, true] {
        let mut description = description();
        let mut request = request();
        if approved {
            description.devices[0].protection_readback = false;
            request.approve_unreadable_protection = vec![name("psu")];
        }
        let engine = engine_in(std_registry_with_supply(supply_with_armed(None)), TEXT);
        let mut engine = opened_in(engine, description);
        let out = arm(&mut engine, request);
        assert_eq!(refusal(&out), Some("protection_unconfirmed"), "{approved}");
        let text = arm_text(&out);
        assert!(
            text.contains("main.arm") && text.contains("declares no armed state"),
            "{text}"
        );
        assert!(!armed(&out));
        assert_eq!(calls(&out), 0);
        assert!(kicked_devices(&out).is_empty());
    }
}

/// The armed state read back is the declared one: with the word `disarmed` declared, a
/// readback of `armed` does not confirm the watchdog (the undo begins) and one of `disarmed`
/// does; with the field declared as `mode`, the readback's `mode` confirms it. The name-based
/// arming confirmed `state == armed` whatever the type declared.
#[test]
fn the_armed_state_read_back_is_the_declared_field_and_word() {
    let reading = |field: &str, word: &str| {
        vec![
            super::arming::field(field, Value::Word(name(word))),
            super::arming::field("period", Value::Quantity(seconds(2, 0))),
        ]
    };
    let declared = |field: &str, word: &str| {
        Some(WatchdogArmed {
            reading: name("watchdog_state"),
            field: name(field),
            word: name(word),
        })
    };
    for (word, confirms) in [("armed", false), ("disarmed", true)] {
        let kind = supply_with_armed(declared("state", "disarmed"));
        let mut engine = opened_over(std_registry_with_supply(kind), &["protection", "watchdog"]);
        let effects = arm(&mut engine, request());
        let effects = through_protection(&mut engine, effects);
        let effects = answer(&mut engine, effects, "watchdog_state", watchdog(0));
        let effects = answer(&mut engine, effects, "arm", Vec::new());
        let effects = answer(
            &mut engine,
            effects,
            "watchdog_state",
            reading("state", word),
        );
        assert_eq!(armed(&effects), confirms, "{word}: {effects:?}");
        assert_eq!(calls(&effects), usize::from(!confirms), "{word}: the undo");
    }
    let mut kind = supply_with_armed(declared("mode", "armed"));
    for reading in &mut kind.readings {
        if reading.name == name("watchdog_state") {
            reading.fields[0].name = name("mode");
        }
    }
    let mut engine = opened_over(std_registry_with_supply(kind), &["protection", "watchdog"]);
    let effects = arm(&mut engine, request());
    let effects = through_protection(&mut engine, effects);
    let effects = answer(
        &mut engine,
        effects,
        "watchdog_state",
        reading("mode", "disarmed"),
    );
    let effects = answer(&mut engine, effects, "arm", Vec::new());
    let effects = answer(
        &mut engine,
        effects,
        "watchdog_state",
        reading("mode", "armed"),
    );
    assert!(armed(&effects), "{effects:?}");
}

/// An armed state declared on another reading than the one that confirms the watchdog's verb
/// cannot be read back with it: arming refuses before any call. The name-based arming would
/// have written every protection and the watchdog first and refused after.
#[test]
fn an_armed_state_the_confirming_reading_does_not_carry_refuses_before_any_write() {
    let kind = supply_with_armed(Some(WatchdogArmed {
        reading: name("output"),
        field: name("output"),
        word: name("on"),
    }));
    let mut engine = opened_over(std_registry_with_supply(kind), &["protection", "watchdog"]);
    let out = arm(&mut engine, request());
    assert_eq!(refusal(&out), Some("protection_unconfirmed"));
    assert!(arm_text(&out).contains("is not read by watchdog_state"));
    assert_eq!(calls(&out), 0);
}
