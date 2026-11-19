//! `DeviceType::verb` and `DeviceType::reading` (delivered working): each finds a member by
//! its exact name in its own list.

use hbs_catalog::fixtures::supply_v1;
use hbs_schema::fixtures::name;

#[test]
fn every_verb_is_found_by_its_name() {
    let supply = supply_v1();
    for (index, verb_name) in ["set", "on", "off"].into_iter().enumerate() {
        assert_eq!(
            supply.verb(&name(verb_name)),
            Some(&supply.verbs[index]),
            "{verb_name}"
        );
    }
}

#[test]
fn every_reading_is_found_by_its_name() {
    let supply = supply_v1();
    for (index, reading_name) in ["voltage", "current", "setpoint", "output"]
        .into_iter()
        .enumerate()
    {
        assert_eq!(
            supply.reading(&name(reading_name)),
            Some(&supply.readings[index]),
            "{reading_name}"
        );
    }
}

/// A reading is not a verb and a verb is not a reading, also where a parameter or a field
/// has the other's name (`voltage` is a parameter of `set` and a reading; `limit` is a
/// parameter and a field).
#[test]
fn a_name_is_looked_up_in_its_own_list_only() {
    let supply = supply_v1();
    for reading_name in ["voltage", "current", "setpoint", "output", "limit"] {
        assert_eq!(supply.verb(&name(reading_name)), None, "{reading_name}");
    }
    for verb_name in ["set", "on", "off", "limit"] {
        assert_eq!(supply.reading(&name(verb_name)), None, "{verb_name}");
    }
}

/// Names are compared as written.
#[test]
fn another_letter_case_is_another_name() {
    let supply = supply_v1();
    assert_eq!(supply.verb(&name("Set")), None);
    assert_eq!(supply.verb(&name("ON")), None);
    assert_eq!(supply.reading(&name("Output")), None);
}
