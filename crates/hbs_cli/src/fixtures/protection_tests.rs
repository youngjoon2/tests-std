//! Judgment D-26 on the bench host (FX-D26): the protection read back and the software-only
//! bound of a role follow the type's declarations, never a group's name. The types are the
//! hand-made fixtures of the frozen std supply (its groups `protection` and `watchdog` declare
//! nothing), of the supply this build ships (they declare), and of the shipped supply with its
//! groups renamed.
#![cfg(test)]

use super::{arming_verbs, protects_hardware};
use hbs_catalog::DeviceType;
use hbs_catalog::fixtures::{product_supply_v1, std_supply_v1};
use hbs_schema::Name;
use hbs_schema::fixtures::name;

fn names(texts: &[&str]) -> Vec<Name> {
    texts.iter().map(|text| name(text)).collect()
}

/// The shipped supply with `protection` named `guard` and `watchdog` named `dog`.
fn renamed() -> DeviceType {
    let rename = |group: &Name| match group.as_str() {
        "protection" => name("guard"),
        "watchdog" => name("dog"),
        _ => group.clone(),
    };
    let mut kind = product_supply_v1();
    kind.groups = kind.groups.iter().map(rename).collect();
    for verb in &mut kind.verbs {
        verb.group = verb.group.as_ref().map(rename);
    }
    for protection in &mut kind.protections {
        protection.group = rename(&protection.group);
    }
    kind
}

fn written(kind: &DeviceType, groups: &[&str]) -> Vec<String> {
    let declared = names(groups);
    let offered = declared.clone();
    arming_verbs(kind, &declared, move |group| offered.contains(group))
        .map(|verb| verb.name.as_str().to_owned())
        .collect()
}

/// Mutation caught: a group taken as protecting by its name (the frozen supply's would be
/// written, the renamed supply's would not).
#[test]
fn arming_writes_the_setpoint_verbs_of_the_declared_groups_only() {
    let std = ["protection", "watchdog", "remote_sense"];
    assert_eq!(
        written(&product_supply_v1(), &std),
        ["set_ovp", "set_ocp", "arm"]
    );
    assert!(written(&std_supply_v1(), &std).is_empty());
    assert_eq!(
        written(&renamed(), &["guard", "dog", "remote_sense"]),
        ["set_ovp", "set_ocp", "arm"]
    );
    assert!(written(&renamed(), &["protection", "watchdog"]).is_empty());
    // A group the driver does not declare, or no role offers, is not written.
    assert_eq!(written(&product_supply_v1(), &["watchdog"]), ["arm"]);
    let declared = names(&std);
    assert_eq!(
        arming_verbs(&product_supply_v1(), &declared, |group| group.as_str()
            == "protection")
        .count(),
        2
    );
}

/// Mutation caught: the software-only bound decided by the name `protection` (the frozen
/// supply would count as protected, the renamed one as not), or a declared watchdog taken
/// for hardware protection.
#[test]
fn only_a_declared_hardware_group_reported_and_declared_protects_the_hardware() {
    let both = names(&["protection", "watchdog"]);
    assert!(protects_hardware(&product_supply_v1(), &both, &both));
    assert!(!protects_hardware(&std_supply_v1(), &both, &both));
    let renamed_groups = names(&["guard", "dog"]);
    assert!(protects_hardware(
        &renamed(),
        &renamed_groups,
        &renamed_groups
    ));
    assert!(!protects_hardware(&renamed(), &both, &both));
    let watchdog = names(&["watchdog"]);
    assert!(!protects_hardware(
        &product_supply_v1(),
        &watchdog,
        &watchdog
    ));
    assert!(!protects_hardware(
        &product_supply_v1(),
        &both,
        &names(&["watchdog"])
    ));
}
