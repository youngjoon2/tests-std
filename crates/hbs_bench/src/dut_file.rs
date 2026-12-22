//! Reading one DUT profile file (`*.dut.toml`): every key of design 14, each checked by
//! itself (contract 16 section 4, contract 23 section 16). What holds a value against another
//! table, or against the profile the file extends, is checked on the resolved profile
//! ([`crate::layer`]): a rail, a role or a limit that one file names may be written by
//! another file of the chain.
//!
//! The reading keeps what it could read beside what it could not, so that the checks against
//! other tables still run on a file with findings (contract 16: "한 파일의 지적은 모두
//! 낸다"), and skips every check that depends on a value with a finding.

use hbs_schema::{
    AddressRange, Digest, Dimension, Name, Quantity, Spanned, Tree, TreeEntry, TreeKind, TreeTable,
    TreeValue, TypeId, TypeName, UnitTable,
};
use hbs_script::{Condition, Operand, parse_condition};
use hbs_text::ByteRange;

use crate::kind::BenchKind;
use crate::profile::{Image, ImageFormat, UnguardedRef, Var, VarValue};
use crate::read::{self, Findings, element_of, every, place_of};

/// The four keys of a rail, all required, with the dimension of each, in the order of
/// [`RailEntry::values`].
const RAIL_KEYS: [(&str, Dimension); 4] = [
    ("nominal", Dimension::Voltage),
    ("min", Dimension::Voltage),
    ("max", Dimension::Voltage),
    ("max_current", Dimension::Current),
];

/// The longest hexadecimal address of a flash region, in digits.
const ADDRESS_DIGITS_MAX: usize = 16;

/// What one optional key of a file holds: not written, written with a finding on its value,
/// or read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Slot<T> {
    Absent,
    Broken,
    Read(T),
}

impl<T> Slot<T> {
    /// The value, when it was read.
    pub(crate) fn read(&self) -> Option<&T> {
        match self {
            Slot::Read(value) => Some(value),
            _ => None,
        }
    }

    /// `Some(None)` when not written, `Some(Some(value))` when read, `None` when the value
    /// has a finding.
    pub(crate) fn optional(&self) -> Option<Option<&T>> {
        match self {
            Slot::Absent => Some(None),
            Slot::Broken => None,
            Slot::Read(value) => Some(Some(value)),
        }
    }

    fn of(written: Option<T>) -> Slot<T> {
        match written {
            Some(value) => Slot::Read(value),
            None => Slot::Broken,
        }
    }
}

/// One profile file as read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct DutFile {
    /// The root table: the whole file.
    pub(crate) root: ByteRange,
    pub(crate) name: Option<Name>,
    /// `extends`, when written: the key's range, and the name with the value's range.
    pub(crate) extends: Option<Extends>,
    /// The root keys and the named entries of `rail`, `limit` and `role` that the file
    /// writes, in file order.
    pub(crate) items: Vec<Item>,
    /// Whether the keys of the tables `rail`, `limit` and `role` are known: the key is absent
    /// or its value is a table. Otherwise that value has its finding, and nothing is held
    /// against that table's keys.
    pub(crate) tables_known: [bool; 3],
}

/// `extends` as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Extends {
    pub(crate) key: ByteRange,
    pub(crate) value: Option<Spanned<Name>>,
}

/// Index of a table in [`DutFile::tables_known`].
pub(crate) const RAIL: usize = 0;
pub(crate) const LIMIT: usize = 1;
pub(crate) const ROLE: usize = 2;

/// One root key or named entry that a file writes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Item {
    /// Where the key is written: the order of the file.
    pub(crate) at: usize,
    pub(crate) part: Part,
}

/// What a root key or a named entry holds. `None` is a value with a finding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Part {
    Sim(Option<Spanned<String>>),
    Procedures(Option<Spanned<String>>),
    /// The features and the range of the array (for `features-dropped`, judgment D-27).
    Features(Option<Vec<Name>>, ByteRange),
    /// The elements with their ranges; an element with a finding is `None`.
    SafeOrder(Option<Vec<Option<Spanned<Name>>>>),
    PauseLimit(Option<Quantity>),
    IdleLimit(Option<Quantity>),
    AllowUnguarded(Option<Vec<Option<Spanned<UnguardedRef>>>>),
    /// `command_sets`: the command sets with their majors (ADR 0076).
    CommandSets(Option<Vec<Spanned<TypeId>>>),
    /// The conditions with the ranges of their strings.
    Identify(Option<Vec<Option<Spanned<Condition>>>>),
    Images(Option<Vec<Image>>),
    /// One entry of `[var]` by its key (judgment D-27: `[var]` merges key by key, the nearer
    /// layer's key winning); `None` is an entry with a finding.
    Var(String, Option<Var>),
    /// The named entries are boxed: a rail holds four quantities, and a part stands in a list
    /// of the file's items beside parts of a few words.
    Rail(Box<RailEntry>),
    Limit(Box<LimitEntry>),
    Role(Box<RoleEntry>),
}

impl Part {
    /// The path of the item in a resolved profile, as `inherited` and `source_of` spell it:
    /// the root key, or `<table>.<entry>`.
    pub(crate) fn path(&self) -> String {
        match self {
            Part::Sim(_) => "sim".to_owned(),
            Part::Procedures(_) => "procedures".to_owned(),
            Part::Features(..) => "features".to_owned(),
            Part::SafeOrder(_) => "safe_order".to_owned(),
            Part::PauseLimit(_) => "pause_limit".to_owned(),
            Part::IdleLimit(_) => "idle_limit".to_owned(),
            Part::AllowUnguarded(_) => "allow_unguarded".to_owned(),
            Part::CommandSets(_) => "command_sets".to_owned(),
            Part::Identify(_) => "identify".to_owned(),
            Part::Images(_) => "image".to_owned(),
            Part::Var(key, _) => place_of("var", key),
            Part::Rail(rail) => place_of("rail", &rail.key),
            Part::Limit(limit) => place_of("limit", &limit.key),
            Part::Role(role) => place_of("role", &role.key),
        }
    }
}

/// `[rail.<key>]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RailEntry {
    pub(crate) key: String,
    pub(crate) name: Option<Name>,
    /// The rail's table, where `rail-order` goes.
    pub(crate) table: ByteRange,
    /// `nominal`, `min`, `max`, `max_current`, when all four were read.
    pub(crate) values: Option<[Quantity; 4]>,
}

/// `[limit.<key>]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LimitEntry {
    pub(crate) key: String,
    pub(crate) name: Option<Name>,
    /// The limit's table, where `limit-order` goes.
    pub(crate) table: ByteRange,
    /// `min` and `max`, when both were read (a `min` not written is `None`).
    pub(crate) bounds: Option<(Option<Quantity>, Quantity)>,
}

/// `[role.<key>]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RoleEntry {
    pub(crate) key: String,
    pub(crate) name: Option<Name>,
    /// What the role's table holds; `None` when the entry is not a table.
    pub(crate) body: Option<RoleBody>,
}

/// The keys of one role.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct RoleBody {
    /// Required: `None` when missing or with a finding.
    pub(crate) type_name: Option<TypeName>,
    /// `Some` of the empty list when not written.
    pub(crate) needs: Option<Vec<Name>>,
    pub(crate) feeds: Slot<Spanned<Name>>,
    pub(crate) switches: Slot<Spanned<Name>>,
    pub(crate) limits: Slot<Vec<LimitRef>>,
    pub(crate) safe: Slot<Spanned<Name>>,
    /// `Some` of the empty list when not written.
    pub(crate) flash_regions: Option<Vec<AddressRange>>,
    pub(crate) target: Slot<TreeTable>,
    /// `Some` of the empty list when not written.
    pub(crate) aliases: Option<Vec<Spanned<String>>>,
}

/// One entry of `[role.<r>.limits]`: the kind and the limit's name, each `None` with a
/// finding.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LimitRef {
    pub(crate) kind: Option<Name>,
    pub(crate) limit: Option<Spanned<Name>>,
}

/// Reads every key of a profile file, each by itself. `expected_name` as for
/// [`decode_dut_profile`](crate::decode_dut_profile).
pub(crate) fn read_dut_file(
    found: &mut Findings,
    tree: &Tree,
    units: &UnitTable,
    expected_name: Option<&str>,
) -> DutFile {
    let root = &tree.root;
    let mut file = DutFile {
        root: root.range,
        name: None,
        extends: None,
        items: Vec::new(),
        tables_known: [true; 3],
    };
    for entry in &root.entries {
        let key = entry.key.as_str();
        let value = &entry.value;
        let part = match key {
            "schema" => {
                read::schema(found, value, key);
                continue;
            }
            "name" => {
                file.name = read::own_name(found, entry, expected_name);
                continue;
            }
            "extends" => {
                file.extends = Some(Extends {
                    key: entry.key_range,
                    value: read::spanned_name(found, value, key),
                });
                continue;
            }
            "var" => {
                vars(found, value, units, key, &mut file.items);
                continue;
            }
            "rail" | "limit" | "role" => {
                let (index, known) = named_entries(found, entry, units, &mut file.items);
                file.tables_known[index] = known;
                continue;
            }
            "sim" => Part::Sim(read::spanned_text(found, value, key)),
            "procedures" => Part::Procedures(read::spanned_text(found, value, key)),
            "features" => Part::Features(features(found, value, key), value.range),
            "safe_order" => Part::SafeOrder(safe_order(found, value, key)),
            "pause_limit" => Part::PauseLimit(duration_limit(found, value, units, key)),
            "idle_limit" => Part::IdleLimit(duration_limit(found, value, units, key)),
            "allow_unguarded" => Part::AllowUnguarded(allow_unguarded(found, value, key)),
            "command_sets" => Part::CommandSets(command_sets(found, value, key)),
            "identify" => Part::Identify(identify(found, value, key)),
            "image" => Part::Images(images(found, value, key)),
            _ => {
                found.add(BenchKind::KeyUnknown, entry.key_range, key);
                continue;
            }
        };
        file.items.push(Item {
            at: entry.key_range.start,
            part,
        });
    }
    read::require(found, root, "", &["schema", "name"]);
    file.items.sort_by_key(|item| item.at);
    file
}

/// The table `rail`, `limit` or `role`: one item per entry. Gives the index of the table and
/// whether its keys are known (it is a table).
fn named_entries(
    found: &mut Findings,
    entry: &TreeEntry,
    units: &UnitTable,
    items: &mut Vec<Item>,
) -> (usize, bool) {
    let key = entry.key.as_str();
    let index = match key {
        "rail" => RAIL,
        "limit" => LIMIT,
        _ => ROLE,
    };
    let Some(table) = read::table(found, &entry.value, key) else {
        return (index, false);
    };
    for item in &table.entries {
        let part = match index {
            RAIL => Part::Rail(Box::new(rail(found, item, units))),
            LIMIT => Part::Limit(Box::new(limit(found, item, units))),
            _ => Part::Role(Box::new(role(found, item))),
        };
        items.push(Item {
            at: item.key_range.start,
            part,
        });
    }
    (index, true)
}

/// `[rail.<name>]`: four quantities. Their order is held on the resolved profile.
fn rail(found: &mut Findings, item: &TreeEntry, units: &UnitTable) -> RailEntry {
    let place = place_of("rail", &item.key);
    let name = read::key_name(found, item, &place);
    let mut entry = RailEntry {
        key: item.key.clone(),
        name,
        table: item.value.range,
        values: None,
    };
    let Some(table) = read::table(found, &item.value, &place) else {
        return entry;
    };
    let mut values = [None, None, None, None];
    for key in &table.entries {
        let at = place_of(&place, &key.key);
        match RAIL_KEYS.iter().position(|(name, _)| *name == key.key) {
            Some(index) => {
                let dimension = RAIL_KEYS[index].1.clone();
                values[index] = read::quantity(found, &key.value, units, Some(dimension), &at);
            }
            None => found.add(BenchKind::KeyUnknown, key.key_range, &at),
        }
    }
    read::require(found, table, &place, &RAIL_KEYS.map(|(key, _)| key));
    if let [Some(nominal), Some(min), Some(max), Some(max_current)] = values {
        entry.values = Some([nominal, min, max, max_current]);
    }
    entry
}

/// `[limit.<name>]`: `max` and an optional `min` of the same dimension. Their order is held
/// on the resolved profile.
fn limit(found: &mut Findings, item: &TreeEntry, units: &UnitTable) -> LimitEntry {
    let place = place_of("limit", &item.key);
    let name = read::key_name(found, item, &place);
    let mut entry = LimitEntry {
        key: item.key.clone(),
        name,
        table: item.value.range,
        bounds: None,
    };
    let Some(table) = read::table(found, &item.value, &place) else {
        return entry;
    };
    let mut min = Slot::Absent;
    let mut max = None;
    let mut min_value = None;
    for key in &table.entries {
        let at = place_of(&place, &key.key);
        match key.key.as_str() {
            "max" => max = read::quantity(found, &key.value, units, None, &at),
            "min" => {
                min = Slot::of(read::quantity(found, &key.value, units, None, &at));
                min_value = Some((&key.value, at));
            }
            _ => found.add(BenchKind::KeyUnknown, key.key_range, &at),
        }
    }
    read::require(found, table, &place, &["max"]);
    // The dimension of the limit is the dimension of `max`.
    if let (Slot::Read(low), Some(high), Some((value, at))) = (&min, &max, &min_value)
        && low.unit.dimension != high.unit.dimension
    {
        found.add(BenchKind::DimensionMismatch, value.range, at);
        min = Slot::Broken;
    }
    if let (Some(low), Some(high)) = (min.optional(), max) {
        entry.bounds = Some((low.cloned(), high));
    }
    entry
}

/// `[role.<name>]`: the stage-1 keys `type`, `feeds`, `needs`, and `switches`, `safe`,
/// `flash_regions`, `limits`, `target`.
fn role(found: &mut Findings, item: &TreeEntry) -> RoleEntry {
    let place = place_of("role", &item.key);
    let name = read::key_name(found, item, &place);
    let body = read::table(found, &item.value, &place).map(|table| role_body(found, table, &place));
    RoleEntry {
        key: item.key.clone(),
        name,
        body,
    }
}

fn role_body(found: &mut Findings, table: &TreeTable, place: &str) -> RoleBody {
    let mut body = RoleBody {
        type_name: None,
        needs: Some(Vec::new()),
        feeds: Slot::Absent,
        switches: Slot::Absent,
        limits: Slot::Absent,
        safe: Slot::Absent,
        flash_regions: Some(Vec::new()),
        target: Slot::Absent,
        aliases: Some(Vec::new()),
    };
    for entry in &table.entries {
        let key = entry.key.as_str();
        let at = place_of(place, key);
        let value = &entry.value;
        match key {
            // A type name without a major (`supply`, `acme.chamber`; `supply@1` is not one).
            "type" => body.type_name = read::type_name(found, value, &at),
            "needs" => body.needs = read::names(found, value, &at),
            "feeds" => body.feeds = Slot::of(read::spanned_name(found, value, &at)),
            "switches" => body.switches = Slot::of(read::spanned_name(found, value, &at)),
            "safe" => body.safe = Slot::of(read::spanned_name(found, value, &at)),
            "flash_regions" => body.flash_regions = flash_regions(found, value, &at),
            "limits" => body.limits = Slot::of(role_limits(found, value, &at)),
            "target" => body.target = Slot::of(read::table(found, value, &at).cloned()),
            "aliases" => body.aliases = aliases(found, value, &at),
            _ => found.add(BenchKind::KeyUnknown, entry.key_range, &at),
        }
    }
    read::require(found, table, place, &["type"]);
    body
}

/// `aliases` (ADR 0076): other spellings of the role in a test (`BUS-A` for `BUS_A`), each a
/// text of one or more characters, once.
fn aliases(found: &mut Findings, value: &TreeValue, place: &str) -> Option<Vec<Spanned<String>>> {
    let items = read::array(found, value, place)?;
    let mut read: Vec<Option<Spanned<String>>> = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let at = element_of(place, index);
        let text = read::spanned_text(found, item, &at).filter(|text| {
            let kind = if text.value.trim().is_empty() {
                BenchKind::NameInvalid
            } else if read
                .iter()
                .flatten()
                .any(|earlier| earlier.value == text.value)
            {
                BenchKind::MemberDuplicate
            } else {
                return true;
            };
            found.add(kind, item.range, &at);
            false
        });
        read.push(text);
    }
    every(read.into_iter())
}

/// `command_sets` (ADR 0076): ids with their majors (`acme.bench_commands@1`), each id once.
fn command_sets(
    found: &mut Findings,
    value: &TreeValue,
    place: &str,
) -> Option<Vec<Spanned<TypeId>>> {
    let items = read::array(found, value, place)?;
    let mut read: Vec<Option<Spanned<TypeId>>> = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let at = element_of(place, index);
        let id = read::text(found, item, &at).and_then(|text| {
            let Some(id) = TypeId::parse(text) else {
                found.add(BenchKind::NameInvalid, item.range, &at);
                return None;
            };
            if read
                .iter()
                .flatten()
                .any(|earlier| earlier.value.name == id.name)
            {
                found.add(BenchKind::MemberDuplicate, item.range, &at);
                return None;
            }
            Some(Spanned {
                value: id,
                range: item.range,
            })
        });
        read.push(id);
    }
    every(read.into_iter())
}

/// `[role.<r>.limits]`: limit kinds to limit names, in key order.
fn role_limits(found: &mut Findings, value: &TreeValue, place: &str) -> Option<Vec<LimitRef>> {
    let table = read::table(found, value, place)?;
    Some(
        table
            .entries
            .iter()
            .map(|entry| {
                let at = place_of(place, &entry.key);
                LimitRef {
                    kind: read::key_name(found, entry, &at),
                    limit: read::spanned_name(found, &entry.value, &at),
                }
            })
            .collect(),
    )
}

/// `flash_regions`: `0x<hex> .. 0x<hex>` each, both ends included, in file order. Overlaps
/// are kept as written.
fn flash_regions(
    found: &mut Findings,
    value: &TreeValue,
    place: &str,
) -> Option<Vec<AddressRange>> {
    let items = read::array(found, value, place)?;
    every(items.iter().enumerate().map(|(index, item)| {
        let at = element_of(place, index);
        let text = read::text(found, item, &at)?;
        let Some((first, last)) = address_range(text) else {
            found.add(BenchKind::AddressRangeInvalid, item.range, &at);
            return None;
        };
        if first > last {
            found.add(BenchKind::AddressRangeOrder, item.range, &at);
            return None;
        }
        Some(AddressRange { first, last })
    }))
}

/// The two addresses of `0x<hex> .. 0x<hex>`: one space, `..`, one space between them, and
/// 1 to 16 hexadecimal digits of either case after each `0x`.
fn address_range(text: &str) -> Option<(u64, u64)> {
    let (first, last) = text.split_once(" .. ")?;
    Some((address(first)?, address(last)?))
}

fn address(text: &str) -> Option<u64> {
    let digits = text.strip_prefix("0x")?;
    let shaped = (1..=ADDRESS_DIGITS_MAX).contains(&digits.len())
        && digits.bytes().all(|byte| byte.is_ascii_hexdigit());
    if !shaped {
        return None;
    }
    u64::from_str_radix(digits, 16).ok()
}

/// `features`: names, each once.
fn features(found: &mut Findings, value: &TreeValue, place: &str) -> Option<Vec<Name>> {
    let items = read::array(found, value, place)?;
    every(
        unique_names(found, items, place)
            .into_iter()
            .map(|item| item.map(|name| name.value)),
    )
}

/// `safe_order`: role names, each once, not empty. An element with a finding is `None`.
fn safe_order(
    found: &mut Findings,
    value: &TreeValue,
    place: &str,
) -> Option<Vec<Option<Spanned<Name>>>> {
    let items = read::array(found, value, place)?;
    if items.is_empty() {
        // Declared and absent never look alike: an order of nothing is refused.
        found.add(BenchKind::SafeOrderEmpty, value.range, place);
        return None;
    }
    Some(unique_names(found, items, place))
}

/// Names in an array where each name stands once: a repeat is `member-duplicate` on the later
/// element. An element with a finding is `None`.
fn unique_names(
    found: &mut Findings,
    items: &[TreeValue],
    place: &str,
) -> Vec<Option<Spanned<Name>>> {
    let mut read: Vec<Option<Spanned<Name>>> = Vec::new();
    for (index, item) in items.iter().enumerate() {
        let at = element_of(place, index);
        let name = read::spanned_name(found, item, &at).and_then(|name| {
            let seen = read
                .iter()
                .flatten()
                .any(|earlier| earlier.value == name.value);
            if seen {
                found.add(BenchKind::MemberDuplicate, item.range, &at);
                None
            } else {
                Some(name)
            }
        });
        read.push(name);
    }
    read
}

/// `pause_limit`, `idle_limit`: a duration above zero.
fn duration_limit(
    found: &mut Findings,
    value: &TreeValue,
    units: &UnitTable,
    place: &str,
) -> Option<Quantity> {
    let duration = read::quantity(found, value, units, Some(Dimension::Duration), place)?;
    // Every unit factor is above zero, so the sign of the number is the sign of the duration.
    if duration.value.mantissa() <= 0 {
        found.add(BenchKind::ValueOutOfRange, value.range, place);
        return None;
    }
    Some(duration)
}

/// `allow_unguarded`: `<role>.<verb>` or `<role>.<vendor>.<verb>`, each piece a name. No
/// wildcard. An element with a finding is `None`.
fn allow_unguarded(
    found: &mut Findings,
    value: &TreeValue,
    place: &str,
) -> Option<Vec<Option<Spanned<UnguardedRef>>>> {
    let items = read::array(found, value, place)?;
    Some(
        items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let at = element_of(place, index);
                let text = read::text(found, item, &at)?;
                let reference = unguarded(text);
                if reference.is_none() {
                    found.add(BenchKind::NameInvalid, item.range, &at);
                }
                reference.map(|value| Spanned {
                    value,
                    range: item.range,
                })
            })
            .collect(),
    )
}

fn unguarded(text: &str) -> Option<UnguardedRef> {
    let pieces: Option<Vec<Name>> = text.split('.').map(Name::new).collect();
    match pieces?.as_slice() {
        [role, verb] => Some(UnguardedRef {
            role: role.clone(),
            vendor: None,
            verb: verb.clone(),
        }),
        [role, vendor, verb] => Some(UnguardedRef {
            role: role.clone(),
            vendor: Some(vendor.clone()),
            verb: verb.clone(),
        }),
        _ => None,
    }
}

/// `[identify]`: `check`, the conditions of the identity check. Each reads a reading of a
/// role (`role.reading`, with arguments).
fn identify(
    found: &mut Findings,
    value: &TreeValue,
    place: &str,
) -> Option<Vec<Option<Spanned<Condition>>>> {
    let table = read::table(found, value, place)?;
    let mut checks = None;
    for entry in &table.entries {
        let at = place_of(place, &entry.key);
        match entry.key.as_str() {
            "check" => checks = identity_checks(found, &entry.value, &at),
            _ => found.add(BenchKind::KeyUnknown, entry.key_range, &at),
        }
    }
    read::require(found, table, place, &["check"]);
    checks
}

fn identity_checks(
    found: &mut Findings,
    value: &TreeValue,
    place: &str,
) -> Option<Vec<Option<Spanned<Condition>>>> {
    let items = read::array(found, value, place)?;
    Some(
        items
            .iter()
            .enumerate()
            .map(|(index, item)| {
                let at = element_of(place, index);
                let text = read::text(found, item, &at)?;
                // The condition keeps the ranges inside its own text; a finding goes on the
                // whole string, as for a model's `when`.
                let kind = match parse_condition(text) {
                    Ok(condition) if matches!(condition.left, Operand::Reading { .. }) => {
                        return Some(Spanned {
                            value: condition,
                            range: item.range,
                        });
                    }
                    Ok(_) => BenchKind::OperandNotAllowed,
                    Err(_) => BenchKind::ConditionInvalid,
                };
                found.add(kind, item.range, &at);
                None
            })
            .collect(),
    )
}

/// `[image]`: `<name> = "<path>"` or `<name> = { path, sha256, base, format }`, in file
/// order.
fn images(found: &mut Findings, value: &TreeValue, place: &str) -> Option<Vec<Image>> {
    let table = read::table(found, value, place)?;
    every(table.entries.iter().map(|entry| {
        let at = place_of(place, &entry.key);
        let name = read::key_name(found, entry, &at);
        let image = image(found, &entry.value, &at);
        let (name, (path, sha256, base, format)) = name.zip(image)?;
        Some(Image {
            name,
            path,
            sha256,
            base,
            format,
        })
    }))
}

type ImageParts = (
    Spanned<String>,
    Option<Digest>,
    Option<u64>,
    Option<ImageFormat>,
);

fn image(found: &mut Findings, value: &TreeValue, place: &str) -> Option<ImageParts> {
    let table = match &value.kind {
        TreeKind::Text(path) => {
            let path = Spanned {
                value: path.clone(),
                range: value.range,
            };
            return Some((path, None, None, None));
        }
        TreeKind::Table(table) => table,
        _ => {
            found.add(BenchKind::ValueType, value.range, place);
            return None;
        }
    };
    let mut path = None;
    let mut sha256 = Slot::Absent;
    let mut base = Slot::Absent;
    let mut format = Slot::Absent;
    for entry in &table.entries {
        let at = place_of(place, &entry.key);
        match entry.key.as_str() {
            "path" => path = read::spanned_text(found, &entry.value, &at),
            "sha256" => sha256 = Slot::of(digest(found, &entry.value, &at)),
            "base" => base = Slot::of(read::bounded::<u64>(found, &entry.value, &at)),
            "format" => {
                format = Slot::of(read::word(found, &entry.value, &at, ImageFormat::parse));
            }
            _ => found.add(BenchKind::KeyUnknown, entry.key_range, &at),
        }
    }
    read::require(found, table, place, &["path"]);
    let sha256 = sha256.optional()?.cloned();
    let base = base.optional()?.copied();
    let format = format.optional()?.copied();
    Some((path?, sha256, base, format))
}

/// A digest `sha256:` and 64 lowercase hexadecimal digits.
fn digest(found: &mut Findings, value: &TreeValue, place: &str) -> Option<Digest> {
    let text = read::text(found, value, place)?;
    let read = Digest::new(text);
    if read.is_none() {
        found.add(BenchKind::DigestInvalid, value.range, place);
    }
    read
}

/// `[var]`: the value by its TOML kind (OD-68 (b)). No meaning is read from the spelling of a
/// string; a quantity is written `{ quantity = "<quantity>" }`.
/// The table `var`: one item per key, so that a chain merges it key by key (judgment D-27).
fn vars(
    found: &mut Findings,
    value: &TreeValue,
    units: &UnitTable,
    place: &str,
    items: &mut Vec<Item>,
) {
    let Some(table) = read::table(found, value, place) else {
        return;
    };
    for entry in &table.entries {
        let at = place_of(place, &entry.key);
        let name = read::key_name(found, entry, &at);
        let value = var_value(found, &entry.value, units, &at);
        let var = name.zip(value).map(|(name, value)| Var { name, value });
        items.push(Item {
            at: entry.key_range.start,
            part: Part::Var(entry.key.clone(), var),
        });
    }
}

fn var_value(
    found: &mut Findings,
    value: &TreeValue,
    units: &UnitTable,
    place: &str,
) -> Option<VarValue> {
    match &value.kind {
        TreeKind::Text(text) => Some(VarValue::Text(text.clone())),
        TreeKind::Integer(number) => Some(VarValue::Int(*number)),
        TreeKind::Bool(flag) => Some(VarValue::Bool(*flag)),
        TreeKind::Table(table) => {
            let mut quantity = None;
            for entry in &table.entries {
                let at = place_of(place, &entry.key);
                match entry.key.as_str() {
                    "quantity" => quantity = read::quantity(found, &entry.value, units, None, &at),
                    _ => found.add(BenchKind::KeyUnknown, entry.key_range, &at),
                }
            }
            read::require(found, table, place, &["quantity"]);
            quantity.map(VarValue::Quantity)
        }
        _ => {
            found.add(BenchKind::ValueType, value.range, place);
            None
        }
    }
}
