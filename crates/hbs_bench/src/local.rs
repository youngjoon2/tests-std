//! The local layer of a bench (contract change P2-C, ADR 0057; `hbs_bench.md` 33): the file
//! `<name>.bench.local.toml` beside the shared `<name>.bench.toml`, which changes only the
//! `address`, `unit`, `expect` and `settings` of devices the shared layer declares, key by key,
//! and the bench both layers make with the layer of every value.
//!
//! The layer of a value is `hbs_schema::BenchLayer` (one spelling table with the record). The
//! decoder reads one file's tree ([`decode_bench_local`]); the layering ([`layer_bench`]) takes
//! the two decoded values and never decodes again: a key of the local layer was checked by the
//! same rule as the same key of the shared layer. Where the local layer is and whether it could
//! be read is `hbs_files::bench_layers`; this crate reads no file.

use hbs_schema::{BenchLayer, Decoded, Name, Spanned, Tree, TreeEntry, TreeTable, TreeValue};

use crate::bench::{Address, Bench, Device, clue, device_address, table_of};
use crate::kind::BenchKind;
use crate::read::{self, Findings, place_of};

/// The suffix of a local layer's file name (`desk3.bench.local.toml`).
pub const LOCAL_SUFFIX: &str = ".bench.local.toml";

/// The keys of the root that belong to the shared layer: a local layer that writes one is
/// refused with `local-key-not-allowed` (`hbs_bench.md` 33.2).
const SHARED_ROOT_KEYS: [&str; 3] = ["name", "wiring", "dut"];

/// The key of a device that belongs to the shared layer.
const SHARED_DEVICE_KEY: &str = "driver";

/// One decoded local layer file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BenchLocal {
    /// `bench`: the name of the shared layer this layer belongs to.
    pub bench: Spanned<Name>,
    /// `[device.<name>]`, in file order.
    pub devices: Vec<LocalDevice>,
}

/// The keys one device of a local layer writes. `None`: the layer does not write that key,
/// so the shared layer's value stays.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LocalDevice {
    /// The device's name with the range of its key (`psu1` of `[device.psu1]`).
    pub name: Spanned<Name>,
    pub address: Option<Spanned<Address>>,
    pub unit: Option<u32>,
    /// `expect` as written; an empty table is a declaration (it clears the shared one).
    pub expect: Option<Vec<(Name, String)>>,
    pub settings: Option<TreeTable>,
}

/// The layer of each of a device's four layered keys in a layered bench. `None`: neither
/// layer writes the key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DeviceLayers {
    pub device: Name,
    pub address: Option<BenchLayer>,
    pub unit: Option<BenchLayer>,
    pub expect: Option<BenchLayer>,
    pub settings: Option<BenchLayer>,
}

/// The bench both layers make, and the layers of its devices' values in the order of
/// `bench.devices`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayeredBench {
    pub bench: Bench,
    pub layers: Vec<DeviceLayers>,
}

/// Decodes the tree of a `<name>.bench.local.toml`. `expected_name` is the file name without
/// [`LOCAL_SUFFIX`], or `None` when the caller does not check the name rule (`hbs_bench.md`
/// 33.2).
///
/// The root takes `schema` (the integer 1: the local layer counts its schema apart from the
/// shared layer's), `bench` (a name, the shared layer's `name`) and `device`. A key of the
/// shared layer (`name`, `wiring`, `dut` at the root, `driver` in a device) is
/// `local-key-not-allowed` on that key; any other key is `key-unknown`. A device takes
/// `address`, `unit`, `expect` and `settings`, each checked as the same key of a bench file
/// (19). The value is `None` when any diagnostic is an error. Whether a device is one the shared
/// layer declares is [`layer_bench`]'s answer.
pub fn decode_bench_local(tree: &Tree, expected_name: Option<&str>) -> Decoded<BenchLocal> {
    let mut found = Findings::new();
    let root = &tree.root;
    let mut bench = None;
    let mut devices = Some(Vec::new());
    for entry in &root.entries {
        let key = entry.key.as_str();
        let value = &entry.value;
        match key {
            "schema" => read::schema(&mut found, value, key),
            "bench" => {
                bench = read::own_name(&mut found, entry, expected_name).map(|name| Spanned {
                    value: name,
                    range: value.range,
                });
            }
            "device" => devices = table_of(&mut found, value, key, local_device),
            _ if SHARED_ROOT_KEYS.contains(&key) => {
                found.add(BenchKind::LocalKeyNotAllowed, entry.key_range, key);
            }
            _ => found.add(BenchKind::KeyUnknown, entry.key_range, key),
        }
    }
    read::require(&mut found, root, "", &["schema", "bench"]);
    let local = match (bench, devices) {
        (Some(bench), Some(devices)) => Some(BenchLocal { bench, devices }),
        _ => None,
    };
    found.finish(local)
}

/// `[device.<name>]` of a local layer: the four keys a local layer may write, each optional.
fn local_device(found: &mut Findings, item: &TreeEntry, place: &str) -> Option<LocalDevice> {
    let name = read::key_name(found, item, place).map(|name| Spanned {
        value: name,
        range: item.key_range,
    });
    let table = read::table(found, &item.value, place)?;
    let mut address = Some(None);
    let mut unit = Some(None);
    let mut expect = Some(None);
    let mut settings = Some(None);
    for entry in &table.entries {
        let at = place_of(place, &entry.key);
        let value: &TreeValue = &entry.value;
        match entry.key.as_str() {
            "address" => address = device_address(found, value, &at).map(Some),
            "unit" => unit = read::bounded::<u32>(found, value, &at).map(Some),
            "expect" => expect = table_of(found, value, &at, clue).map(Some),
            "settings" => settings = read::table(found, value, &at).cloned().map(Some),
            SHARED_DEVICE_KEY => found.add(BenchKind::LocalKeyNotAllowed, entry.key_range, &at),
            _ => found.add(BenchKind::KeyUnknown, entry.key_range, &at),
        }
    }
    Some(LocalDevice {
        name: name?,
        address: address?,
        unit: unit?,
        expect: expect?,
        settings: settings?,
    })
}

/// The bench the shared layer and the local layer make (`None`: no local layer), each value
/// with the layer that wrote it (`hbs_bench.md` 33.3).
///
/// - Without a local layer the answer is `shared` as it is, and the layer of every key that has
///   a value is [`BenchLayer::Shared`].
/// - A local layer whose `bench` is not the shared layer's `name` is `name-mismatch` on its
///   `bench` value, and a device of the local layer the shared layer does not declare is
///   `local-device-unknown` on its name: no value. Every such finding is made.
/// - Otherwise, device by device and key by key, a key the local layer writes takes the local
///   value and [`BenchLayer::Local`] (an empty `expect` included: it clears the shared clues), a
///   key it does not write keeps the shared value and [`BenchLayer::Shared`], and a key neither
///   layer gives a value has no value and no layer. Nothing inside `expect` or `settings` is
///   merged. A shared `expect` without clues has no value: the bench model does not tell a
///   written empty table from none.
/// - The devices, the wiring and the per-profile wiring are the shared layer's, in its order.
///
/// The ranges of the findings are in the local file; the range of a value is in the file of
/// its layer.
pub fn layer_bench(shared: &Bench, local: Option<&BenchLocal>) -> Decoded<LayeredBench> {
    let mut found = Findings::new();
    let Some(local) = local else {
        let layers = shared.devices.iter().map(shared_layers).collect();
        return found.finish(Some(LayeredBench {
            bench: shared.clone(),
            layers,
        }));
    };
    if local.bench.value != shared.name {
        found.add_words(
            BenchKind::NameMismatch,
            local.bench.range,
            format!(
                "bench: The name differs from the shared bench file's name {}.",
                shared.name.as_str()
            ),
            format!(
                "bench: 이름이 공용 벤치 파일의 이름과 다르다. 공용 벤치 파일의 이름: {}",
                shared.name.as_str()
            ),
        );
    }
    for device in &local.devices {
        if !shared
            .devices
            .iter()
            .any(|declared| declared.name == device.name.value)
        {
            let name = device.name.value.as_str();
            found.add_words(
                BenchKind::LocalDeviceUnknown,
                device.name.range,
                format!("device.{name}: The shared bench file declares no device of this name."),
                format!("device.{name}: 공용 벤치 파일에 그 이름의 장비가 없다"),
            );
        }
    }
    let mut bench = shared.clone();
    let mut layers = Vec::with_capacity(shared.devices.len());
    for device in &mut bench.devices {
        let mut layer = shared_layers(device);
        if let Some(written) = local
            .devices
            .iter()
            .find(|written| written.name.value == device.name)
        {
            if let Some(address) = &written.address {
                device.address = Some(address.clone());
                layer.address = Some(BenchLayer::Local);
            }
            if let Some(unit) = written.unit {
                device.unit = Some(unit);
                layer.unit = Some(BenchLayer::Local);
            }
            if let Some(expect) = &written.expect {
                device.expect.clone_from(expect);
                layer.expect = Some(BenchLayer::Local);
            }
            if let Some(settings) = &written.settings {
                device.settings = Some(settings.clone());
                layer.settings = Some(BenchLayer::Local);
            }
        }
        layers.push(layer);
    }
    found.finish(Some(LayeredBench { bench, layers }))
}

/// The layers of a shared device's values: [`BenchLayer::Shared`] for each key with a value.
fn shared_layers(device: &Device) -> DeviceLayers {
    let shared = |written: bool| written.then_some(BenchLayer::Shared);
    DeviceLayers {
        device: device.name.clone(),
        address: shared(device.address.is_some()),
        unit: shared(device.unit.is_some()),
        expect: shared(!device.expect.is_empty()),
        settings: shared(device.settings.is_some()),
    }
}
