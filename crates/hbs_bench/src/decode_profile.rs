//! Decoding the tree of a DUT profile (`*.dut.toml`), the stage-1 subset (contract 16,
//! section 4). The keys of contract 23 keep their stage-1 answer `not-supported-yet` here
//! until the wave package of `hbs_bench` decodes them (S2-C plan W-1, W-2 (a)).

use std::cmp::Ordering;

use hbs_schema::{
    Decoded, Dimension, Name, Quantity, Spanned, Tree, TreeEntry, TypeName, UnitTable,
};

use crate::kind::BenchKind;
use crate::profile::{DutProfile, Rail, Role};
use crate::read::{self, Findings, element_of, every, place_of};

/// Root keys of the design that the stage-1 subset does not hold (contract 23 adds them).
const ROOT_LATER: [&str; 9] = [
    "extends",
    "features",
    "safe_order",
    "pause_limit",
    "allow_unguarded",
    "identify",
    "image",
    "var",
    "limit",
];

/// Role keys of the design that the stage-1 subset does not hold (contract 23 adds them).
const ROLE_LATER: [&str; 4] = ["switches", "safe", "flash_regions", "target"];

/// The four keys of a rail, all required, with the dimension of each.
const RAIL_KEYS: [(&str, Dimension); 4] = [
    ("nominal", Dimension::Voltage),
    ("min", Dimension::Voltage),
    ("max", Dimension::Voltage),
    ("max_current", Dimension::Current),
];

/// Decodes the tree of a `*.dut.toml`. `expected_name` is the name the file was given under
/// (the file name without `.dut.toml`), or `None` when the caller reads a stored copy that a
/// digest binds; then the name rule is not checked.
///
/// The value is `None` when any diagnostic is an error. A profile without `sim` decodes with
/// the warning `sim-model-missing`.
pub fn decode_dut_profile(
    tree: &Tree,
    units: &UnitTable,
    expected_name: Option<&str>,
) -> Decoded<DutProfile> {
    let mut found = Findings::new();
    let root = &tree.root;
    let mut name = None;
    let mut sim = None;
    let mut rail = None;
    let mut role = None;
    for entry in &root.entries {
        let key = entry.key.as_str();
        match key {
            "schema" => read::schema(&mut found, &entry.value, key),
            "name" => name = profile_name(&mut found, entry, expected_name),
            "sim" => {
                sim = read::text(&mut found, &entry.value, key).map(|text| Spanned {
                    value: text.to_owned(),
                    range: entry.value.range,
                });
            }
            "rail" => rail = Some(entry),
            "role" => role = Some(entry),
            _ if ROOT_LATER.contains(&key) => {
                found.add(BenchKind::NotSupportedYet, entry.key_range, key);
            }
            _ => found.add(BenchKind::KeyUnknown, entry.key_range, key),
        }
    }
    read::require(&mut found, root, "", &["schema", "name"]);
    if root.get("sim").is_none() {
        found.add(BenchKind::SimModelMissing, root.range, "sim");
    }

    // The rails first: `feeds` of a role is held against the keys of the `rail` table,
    // wherever the two tables stand in the file.
    let (rails, rail_keys) = match rail {
        None => (Some(Vec::new()), Some(Vec::new())),
        Some(entry) => rails(&mut found, entry, units),
    };
    let roles = match role {
        None => Some(Vec::new()),
        Some(entry) => roles(&mut found, entry, rail_keys.as_deref()),
    };

    let profile = match (name, rails, roles) {
        (Some(name), Some(rails), Some(roles)) => Some(DutProfile {
            name,
            extends: None,
            sim,
            procedures: None,
            features: Vec::new(),
            safe_order: None,
            pause_limit: None,
            idle_limit: None,
            allow_unguarded: Vec::new(),
            identify: Vec::new(),
            rails,
            limits: Vec::new(),
            roles,
            images: Vec::new(),
            vars: Vec::new(),
            inherited: Vec::new(),
        }),
        _ => None,
    };
    found.finish(profile)
}

/// `name`: a name, and the name the file was given under when the caller gives one.
fn profile_name(
    found: &mut Findings,
    entry: &TreeEntry,
    expected_name: Option<&str>,
) -> Option<Name> {
    let name = read::name(found, &entry.value, "name")?;
    match expected_name {
        Some(expected) if name.as_str() != expected => {
            found.add(BenchKind::NameMismatch, entry.value.range, "name");
            None
        }
        _ => Some(name),
    }
}

/// The `rail` table: one rail per entry in key order, and the keys a `feeds` may name. The
/// keys are `None` when `rail` is not a table: that value has its finding, and the check of
/// `feeds` that depends on it is not made.
fn rails<'t>(
    found: &mut Findings,
    entry: &'t TreeEntry,
    units: &UnitTable,
) -> (Option<Vec<Rail>>, Option<Vec<&'t str>>) {
    let Some(table) = read::table(found, &entry.value, "rail") else {
        return (None, None);
    };
    let keys = table.entries.iter().map(|item| item.key.as_str()).collect();
    let rails = every(table.entries.iter().map(|item| rail(found, item, units)));
    (rails, Some(keys))
}

/// `[rail.<name>]`: four quantities, and the order of the three voltages.
fn rail(found: &mut Findings, item: &TreeEntry, units: &UnitTable) -> Option<Rail> {
    let place = place_of("rail", &item.key);
    let name = read::key_name(found, item, &place);
    let table = read::table(found, &item.value, &place)?;
    let mut values = [None, None, None, None];
    for entry in &table.entries {
        let at = place_of(&place, &entry.key);
        match RAIL_KEYS.iter().position(|(key, _)| *key == entry.key) {
            Some(index) => {
                let dimension = RAIL_KEYS[index].1.clone();
                values[index] = read::quantity(found, &entry.value, units, Some(dimension), &at);
            }
            None => found.add(BenchKind::KeyUnknown, entry.key_range, &at),
        }
    }
    read::require(found, table, &place, &RAIL_KEYS.map(|(key, _)| key));
    let [Some(nominal), Some(min), Some(max), Some(max_current)] = values else {
        return None;
    };
    if !(at_most(&min, &nominal) && at_most(&nominal, &max)) {
        found.add(BenchKind::RailOrder, table.range, &place);
        return None;
    }
    Some(Rail {
        name: name?,
        nominal,
        min,
        max,
        max_current,
    })
}

/// `low <= high` as quantities. Two voltages whose order cannot be computed exactly are not
/// in order: the order is not shown.
fn at_most(low: &Quantity, high: &Quantity) -> bool {
    matches!(low.compare(high), Ok(Ordering::Less | Ordering::Equal))
}

/// The `role` table: one role per entry in key order.
fn roles(found: &mut Findings, entry: &TreeEntry, rail_keys: Option<&[&str]>) -> Option<Vec<Role>> {
    let table = read::table(found, &entry.value, "role")?;
    every(
        table
            .entries
            .iter()
            .map(|item| role(found, item, rail_keys)),
    )
}

/// `[role.<name>]`: the type, the rail it feeds, the groups it needs.
fn role(found: &mut Findings, item: &TreeEntry, rail_keys: Option<&[&str]>) -> Option<Role> {
    let place = place_of("role", &item.key);
    let name = read::key_name(found, item, &place);
    let table = read::table(found, &item.value, &place)?;
    let mut type_name = None;
    // The outer `None` is a value with a finding; `Some(None)` is a role without `feeds`.
    let mut feeds = Some(None);
    let mut needs = Some(Vec::new());
    for entry in &table.entries {
        let key = entry.key.as_str();
        let at = place_of(&place, key);
        match key {
            "type" => type_name = role_type(found, entry, &at),
            "feeds" => feeds = fed_rail(found, entry, rail_keys, &at).map(Some),
            "needs" => needs = groups(found, entry, &at),
            _ if ROLE_LATER.contains(&key) => {
                found.add(BenchKind::NotSupportedYet, entry.key_range, &at);
            }
            _ => found.add(BenchKind::KeyUnknown, entry.key_range, &at),
        }
    }
    read::require(found, table, &place, &["type"]);
    Some(Role {
        name: name?,
        type_name: type_name?,
        needs: needs?,
        feeds: feeds?,
        switches: None,
        limits: Vec::new(),
        safe: None,
        flash_regions: Vec::new(),
        target: None,
    })
}

/// `type`: a type name without a major (`supply`; `supply@1` is not one).
fn role_type(found: &mut Findings, entry: &TreeEntry, place: &str) -> Option<TypeName> {
    let text = read::text(found, &entry.value, place)?;
    let typed = TypeName::new(text);
    if typed.is_none() {
        found.add(BenchKind::NameInvalid, entry.value.range, place);
    }
    typed
}

/// `feeds`: the name of an entry of the `rail` table of this file. The entry may have
/// findings of its own; that it is there is enough.
fn fed_rail(
    found: &mut Findings,
    entry: &TreeEntry,
    rail_keys: Option<&[&str]>,
    place: &str,
) -> Option<Name> {
    let rail = read::name(found, &entry.value, place)?;
    match rail_keys {
        Some(keys) if !keys.contains(&rail.as_str()) => {
            found.add(BenchKind::RailUnknown, entry.value.range, place);
            None
        }
        _ => Some(rail),
    }
}

/// `needs`: names of groups, in the order written, repeats kept.
fn groups(found: &mut Findings, entry: &TreeEntry, place: &str) -> Option<Vec<Name>> {
    let items = read::array(found, &entry.value, place)?;
    every(
        items
            .iter()
            .enumerate()
            .map(|(index, item)| read::name(found, item, &element_of(place, index))),
    )
}
