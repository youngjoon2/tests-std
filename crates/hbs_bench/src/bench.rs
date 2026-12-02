//! A bench file (`*.bench.toml`): the device instances of one desk and the wiring of roles to
//! them, common and per DUT profile (design 2, design 14). Schema 2 (contract change P2-C, ADR
//! 0057; `hbs_bench.md` 33.1) is schema 1 with a device's `address` optional: the address of
//! this PC can then come from the bench's local layer ([`crate::local`]).

use hbs_schema::{
    Decoded, Name, Spanned, Tree, TreeEntry, TreeKind, TreeTable, TreeValue, TypeName,
};

use crate::kind::BenchKind;
use crate::read::{self, Findings, every, place_of};

/// The most segments a wiring target has after its device: an endpoint and a channel.
const TARGET_SEGMENTS_MAX: usize = 2;

/// The schema numbers of a bench file: 1 (`address` required) and 2 (`address` optional,
/// `hbs_bench.md` 33.1).
const BENCH_SCHEMAS: [i128; 2] = [1, 2];

/// The schema whose devices must write `address` (schema 2 may leave it out).
const ADDRESS_REQUIRED_SCHEMA: i128 = 1;

/// One bench file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Bench {
    pub name: Name,
    /// `[device.<name>]`, in file order.
    pub devices: Vec<Device>,
    /// `[wiring]`: the wires every DUT profile shares, in file order.
    pub wiring: Vec<Wire>,
    /// `[dut.<profile>.wiring]`, in file order.
    pub dut_wiring: Vec<DutWiring>,
}

/// One device instance of a bench.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Device {
    pub name: Name,
    /// The driver id as written (`rigol.dp800`). Whether a pack declares it is the registry's
    /// question.
    pub driver: Spanned<TypeName>,
    /// `None`: the file does not write an address (schema 2 only, `hbs_bench.md` 33.1). Never
    /// filled with a default: a device without an address is `쓸 수 없음(주소 없음)` wherever
    /// it would be opened (33.4). In a layered bench ([`crate::local::layer_bench`]) the range
    /// is in the file of the layer that wrote the value.
    pub address: Option<Spanned<Address>>,
    /// The station number of an instance on a shared bus. `None` when not written.
    pub unit: Option<u32>,
    /// `expect`: identity clues the device should report, in file order, as written.
    pub expect: Vec<(Name, String)>,
    /// `settings` as written. Holding it against the driver's settings schema is the plan's
    /// check (contract 25 widening, `hbs_bench.md` 31.8), never the decoder's.
    pub settings: Option<TreeTable>,
}

/// A device address: the transport and the rest as written (`tcp:192.0.2.10:5555` is
/// transport `tcp`, rest `192.0.2.10:5555`). The decoder does not read the rest: its form per
/// transport and its normal form are [`TransportAddress::read`](crate::TransportAddress::read)'s.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Address {
    pub transport: Name,
    pub rest: String,
}

/// One wire: a role to `instance[.endpoint][.channel]`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Wire {
    pub role: Name,
    pub target: Spanned<WireTarget>,
}

/// The target of a wire: the device and zero, one or two more segments, as written (`ch1`,
/// `2`). Which segment is an endpoint and which a channel is decided by
/// [`resolve_wiring`](crate::resolve_wiring) against what the opened device reports.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WireTarget {
    pub device: Name,
    pub rest: Vec<String>,
}

/// The wires of one DUT profile.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DutWiring {
    pub dut: Name,
    pub wires: Vec<Wire>,
}

/// Decodes the tree of a `*.bench.toml`. `expected_name` is the file name without
/// `.bench.toml`, or `None` when the caller does not check the name rule.
///
/// `schema` is 1 or 2. A device of a schema-1 file must write `address`; a device of a
/// schema-2 file may leave it out. When `schema` itself has a finding, whether a device must
/// write `address` is not checked.
///
/// The value is `None` when any diagnostic is an error. Whether a driver is declared by a
/// pack, what the rest of an address means (that is
/// [`TransportAddress::read`](crate::TransportAddress::read), called apart), and what
/// `settings` holds are not looked at here; whether a wire's device is on the bench and a role
/// is wired twice are [`resolve_wiring`](crate::resolve_wiring)'s answers.
pub fn decode_bench(tree: &Tree, expected_name: Option<&str>) -> Decoded<Bench> {
    let mut found = Findings::new();
    let root = &tree.root;
    let mut name = None;
    let mut devices = Some(Vec::new());
    let mut wiring = Some(Vec::new());
    let mut dut_wiring = Some(Vec::new());
    // Whether a device must write `address` depends on `schema`: required in schema 1,
    // optional in schema 2, and not checked when `schema` has a finding of its own (missing,
    // unknown, not an integer), as a check that depends on a value with a finding is not made.
    let address_required = matches!(
        root.get("schema").map(|entry| &entry.value.kind),
        Some(TreeKind::Integer(ADDRESS_REQUIRED_SCHEMA))
    );
    let read_device = |found: &mut Findings, item: &TreeEntry, place: &str| {
        device(found, item, place, address_required)
    };
    for entry in &root.entries {
        let key = entry.key.as_str();
        let value = &entry.value;
        match key {
            "schema" => schema(&mut found, value, key),
            "name" => name = read::own_name(&mut found, entry, expected_name),
            "device" => devices = table_of(&mut found, value, key, read_device),
            "wiring" => wiring = wires(&mut found, value, key),
            "dut" => dut_wiring = table_of(&mut found, value, key, profile_wires),
            _ => found.add(BenchKind::KeyUnknown, entry.key_range, key),
        }
    }
    read::require(&mut found, root, "", &["schema", "name"]);
    let bench = match (name, devices, wiring, dut_wiring) {
        (Some(name), Some(devices), Some(wiring), Some(dut_wiring)) => Some(Bench {
            name,
            devices,
            wiring,
            dut_wiring,
        }),
        _ => None,
    };
    found.finish(bench)
}

/// `schema` of a bench file: the integer 1 or 2. Any other integer is `schema-unknown`, and its
/// words name both numbers this version reads.
fn schema(found: &mut Findings, value: &TreeValue, place: &str) {
    match value.kind {
        TreeKind::Integer(number) if BENCH_SCHEMAS.contains(&number) => {}
        TreeKind::Integer(_) => found.add_words(
            BenchKind::SchemaUnknown,
            value.range,
            format!("{place}: Unknown schema version. Supported versions: 1, 2."),
            format!("{place}: 이 판이 모르는 스키마 번호다. 아는 번호는 1, 2이다"),
        ),
        _ => found.add(BenchKind::ValueType, value.range, place),
    }
}

/// A table whose entries are read one by one, in key order.
pub(crate) fn table_of<T>(
    found: &mut Findings,
    value: &TreeValue,
    place: &str,
    item: impl Fn(&mut Findings, &TreeEntry, &str) -> Option<T>,
) -> Option<Vec<T>> {
    let table = read::table(found, value, place)?;
    every(
        table
            .entries
            .iter()
            .map(|entry| item(found, entry, &place_of(place, &entry.key))),
    )
}

/// `[device.<name>]`. `address_required`: the file's schema is 1.
fn device(
    found: &mut Findings,
    item: &TreeEntry,
    place: &str,
    address_required: bool,
) -> Option<Device> {
    let name = read::key_name(found, item, place);
    let table = read::table(found, &item.value, place)?;
    let mut driver = None;
    let mut address = Some(None);
    let mut unit = Some(None);
    let mut expect = Some(Vec::new());
    let mut settings = Some(None);
    for entry in &table.entries {
        let at = place_of(place, &entry.key);
        let value = &entry.value;
        match entry.key.as_str() {
            "driver" => {
                driver = read::dotted_name(found, value, &at).map(|id| Spanned {
                    value: id,
                    range: value.range,
                });
            }
            "address" => address = device_address(found, value, &at).map(Some),
            "unit" => unit = read::bounded::<u32>(found, value, &at).map(Some),
            "expect" => expect = table_of(found, value, &at, clue),
            "settings" => settings = read::table(found, value, &at).cloned().map(Some),
            _ => found.add(BenchKind::KeyUnknown, entry.key_range, &at),
        }
    }
    let required: &[&str] = if address_required {
        &["driver", "address"]
    } else {
        &["driver"]
    };
    read::require(found, table, place, required);
    Some(Device {
        name: name?,
        driver: driver?,
        address: address?,
        unit: unit?,
        expect: expect?,
        settings: settings?,
    })
}

/// `address`: `<transport>:<rest>`. The text before the first `:` is a name; the rest is not
/// empty and is kept as written (its form per transport is read apart, `hbs_bench.md` 31.2).
pub(crate) fn device_address(
    found: &mut Findings,
    value: &TreeValue,
    place: &str,
) -> Option<Spanned<Address>> {
    let text = read::text(found, value, place)?;
    let address = text.split_once(':').and_then(|(transport, rest)| {
        let transport = Name::new(transport)?;
        let written = !rest.is_empty();
        written.then(|| Address {
            transport,
            rest: rest.to_owned(),
        })
    });
    if address.is_none() {
        found.add(BenchKind::AddressInvalid, value.range, place);
    }
    address.map(|address| Spanned {
        value: address,
        range: value.range,
    })
}

/// One entry of `expect`: a name and the text as written.
pub(crate) fn clue(found: &mut Findings, entry: &TreeEntry, place: &str) -> Option<(Name, String)> {
    let name = read::key_name(found, entry, place);
    let text = read::text(found, &entry.value, place).map(str::to_owned);
    name.zip(text)
}

/// `[dut.<profile>]`: the table `wiring` and nothing else.
fn profile_wires(found: &mut Findings, item: &TreeEntry, place: &str) -> Option<DutWiring> {
    let dut = read::key_name(found, item, place);
    let table = read::table(found, &item.value, place)?;
    let mut wired = Some(Vec::new());
    for entry in &table.entries {
        let at = place_of(place, &entry.key);
        match entry.key.as_str() {
            "wiring" => wired = wires(found, &entry.value, &at),
            _ => found.add(BenchKind::KeyUnknown, entry.key_range, &at),
        }
    }
    Some(DutWiring {
        dut: dut?,
        wires: wired?,
    })
}

/// A wiring table: `<role> = "<target>"` per entry, in key order.
fn wires(found: &mut Findings, value: &TreeValue, place: &str) -> Option<Vec<Wire>> {
    table_of(found, value, place, wire)
}

fn wire(found: &mut Findings, entry: &TreeEntry, place: &str) -> Option<Wire> {
    let role = read::key_name(found, entry, place);
    let target = read::text(found, &entry.value, place).and_then(|text| {
        let target = wire_target(text);
        if target.is_none() {
            found.add(BenchKind::WireInvalid, entry.value.range, place);
        }
        target
    });
    let (role, target) = role.zip(target)?;
    Some(Wire {
        role,
        target: Spanned {
            value: target,
            range: entry.value.range,
        },
    })
}

/// `<device>[.<segment>[.<segment>]]`: the device is a name; each segment is not empty and is
/// kept as written.
fn wire_target(text: &str) -> Option<WireTarget> {
    let mut pieces = text.split('.');
    let device = Name::new(pieces.next()?)?;
    let rest: Vec<String> = pieces.map(str::to_owned).collect();
    let shaped =
        rest.len() <= TARGET_SEGMENTS_MAX && rest.iter().all(|segment| !segment.is_empty());
    shaped.then_some(WireTarget { device, rest })
}

/// The wires of profile `dut`: the common wires of `[wiring]`, then the wires of
/// `[dut.<dut>.wiring]`, each in file order. A wire written in both places is in the list
/// twice: [`resolve_wiring`](crate::resolve_wiring) reports it, nothing here overrides.
pub fn wires_for(bench: &Bench, dut: &Name) -> Vec<Wire> {
    let mut wires = bench.wiring.clone();
    for profile in bench
        .dut_wiring
        .iter()
        .filter(|profile| profile.dut == *dut)
    {
        wires.extend(profile.wires.iter().cloned());
    }
    wires
}
