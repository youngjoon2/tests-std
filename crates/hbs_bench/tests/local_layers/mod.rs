//! Package LB-N (contract change P2-C, ADR 0057; `hbs_bench.md` 33): the shared layer of schema
//! 2, the local layer's decoder and the layering of the two, held against the hand files of
//! `fixtures/s11/bench_layers/` (their trees declared here with `TreeBuilder`, token by token,
//! over the embedded bytes): the merged values and layers of `layered.cases`, the six refused
//! local layers with their `expected.diag`, and design 14's local layer over the example bench.

use hbs_bench::fixtures::TEXT_BENCH_DESK3;
use hbs_bench::local::{
    BenchLocal, DeviceLayers, LayeredBench, LocalDevice, decode_bench_local, layer_bench,
};
use hbs_bench::{Address, Bench, Device, decode_bench};
use hbs_schema::fixtures::{TreeBuilder, TreeItem, name};
use hbs_schema::language::Language;
use hbs_schema::{BenchLayer, Diagnostic, Layer, Spanned, Tree, TreeKind, TreeTable};
use proptest::prelude::*;

use crate::example_trees::tree_bench_desk3;
use crate::support::{assert_findings, error, lines, only, prefix, range};

const SHARED: &str = include_str!("../../../../fixtures/s11/bench_layers/desk3.bench.toml");
const LOCAL: &str = include_str!("../../../../fixtures/s11/bench_layers/desk3.bench.local.toml");
const LAYERED: &str = include_str!("../../../../fixtures/s11/bench_layers/layered.cases");
const EXAMPLE_LOCAL: &str =
    include_str!("../../../../fixtures/s11/bench_layers/example/desk3.bench.local.toml");

/// The refused local layers: the case folder, the file, its expected `hbs-diag 1` text.
const REFUSED: [(&str, &str, &str); 6] = [
    (
        "bench_name",
        include_str!(
            "../../../../fixtures/s11/bench_layers/refused/bench_name/desk3.bench.local.toml"
        ),
        include_str!("../../../../fixtures/s11/bench_layers/refused/bench_name/expected.diag"),
    ),
    (
        "driver",
        include_str!("../../../../fixtures/s11/bench_layers/refused/driver/desk3.bench.local.toml"),
        include_str!("../../../../fixtures/s11/bench_layers/refused/driver/expected.diag"),
    ),
    (
        "schema",
        include_str!("../../../../fixtures/s11/bench_layers/refused/schema/desk3.bench.local.toml"),
        include_str!("../../../../fixtures/s11/bench_layers/refused/schema/expected.diag"),
    ),
    (
        "unknown_device",
        include_str!(
            "../../../../fixtures/s11/bench_layers/refused/unknown_device/desk3.bench.local.toml"
        ),
        include_str!("../../../../fixtures/s11/bench_layers/refused/unknown_device/expected.diag"),
    ),
    (
        "unknown_key",
        include_str!(
            "../../../../fixtures/s11/bench_layers/refused/unknown_key/desk3.bench.local.toml"
        ),
        include_str!("../../../../fixtures/s11/bench_layers/refused/unknown_key/expected.diag"),
    ),
    (
        "wiring",
        include_str!("../../../../fixtures/s11/bench_layers/refused/wiring/desk3.bench.local.toml"),
        include_str!("../../../../fixtures/s11/bench_layers/refused/wiring/expected.diag"),
    ),
];

fn text(value: &str) -> TreeItem {
    TreeItem::text(value)
}

fn integer(value: i128) -> TreeItem {
    TreeItem::integer(value)
}

/// The tree of the shared layer `fixtures/s11/bench_layers/desk3.bench.toml` (schema 2), over
/// `text` (the hand file, or the same bytes with another schema number of one digit).
fn shared_tree(text_of: &str, schema: i128) -> Tree {
    let off = || TreeItem::boolean(false);
    TreeBuilder::new("s11 desk3.bench.toml", text_of)
        .pair("schema", integer(schema))
        .pair("name", text("desk3"))
        .header(&["device", "psu1"])
        .pair("driver", text("rigol.dp800"))
        .pair("expect", TreeItem::inline(vec![("model", text("DP832"))]))
        .header(&["device", "relay1"])
        .pair("driver", text("acme.relay8"))
        .pair(
            "settings",
            TreeItem::inline(vec![
                ("baud", integer(9600)),
                ("dtr", off()),
                ("rts", off()),
            ]),
        )
        .header(&["device", "t32"])
        .pair("driver", text("lauterbach.trace32"))
        .pair("address", text("tcp:localhost:20000"))
        .header(&["device", "con1"])
        .pair("driver", text("std.console"))
        .header(&["wiring"])
        .pair("probe", text("t32"))
        .pair("uart", text("con1"))
        .header(&["dut", "ecu_a", "wiring"])
        .pair("main", text("psu1.ch1"))
        .pair("ign", text("relay1.2"))
        .finish()
}

/// The tree of the accepted local layer `fixtures/s11/bench_layers/desk3.bench.local.toml`.
fn local_tree() -> Tree {
    let off = || TreeItem::boolean(false);
    TreeBuilder::new("s11 desk3.bench.local.toml", LOCAL)
        .pair("schema", integer(1))
        .pair("bench", text("desk3"))
        .header(&["device", "psu1"])
        .pair("address", text("tcp:192.0.2.10:5555"))
        .pair(
            "expect",
            TreeItem::inline(vec![
                ("model", text("DP832")),
                ("serial", text("EXAMPLE0101")),
            ]),
        )
        .header(&["device", "relay1"])
        .pair("address", text("serial:usb=FFFF:0001:EXAMPLE0001"))
        .pair(
            "settings",
            TreeItem::inline(vec![
                ("baud", integer(19200)),
                ("dtr", off()),
                ("rts", off()),
            ]),
        )
        .finish()
}

/// The tree of design 14's local layer `fixtures/s11/bench_layers/example/desk3.bench.local.toml`.
fn example_local_tree() -> Tree {
    TreeBuilder::new("s11 example/desk3.bench.local.toml", EXAMPLE_LOCAL)
        .pair("schema", integer(1))
        .pair("bench", text("desk3"))
        .header(&["device", "psu1"])
        .pair("address", text("tcp:192.0.2.20:5555"))
        .pair(
            "expect",
            TreeItem::inline(vec![
                ("model", text("DP832")),
                ("serial", text("EXAMPLE0102")),
            ]),
        )
        .header(&["device", "con1"])
        .pair("address", text("serial:usb=FFFF:0002:EXAMPLE0102"))
        .finish()
}

/// The tree of one refused local layer.
fn refused_tree(case: &str, file: &str) -> Tree {
    let builder = TreeBuilder::new(case, file);
    match case {
        "bench_name" => builder
            .pair("schema", integer(1))
            .pair("bench", text("desk4"))
            .header(&["device", "psu1"])
            .pair("address", text("tcp:192.0.2.10:5555")),
        "driver" => builder
            .pair("schema", integer(1))
            .pair("bench", text("desk3"))
            .header(&["device", "psu1"])
            .pair("driver", text("other.psu"))
            .pair("address", text("tcp:192.0.2.10:5555")),
        "schema" => builder
            .pair("schema", integer(2))
            .pair("bench", text("desk3")),
        "unknown_device" => builder
            .pair("schema", integer(1))
            .pair("bench", text("desk3"))
            .header(&["device", "psu9"])
            .pair("address", text("tcp:192.0.2.11:5555")),
        "unknown_key" => builder
            .pair("schema", integer(1))
            .pair("bench", text("desk3"))
            .header(&["device", "relay1"])
            .pair("address", text("serial:usb=FFFF:0001:EXAMPLE0001"))
            .pair("channel", integer(3)),
        "wiring" => builder
            .pair("schema", integer(1))
            .pair("bench", text("desk3"))
            .header(&["wiring"])
            .pair("main", text("psu1.ch2")),
        other => panic!("no refused case {other}"),
    }
    .finish()
}

/// The shared layer of the hand files, decoded without a finding.
fn shared() -> Bench {
    let decoded = decode_bench(&shared_tree(SHARED, 2), Some("desk3"));
    assert!(decoded.diagnostics.is_empty(), "{:#?}", decoded.diagnostics);
    decoded
        .value
        .unwrap_or_else(|| panic!("the shared layer decodes"))
}

/// The accepted local layer, decoded without a finding.
fn local() -> BenchLocal {
    let decoded = decode_bench_local(&local_tree(), Some("desk3"));
    assert!(decoded.diagnostics.is_empty(), "{:#?}", decoded.diagnostics);
    decoded
        .value
        .unwrap_or_else(|| panic!("the local layer decodes"))
}

fn layered(shared: &Bench, local: Option<&BenchLocal>) -> LayeredBench {
    let decoded = layer_bench(shared, local);
    assert!(decoded.diagnostics.is_empty(), "{:#?}", decoded.diagnostics);
    decoded
        .value
        .unwrap_or_else(|| panic!("the layers make a bench"))
}

/// The spelling of a layer in `layered.cases`.
fn spelled(layer: Option<BenchLayer>) -> &'static str {
    layer.map_or("none", |layer| layer.as_str())
}

/// The value of a scalar of an `expect` or `settings` table as `layered.cases` writes it.
fn scalar(kind: &TreeKind) -> String {
    match kind {
        TreeKind::Text(text) => text.clone(),
        TreeKind::Integer(number) => number.to_string(),
        TreeKind::Bool(flag) => flag.to_string(),
        other => panic!("not a scalar of the fixture: {other:?}"),
    }
}

fn table_text(table: &TreeTable) -> String {
    table
        .entries
        .iter()
        .map(|entry| format!("{}={}", entry.key, scalar(&entry.value.kind)))
        .collect::<Vec<_>>()
        .join(",")
}

/// The lines `<device>|<key>|<layer>|<value>` of a layered bench, in the order of
/// `layered.cases`: device by device, `driver`, then each layered key that has a layer, and
/// `address` always (`none` when neither layer writes one).
fn cases_of(layered: &LayeredBench) -> Vec<String> {
    let mut lines = Vec::new();
    assert_eq!(layered.bench.devices.len(), layered.layers.len());
    for (device, layer) in layered.bench.devices.iter().zip(&layered.layers) {
        let n = device.name.as_str();
        assert_eq!(layer.device, device.name);
        lines.push(format!(
            "{n}|driver|shared|{}",
            device.driver.value.as_str()
        ));
        let address = device
            .address
            .as_ref()
            .map(|a| format!("{}:{}", a.value.transport.as_str(), a.value.rest))
            .unwrap_or_default();
        lines.push(format!("{n}|address|{}|{address}", spelled(layer.address)));
        if let Some(unit) = layer.unit {
            let value = device.unit.map(|u| u.to_string()).unwrap_or_default();
            lines.push(format!("{n}|unit|{}|{value}", unit.as_str()));
        }
        if let Some(expect) = layer.expect {
            let value = device
                .expect
                .iter()
                .map(|(key, value)| format!("{}={value}", key.as_str()))
                .collect::<Vec<_>>()
                .join(",");
            lines.push(format!("{n}|expect|{}|{value}", expect.as_str()));
        }
        if let Some(settings) = layer.settings {
            let value = device.settings.as_ref().map(table_text).unwrap_or_default();
            lines.push(format!("{n}|settings|{}|{value}", settings.as_str()));
        }
    }
    lines
}

/// The findings in the form of `expected.diag` (`hbs-diag 1`): line and column (from 1, in
/// characters) of the range start, severity, layer, kind, range.
fn diag_text(file: &str, found: &[Diagnostic]) -> String {
    let mut out = String::from("hbs-diag 1\n");
    for finding in found {
        let before = &file[..finding.range.start];
        let line = before.bytes().filter(|byte| *byte == b'\n').count() + 1;
        let column = before.rsplit('\n').next().unwrap_or("").chars().count() + 1;
        out.push_str(&format!(
            "{line}:{column} {} {} {} {}..{}\n",
            finding.severity.as_str(),
            finding.layer.as_str(),
            finding.kind.0,
            finding.range.start,
            finding.range.end
        ));
    }
    out
}

/// `layered.cases` line by line: the shared layer of schema 2 under the accepted local layer.
/// Catches a local key that does not win, a shared key the local layer does not write that is
/// lost, a table merged inside instead of replaced (`settings` of `relay1`), a layer named
/// wrongly, and an address made up for a device neither layer gives one (`con1`).
#[test]
fn the_two_hand_layers_make_the_values_and_layers_of_layered_cases() {
    let cases = lines(LAYERED);
    assert_eq!(cases[0], "hbs-bench-layers 1");
    let layered = layered(&shared(), Some(&local()));
    assert_eq!(cases_of(&layered), cases[1..]);
    // The wiring and the per-profile wiring are the shared layer's.
    let shared = shared();
    assert_eq!(layered.bench.wiring, shared.wiring);
    assert_eq!(layered.bench.dut_wiring, shared.dut_wiring);
    assert_eq!(layered.bench.name, shared.name);
    // A local value keeps the range of the local file.
    let psu1 = &layered.bench.devices[0];
    let Some(address) = &psu1.address else {
        panic!("psu1 has the local address");
    };
    assert_eq!(address.range, only(LOCAL, "\"tcp:192.0.2.10:5555\""));
}

/// Schema 2 leaves `address` out; schema 1 needs it on every device; an unknown schema is its
/// own finding and the address is not checked against it. Catches an address made up for a
/// device of schema 2, a schema-2 rule that leaked into schema 1, and a third schema number.
#[test]
fn the_shared_layer_of_schema_2_may_leave_the_address_out() {
    let bench = shared();
    let addresses: Vec<(&str, bool)> = bench
        .devices
        .iter()
        .map(|device| (device.name.as_str(), device.address.is_some()))
        .collect();
    assert_eq!(
        addresses,
        [
            ("psu1", false),
            ("relay1", false),
            ("t32", true),
            ("con1", false)
        ]
    );

    let one = SHARED.replacen("schema = 2", "schema = 1", 1);
    let decoded = decode_bench(&shared_tree(&one, 1), Some("desk3"));
    assert!(decoded.value.is_none());
    // The finding of a missing key stands on the table, whose range is its header.
    let missing = |header: &str| error("key-missing", Layer::Structure, only(&one, header));
    assert_findings(
        &decoded.diagnostics,
        &[
            missing("[device.psu1]"),
            missing("[device.relay1]"),
            missing("[device.con1]"),
        ],
    );

    let three = SHARED.replacen("schema = 2", "schema = 3", 1);
    let decoded = decode_bench(&shared_tree(&three, 3), Some("desk3"));
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[error("schema-unknown", Layer::Structure, range(9, 10))],
    );
}

/// The six refused local layers give exactly their `expected.diag` (the decoder with the file
/// name's stem, then the layering over the shared layer). Catches a shared key the local layer
/// takes (`driver`, `[wiring]`), a device added by the local layer, a key let through, a
/// local layer read with the shared layer's schema numbers, a name rule left out, and a range
/// that is not the hand one.
#[test]
fn each_refused_local_layer_gives_its_hand_diagnostics() {
    let shared = shared();
    for (case, file, expected) in REFUSED {
        let decoded = decode_bench_local(&refused_tree(case, file), Some("desk3"));
        let mut found = decoded.diagnostics.clone();
        let layered = decoded
            .value
            .as_ref()
            .map(|local| layer_bench(&shared, Some(local)));
        if let Some(layered) = &layered {
            assert!(layered.value.is_none(), "{case}");
            found.extend(layered.diagnostics.iter().cloned());
        }
        assert_eq!(diag_text(file, &found), expected, "{case}");
        assert!(
            found
                .iter()
                .all(|f| !f.message_in(Language::English).is_empty()),
            "{case}"
        );
    }
}

/// A local layer the layering refuses gives no value, whatever else is right in it, and every
/// unknown device is named. Catches a bench built from the shared layer alone when the local
/// layer is refused (honesty 7), and a stop at the first unknown device.
#[test]
fn a_refused_local_layer_makes_no_bench() {
    let mut local = local();
    local.devices.push(LocalDevice {
        name: Spanned {
            value: name("psu8"),
            range: range(100, 104),
        },
        ..local.devices[0].clone()
    });
    local.devices.push(LocalDevice {
        name: Spanned {
            value: name("psu9"),
            range: range(110, 114),
        },
        ..local.devices[0].clone()
    });
    local.bench = Spanned {
        value: name("desk4"),
        range: range(19, 26),
    };
    let layered = layer_bench(&shared(), Some(&local));
    assert_eq!(layered.value, None);
    assert_findings(
        &layered.diagnostics,
        &[
            error("name-mismatch", Layer::Binding, range(19, 26)),
            error("local-device-unknown", Layer::Binding, range(100, 104)),
            error("local-device-unknown", Layer::Binding, range(110, 114)),
        ],
    );
}

/// Without a local layer the bench is the shared one and every value that is there is the
/// shared layer's; a local layer that writes no device is the same bench. Catches a layer
/// claimed for a key nobody wrote, and a value lost or added when nothing is layered.
#[test]
fn without_a_local_value_the_bench_is_the_shared_one() {
    let shared = shared();
    let alone = layered(&shared, None);
    assert_eq!(alone.bench, shared);
    let empty = BenchLocal {
        bench: Spanned {
            value: name("desk3"),
            range: range(19, 26),
        },
        devices: Vec::new(),
    };
    assert_eq!(layered(&shared, Some(&empty)), alone);
    let layer = |address, expect, settings| DeviceLayers {
        device: name("x"),
        address,
        unit: None,
        expect,
        settings,
    };
    let s = Some(BenchLayer::Shared);
    let expected = [
        ("psu1", layer(None, s, None)),
        ("relay1", layer(None, None, s)),
        ("t32", layer(s, None, None)),
        ("con1", layer(None, None, None)),
    ];
    for ((device, mut layers), got) in expected.into_iter().zip(&alone.layers) {
        layers.device = name(device);
        assert_eq!(*got, layers);
    }
}

/// An empty `expect = {}` of the local layer is a declaration: it clears the shared clues and
/// its layer is the local one; a device table without keys changes nothing. Catches an empty
/// table read as "not written".
#[test]
fn an_empty_local_expect_clears_the_shared_one() {
    let file = "schema = 1\nbench = \"desk3\"\n\n[device.psu1]\nexpect = {}\n\n[device.t32]\n";
    let tree = TreeBuilder::new("empty expect", file)
        .pair("schema", integer(1))
        .pair("bench", text("desk3"))
        .header(&["device", "psu1"])
        .pair("expect", TreeItem::inline(vec![]))
        .header(&["device", "t32"])
        .finish();
    let decoded = decode_bench_local(&tree, Some("desk3"));
    assert!(decoded.diagnostics.is_empty(), "{:#?}", decoded.diagnostics);
    let Some(local) = decoded.value else {
        panic!("the local layer decodes");
    };
    assert_eq!(local.devices[0].expect, Some(Vec::new()));
    assert_eq!(local.devices[1].address, None);
    let shared = shared();
    let layered = layered(&shared, Some(&local));
    assert!(layered.bench.devices[0].expect.is_empty());
    assert_eq!(layered.layers[0].expect, Some(BenchLayer::Local));
    assert_eq!(layered.bench.devices[2], shared.devices[2]);
    assert_eq!(layered.layers[2].address, Some(BenchLayer::Shared));
}

/// Every key of a local device is checked as the same key of a bench file, and a local layer
/// without `schema` or `bench` is refused. Catches a key the local layer reads by another rule
/// than the shared one, and a missing required key let through.
#[test]
fn the_keys_of_a_local_device_are_checked_as_the_shared_ones() {
    let file = "bench = \"desk3\"\n\n[device.psu1]\naddress = \"tcp\"\nunit = -1\nexpect = { model = 1 }\nsettings = 3\n";
    let tree = TreeBuilder::new("bad keys", file)
        .pair("bench", text("desk3"))
        .header(&["device", "psu1"])
        .pair("address", text("tcp"))
        .pair("unit", integer(-1))
        .pair("expect", TreeItem::inline(vec![("model", integer(1))]))
        .pair("settings", integer(3))
        .finish();
    let decoded = decode_bench_local(&tree, Some("desk3"));
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[
            error("key-missing", Layer::Structure, range(0, file.len())),
            error("address-invalid", Layer::Syntax, only(file, "\"tcp\"")),
            error("value-out-of-range", Layer::Structure, only(file, "-1")),
            error("value-type", Layer::Structure, prefix(only(file, "1 }"), 1)),
            error("value-type", Layer::Structure, prefix(only(file, "3\n"), 1)),
        ],
    );
}

/// Design 14's local layer over the example bench of schema 1: the local address and clues of
/// `psu1` and the local address of `con1` win, every other value stays the shared one. Catches a
/// local layer that only works over schema 2.
#[test]
fn design_14s_local_layer_lies_on_the_example_bench() {
    let shared = decode_bench(&tree_bench_desk3(), Some("desk3"));
    assert!(shared.diagnostics.is_empty(), "{:#?}", shared.diagnostics);
    let Some(shared) = shared.value else {
        panic!("the example bench decodes");
    };
    let local = decode_bench_local(&example_local_tree(), Some("desk3"));
    assert!(local.diagnostics.is_empty(), "{:#?}", local.diagnostics);
    let Some(local) = local.value else {
        panic!("design 14's local layer decodes");
    };
    let layered = layered(&shared, Some(&local));
    let lines = cases_of(&layered);
    assert_eq!(
        lines,
        [
            "psu1|driver|shared|rigol.dp800",
            "psu1|address|local|tcp:192.0.2.20:5555",
            "psu1|expect|local|model=DP832,serial=EXAMPLE0102",
            "relay1|driver|shared|acme.relay8",
            "relay1|address|shared|serial:usb=FFFF:0001:EXAMPLE0001",
            "relay1|settings|shared|baud=9600,dtr=false,rts=false",
            "t32|driver|shared|lauterbach.trace32",
            "t32|address|shared|tcp:localhost:20000",
            "con1|driver|shared|std.console",
            "con1|address|local|serial:usb=FFFF:0002:EXAMPLE0102",
            "con1|settings|shared|dtr=false,rts=false",
            "can1|driver|shared|std.can",
            "can1|address|shared|serial:usb=FFFF:0003:EXAMPLE0003",
        ]
    );
    // The shared text is the example's; the local text is the design block's.
    assert!(TEXT_BENCH_DESK3.contains("schema = 1"));
}

/// What a local device writes, key by key, for the property below.
#[derive(Clone, Debug)]
struct Written {
    address: Option<&'static str>,
    unit: Option<u32>,
    expect: Option<Vec<(&'static str, &'static str)>>,
    settings: bool,
}

fn writes() -> impl Strategy<Value = Option<Written>> {
    proptest::option::of(
        (
            proptest::option::of(prop_oneof![
                Just("tcp:192.0.2.30:5555"),
                Just("serial:COM99")
            ]),
            proptest::option::of(any::<u32>()),
            proptest::option::of(proptest::collection::vec(
                (Just("serial"), prop_oneof![Just("EXAMPLE0103"), Just("")]),
                0..2,
            )),
            any::<bool>(),
        )
            .prop_map(|(address, unit, expect, settings)| Written {
                address,
                unit,
                expect,
                settings,
            }),
    )
}

fn local_of(shared: &Bench, written: &[Option<Written>], settings: &TreeTable) -> BenchLocal {
    let devices = shared
        .devices
        .iter()
        .zip(written)
        .filter_map(|(device, written)| {
            let written = written.as_ref()?;
            Some(LocalDevice {
                name: Spanned {
                    value: device.name.clone(),
                    range: range(0, 0),
                },
                address: written.address.map(|text| {
                    let (transport, rest) = text.split_once(':').unwrap_or((text, ""));
                    Spanned {
                        value: Address {
                            transport: name(transport),
                            rest: rest.to_owned(),
                        },
                        range: range(0, 0),
                    }
                }),
                unit: written.unit,
                expect: written.expect.as_ref().map(|clues| {
                    clues
                        .iter()
                        .map(|(key, value)| (name(key), (*value).to_owned()))
                        .collect()
                }),
                settings: written.settings.then(|| settings.clone()),
            })
        })
        .collect();
    BenchLocal {
        bench: Spanned {
            value: shared.name.clone(),
            range: range(0, 0),
        },
        devices,
    }
}

/// The layer of one key: the local one when the local layer writes it, else the shared one
/// when the shared value is there, else none.
fn expected_layer(local: bool, shared: bool) -> Option<BenchLayer> {
    if local {
        Some(BenchLayer::Local)
    } else if shared {
        Some(BenchLayer::Shared)
    } else {
        None
    }
}

proptest! {
    /// For any choice of keys a local layer writes on the shared devices, each key takes the
    /// local value and layer when written and the shared value and layer otherwise, the device
    /// list is the shared one, and the same input gives the same answer (`hbs_bench.md` 33.3).
    /// Catches a key merged by a rule of another key, a value of one device on another, and an
    /// answer that depends on anything but its input.
    #[test]
    fn each_key_is_the_local_one_when_written_and_the_shared_one_otherwise(
        written in proptest::collection::vec(writes(), 4)
    ) {
        let shared = shared();
        let Some(settings) = local().devices[1].settings.clone() else {
            panic!("relay1 has local settings");
        };
        let local = local_of(&shared, &written, &settings);
        let first = layer_bench(&shared, Some(&local));
        prop_assert_eq!(&first, &layer_bench(&shared, Some(&local)));
        prop_assert!(first.diagnostics.is_empty());
        let Some(layered) = first.value else {
            panic!("a local layer of shared devices layers");
        };
        let names: Vec<_> = layered.bench.devices.iter().map(|d| d.name.clone()).collect();
        let shared_names: Vec<_> = shared.devices.iter().map(|d| d.name.clone()).collect();
        prop_assert_eq!(names, shared_names);
        for ((device, layers), (before, written)) in layered
            .bench
            .devices
            .iter()
            .zip(&layered.layers)
            .zip(shared.devices.iter().zip(&written))
        {
            let w = written.as_ref();
            let local_address = w.and_then(|w| w.address).is_some();
            let local_unit = w.and_then(|w| w.unit).is_some();
            let local_expect = w.and_then(|w| w.expect.as_ref()).is_some();
            let local_settings = w.is_some_and(|w| w.settings);
            prop_assert_eq!(
                layers.address,
                expected_layer(local_address, before.address.is_some())
            );
            prop_assert_eq!(layers.unit, expected_layer(local_unit, before.unit.is_some()));
            prop_assert_eq!(
                layers.expect,
                expected_layer(local_expect, !before.expect.is_empty())
            );
            prop_assert_eq!(
                layers.settings,
                expected_layer(local_settings, before.settings.is_some())
            );
            if !local_address {
                prop_assert_eq!(&device.address, &before.address);
            }
            if !local_unit {
                prop_assert_eq!(device.unit, before.unit);
            }
            if !local_expect {
                prop_assert_eq!(&device.expect, &before.expect);
            }
            if !local_settings {
                prop_assert_eq!(&device.settings, &before.settings);
            } else {
                prop_assert_eq!(device.settings.as_ref(), Some(&settings));
            }
            prop_assert_eq!(&device.driver, &before.driver);
            prop_assert_eq!(&device.name, &before.name);
        }
    }
}

/// A shared device with every key written keeps it under a local layer that names it with no
/// key. A helper of the property: the shared bench of the hand file has no unit.
#[test]
fn a_named_device_without_keys_changes_nothing() {
    let mut shared = shared();
    shared.devices[2].unit = Some(7);
    let local = BenchLocal {
        bench: Spanned {
            value: name("desk3"),
            range: range(0, 0),
        },
        devices: vec![LocalDevice {
            name: Spanned {
                value: name("t32"),
                range: range(0, 0),
            },
            address: None,
            unit: None,
            expect: None,
            settings: None,
        }],
    };
    let layered = layered(&shared, Some(&local));
    let t32: &Device = &layered.bench.devices[2];
    assert_eq!(*t32, shared.devices[2]);
    assert_eq!(layered.layers[2].unit, Some(BenchLayer::Shared));
}

const WIZARD_SHARED: &str =
    include_str!("../../../../fixtures/s16/bench_wizard/new/desk.bench.toml");
const WIZARD_LOCAL: &str =
    include_str!("../../../../fixtures/s16/bench_wizard/new/desk.bench.local.toml");

/// Package UXR-W3H (`hbs_bench.md` 「계약 변경 UXR-C4」, properties 1 to 3): the hand files of
/// the setup wizard's new bench, `fixtures/s16/bench_wizard/new/` (their trees declared token by
/// token over the embedded bytes). The shared layer decodes as schema 2 without a finding and
/// no device has an address or an expected identity; the local layer decodes without a
/// finding, names the shared layer's bench and only its devices; layered, the address and the
/// expected identity are the local layer's. Catches a wizard reference that writes the address
/// or the serial to the shared layer, and a local layer of another bench.
#[test]
fn the_wizards_hand_layers_keep_this_pcs_values_local() {
    let shared = TreeBuilder::new("s16 new/desk.bench.toml", WIZARD_SHARED)
        .pair("schema", integer(2))
        .pair("name", text("desk"))
        .header(&["device", "fan"])
        .pair("driver", text("demo.fan_ascii"))
        .header(&["wiring"])
        .pair("cooler", text("fan"))
        .finish();
    let local = TreeBuilder::new("s16 new/desk.bench.local.toml", WIZARD_LOCAL)
        .pair("schema", integer(1))
        .pair("bench", text("desk"))
        .header(&["device", "fan"])
        .pair("address", text("serial:usb=FFFF:0001:EXAMPLE0001"))
        .pair(
            "expect",
            TreeItem::inline(vec![("serial", text("EXAMPLE_APPROVED"))]),
        )
        .finish();
    let shared = decode_bench(&shared, Some("desk"));
    assert!(shared.diagnostics.is_empty(), "{:#?}", shared.diagnostics);
    let shared = shared
        .value
        .unwrap_or_else(|| panic!("the shared layer decodes"));
    assert!(
        shared
            .devices
            .iter()
            .all(|d| d.address.is_none() && d.expect.is_empty())
    );
    let local = decode_bench_local(&local, Some("desk"));
    assert!(local.diagnostics.is_empty(), "{:#?}", local.diagnostics);
    let local = local
        .value
        .unwrap_or_else(|| panic!("the local layer decodes"));
    assert_eq!(local.bench.value, shared.name);
    let layered = layered(&shared, Some(&local));
    assert_eq!(layered.layers.len(), 1);
    assert_eq!(layered.layers[0].address, Some(BenchLayer::Local));
    assert_eq!(layered.layers[0].expect, Some(BenchLayer::Local));
}
