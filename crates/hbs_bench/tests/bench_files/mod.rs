//! The bench file (`hbs_bench.md` 19), row by row: the root, `[device.<name>]`, the wiring
//! tables, `[dut.<profile>]`, and each finding with its kind, layer and range. Each text is
//! TOML written here; its tree is built by hand with `TreeBuilder` over that text.

use hbs_bench::{Address, Bench, Device, DutWiring, Wire, WireTarget, decode_bench};
use hbs_schema::fixtures::{TreeBuilder, TreeItem, name, type_name};
use hbs_schema::{Decoded, Layer, Spanned, Tree};

use crate::support::{assert_findings, cut, error, only, prefix, whole};

const HEAD: &str = "schema = 1\nname = \"desk\"\n";

fn head<'a>(fixture: &'a str, text: &'a str) -> TreeBuilder<'a> {
    TreeBuilder::new(fixture, text)
        .pair("schema", TreeItem::integer(1))
        .pair("name", TreeItem::text("desk"))
}

fn bench_of(
    fixture: &'static str,
    lines: &str,
    declare: impl FnOnce(TreeBuilder<'_>) -> TreeBuilder<'_>,
) -> (String, Decoded<Bench>) {
    let text = format!("{HEAD}{lines}");
    let tree: Tree = declare(head(fixture, &text)).finish();
    let decoded = decode_bench(&tree, Some("desk"));
    (text, decoded)
}

fn clean(decoded: Decoded<Bench>) -> Bench {
    assert!(
        decoded.diagnostics.is_empty(),
        "findings: {:#?}",
        decoded.diagnostics
    );
    decoded.value.unwrap_or_else(|| panic!("no bench"))
}

/// `schema` and `name` are required; the name is the file's (`.bench.toml` cut off); a key
/// no schema knows is `key-unknown`. A schema other than 1 and 2 is `schema-unknown` (schema 2
/// is the bench with optional addresses since package LB-N, `local_layers`).
#[test]
fn the_root_has_a_schema_a_name_and_known_keys() {
    let text = "schema = 3\nname = \"desk\"\ncolour = \"red\"\n";
    let tree = TreeBuilder::new("root", text)
        .pair("schema", TreeItem::integer(3))
        .pair("name", TreeItem::text("desk"))
        .pair("colour", TreeItem::text("red"))
        .finish();
    let decoded = decode_bench(&tree, Some("desk"));
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[
            error("schema-unknown", Layer::Structure, only(text, "3")),
            error("key-unknown", Layer::Structure, only(text, "colour")),
        ],
    );

    let (text, decoded) = bench_of("name", "", |b| b);
    assert_eq!(clean(decoded).name, name("desk"));
    let tree = head("mismatch", &text).finish();
    let decoded = decode_bench(&tree, Some("desk3"));
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[error(
            "name-mismatch",
            Layer::Binding,
            only(&text, "\"desk\""),
        )],
    );

    let text = "[wiring]\n";
    let tree = TreeBuilder::new("empty", text).header(&["wiring"]).finish();
    let decoded = decode_bench(&tree, None);
    let missing = error("key-missing", Layer::Structure, whole(text));
    assert_findings(&decoded.diagnostics, &[missing.clone(), missing]);
}

/// A device: a dot-qualified driver id and an address, both kept with their ranges; `unit`,
/// `expect` and `settings` when written.
#[test]
fn a_device_decodes_with_what_it_writes() {
    let lines = "\n[device.psu]\ndriver = \"acme.psu\"\naddress = \"tcp:192.0.2.10:5555\"\nunit = 4294967295\nexpect = { model = \"X1\", serial = \"EXAMPLE0001\" }\nsettings = { baud = 9600 }\n\n[device.con]\ndriver = \"std.console\"\naddress = \"serial:usb=FFFF:0002:EXAMPLE0002\"\n";
    let (text, decoded) = bench_of("devices", lines, |b| {
        b.header(&["device", "psu"])
            .pair("driver", TreeItem::text("acme.psu"))
            .pair("address", TreeItem::text("tcp:192.0.2.10:5555"))
            .pair("unit", TreeItem::integer(4_294_967_295))
            .pair(
                "expect",
                TreeItem::inline(vec![
                    ("model", TreeItem::text("X1")),
                    ("serial", TreeItem::text("EXAMPLE0001")),
                ]),
            )
            .pair(
                "settings",
                TreeItem::inline(vec![("baud", TreeItem::integer(9600))]),
            )
            .header(&["device", "con"])
            .pair("driver", TreeItem::text("std.console"))
            .pair(
                "address",
                TreeItem::text("serial:usb=FFFF:0002:EXAMPLE0002"),
            )
    });
    let bench = clean(decoded);
    let psu = &bench.devices[0];
    assert_eq!(psu.name, name("psu"));
    assert_eq!(
        psu.driver,
        Spanned {
            value: type_name("acme.psu"),
            range: only(&text, "\"acme.psu\""),
        }
    );
    assert_eq!(
        psu.address,
        Some(Spanned {
            value: Address {
                transport: name("tcp"),
                rest: "192.0.2.10:5555".to_owned(),
            },
            range: only(&text, "\"tcp:192.0.2.10:5555\""),
        })
    );
    assert_eq!(psu.unit, Some(u32::MAX));
    assert_eq!(
        psu.expect,
        vec![
            (name("model"), "X1".to_owned()),
            (name("serial"), "EXAMPLE0001".to_owned()),
        ]
    );
    let settings = psu.settings.as_ref().expect("settings");
    assert_eq!(settings.range, only(&text, "{ baud = 9600 }"));
    assert_eq!(settings.entries[0].key, "baud");
    let con = &bench.devices[1];
    assert_eq!(
        (con.unit, con.expect.is_empty(), con.settings.is_none()),
        (None, true, true)
    );
}

/// The driver is a dot-qualified name (a bare name and a type id are not); the address is
/// `<transport>:<rest>` with a name before the first `:` and a rest that is not empty; `unit`
/// fits `u32`; `expect` holds strings; `driver` and `address` are required.
#[test]
fn a_device_has_the_findings_of_its_keys() {
    let lines = "\n[device.a]\ndriver = \"console\"\naddress = \"tcp\"\nunit = -1\n\n[device.b]\ndriver = \"supply@1\"\naddress = \"tcp:\"\nunit = 4294967296\n\n[device.c]\ndriver = \"acme..x\"\naddress = \"2tcp:x\"\nunit = \"1\"\nexpect = { model = 1 }\ncolour = \"red\"\n\n[device.d]\naddress = \":x\"\n\n[device.\"e-f\"]\ndriver = \"acme.x\"\naddress = \"tcp:x\"\n";
    let (text, decoded) = bench_of("devices_refused", lines, |b| {
        b.header(&["device", "a"])
            .pair("driver", TreeItem::text("console"))
            .pair("address", TreeItem::text("tcp"))
            .pair("unit", TreeItem::integer(-1))
            .header(&["device", "b"])
            .pair("driver", TreeItem::text("supply@1"))
            .pair("address", TreeItem::text("tcp:"))
            .pair("unit", TreeItem::integer(4_294_967_296))
            .header(&["device", "c"])
            .pair("driver", TreeItem::text("acme..x"))
            .pair("address", TreeItem::text("2tcp:x"))
            .pair("unit", TreeItem::text("1"))
            .pair(
                "expect",
                TreeItem::inline(vec![("model", TreeItem::integer(1))]),
            )
            .pair("colour", TreeItem::text("red"))
            .header(&["device", "d"])
            .pair("address", TreeItem::text(":x"))
            .header(&["device", "\"e-f\""])
            .pair("driver", TreeItem::text("acme.x"))
            .pair("address", TreeItem::text("tcp:x"))
    });
    assert!(decoded.value.is_none());
    assert_findings(
        &decoded.diagnostics,
        &[
            error("name-invalid", Layer::Syntax, only(&text, "\"console\"")),
            error("address-invalid", Layer::Syntax, only(&text, "\"tcp\"")),
            error("value-out-of-range", Layer::Structure, only(&text, "-1")),
            error("name-invalid", Layer::Syntax, only(&text, "\"supply@1\"")),
            error("address-invalid", Layer::Syntax, only(&text, "\"tcp:\"")),
            error(
                "value-out-of-range",
                Layer::Structure,
                only(&text, "4294967296"),
            ),
            error("name-invalid", Layer::Syntax, only(&text, "\"acme..x\"")),
            error("address-invalid", Layer::Syntax, only(&text, "\"2tcp:x\"")),
            error("value-type", Layer::Structure, only(&text, "\"1\"")),
            error("value-type", Layer::Structure, cut(only(&text, "1 }"), 2)),
            error("key-unknown", Layer::Structure, only(&text, "colour")),
            error("address-invalid", Layer::Syntax, only(&text, "\":x\"")),
            error("key-missing", Layer::Structure, only(&text, "[device.d]")),
            error("name-invalid", Layer::Syntax, only(&text, "\"e-f\"")),
        ],
    );
}

fn wire(text: &str, role: &str, device: &str, rest: &[&str]) -> Wire {
    let mut written = device.to_owned();
    for segment in rest {
        written.push('.');
        written.push_str(segment);
    }
    Wire {
        role: name(role),
        target: Spanned {
            value: WireTarget {
                device: name(device),
                rest: rest.iter().map(|segment| (*segment).to_owned()).collect(),
            },
            range: only(text, &format!("\"{written}\"")),
        },
    }
}

/// The wiring tables: `<role> = "<target>"`, the target a device and zero to two segments,
/// kept as written; `[wiring]` for every profile and `[dut.<profile>.wiring]` for one, each in
/// file order. Whether a device is on the bench, or a role wired twice, is not the decoder's.
#[test]
fn wires_decode_as_written_common_and_per_profile() {
    let lines = "\n[wiring]\nprobe = \"t32\"\nmain = \"psu1.ch1\"\n\n[dut.ecu_a.wiring]\nmain = \"psu1.out.ch2\"\nign = \"relay1.2\"\n\n[dut.ecu_b]\n";
    let (text, decoded) = bench_of("wires", lines, |b| {
        b.header(&["wiring"])
            .pair("probe", TreeItem::text("t32"))
            .pair("main", TreeItem::text("psu1.ch1"))
            .header(&["dut", "ecu_a", "wiring"])
            .pair("main", TreeItem::text("psu1.out.ch2"))
            .pair("ign", TreeItem::text("relay1.2"))
            .header(&["dut", "ecu_b"])
    });
    let bench = clean(decoded);
    assert_eq!(
        bench.wiring,
        vec![
            wire(&text, "probe", "t32", &[]),
            wire(&text, "main", "psu1", &["ch1"]),
        ]
    );
    assert_eq!(
        bench.dut_wiring,
        vec![
            DutWiring {
                dut: name("ecu_a"),
                wires: vec![
                    wire(&text, "main", "psu1", &["out", "ch2"]),
                    wire(&text, "ign", "relay1", &["2"]),
                ],
            },
            DutWiring {
                dut: name("ecu_b"),
                wires: Vec::new(),
            },
        ]
    );
}

/// A target that is not a device name with at most two segments that are not empty is
/// `wire-invalid`; a role that is no name is `name-invalid`; `[dut.<p>]` takes `wiring` only.
#[test]
fn wires_have_the_findings_of_their_form() {
    let targets = ["psu1.a.b.c", "psu1..ch1", "1psu", "", "psu1."];
    let mut lines = "\n[wiring]\n".to_owned();
    for (index, target) in targets.iter().enumerate() {
        lines.push_str(&format!("r{index} = \"{target}\"\n"));
    }
    lines.push_str(
        "\"x-y\" = \"psu1\"\nnumber = 3\n\n[dut.\"a-b\".wiring]\n\n[dut.c]\nwires = {}\n",
    );
    let (text, decoded) = bench_of("wires_refused", &lines, |b| {
        let b = b.header(&["wiring"]);
        let b = targets.iter().enumerate().fold(b, |b, (index, target)| {
            let key = format!("r{index}");
            b.pair(&key, TreeItem::text(target))
        });
        b.pair("\"x-y\"", TreeItem::text("psu1"))
            .pair("number", TreeItem::integer(3))
            .header(&["dut", "\"a-b\"", "wiring"])
            .header(&["dut", "c"])
            .pair("wires", TreeItem::inline(Vec::new()))
    });
    assert!(decoded.value.is_none());
    let mut expected: Vec<_> = targets
        .iter()
        .enumerate()
        .map(|(index, target)| {
            let line = only(&text, &format!("r{index} = \"{target}\"\n"));
            let start = line.start + format!("r{index} = ").len();
            error(
                "wire-invalid",
                Layer::Syntax,
                hbs_text::ByteRange {
                    start,
                    end: line.end - 1,
                },
            )
        })
        .collect();
    expected.push(error("name-invalid", Layer::Syntax, only(&text, "\"x-y\"")));
    expected.push(error(
        "value-type",
        Layer::Structure,
        cut(only(&text, "3\n"), 1),
    ));
    expected.push(error("name-invalid", Layer::Syntax, only(&text, "\"a-b\"")));
    expected.push(error(
        "key-unknown",
        Layer::Structure,
        prefix(only(&text, "wires ="), "wires".len()),
    ));
    assert_findings(&decoded.diagnostics, &expected);
}

/// A device's `driver` is checked as a dot-qualified name only: a driver no pack declares
/// decodes (the registry answers whether one does).
#[test]
fn a_driver_no_pack_declares_decodes() {
    let lines = "\n[device.x]\ndriver = \"nobody.drv\"\naddress = \"tcp:localhost:1\"\n";
    let (_, decoded) = bench_of("unknown_driver", lines, |b| {
        b.header(&["device", "x"])
            .pair("driver", TreeItem::text("nobody.drv"))
            .pair("address", TreeItem::text("tcp:localhost:1"))
    });
    let bench = clean(decoded);
    let Device { driver, .. } = &bench.devices[0];
    assert_eq!(driver.value, type_name("nobody.drv"));
}
