//! The TOML files of the example project of design 14 (`fixtures/s2/example/`, contract 23),
//! embedded, with the values the decoders of contract 23 must give for them, their digests,
//! and the devices a desk would report when opened.
//!
//! Every range is written by hand, counted in the embedded text; the tests of this crate
//! check each one against the text. A range of a resolved profile is in the file of the layer
//! that wrote the value (`dut_ecu_b()`: the inherited items have ranges in `ecu_a.dut.toml`).

use hbs_schema::fixtures::{amps, decimal, name, type_id, type_name, unit, volts};
use hbs_schema::{
    AddressRange, Digest, Name, Quantity, Rating, Spanned, TreeEntry, TreeKind, TreeTable,
    TreeValue,
};
use hbs_script::fixtures::{compare, condition_of, integer, reading};
use hbs_script::{CompareOp, Radix};
use hbs_text::ByteRange;

use super::builders::{dut_profile, role};
use crate::{
    Address, Bench, Device, DeviceDecl, DriverBody, DriverDecl, DutProfile, DutWiring,
    EndpointDecl, Image, Inherited, PackManifest, PackPin, Project, Rail, Role, TypePin, Var,
    VarValue, Version, VersionReq, Wire, WireTarget,
};

/// `fixtures/s2/example/hbstudio.toml`: the project file.
pub const TEXT_PROJECT_EXAMPLE: &str =
    include_str!("../../../../fixtures/s2/example/hbstudio.toml");
/// `fixtures/s2/example/duts/ecu_a.dut.toml`: the profile of design 14 with `alive_id`.
pub const TEXT_DUT_ECU_A: &str =
    include_str!("../../../../fixtures/s2/example/duts/ecu_a.dut.toml");
/// `fixtures/s2/example/duts/ecu_b.dut.toml`: `ecu_a` extended, with its own `[var]`.
pub const TEXT_DUT_ECU_B: &str =
    include_str!("../../../../fixtures/s2/example/duts/ecu_b.dut.toml");
/// `fixtures/s2/example/benches/desk3.bench.toml`: the bench of design 14 with `bus` wired.
pub const TEXT_BENCH_DESK3: &str =
    include_str!("../../../../fixtures/s2/example/benches/desk3.bench.toml");
/// `fixtures/s2/example/.hbstudio/packs/acme.relay8/pack.toml`: the project pack's manifest.
pub const TEXT_MANIFEST_RELAY8: &str =
    include_str!("../../../../fixtures/s2/example/.hbstudio/packs/acme.relay8/pack.toml");
/// `fixtures/s2/example/.hbstudio/packs/acme.relay8/relay8.driver.toml`: the descriptor the
/// manifest lists. Its content is contract 35's; here it is bytes with a digest.
pub const TEXT_DESCRIPTOR_RELAY8: &str =
    include_str!("../../../../fixtures/s2/example/.hbstudio/packs/acme.relay8/relay8.driver.toml");
/// `fixtures/s2/digests/example.txt`: the digests of the eight files of contract 23.
pub const TEXT_DIGESTS_EXAMPLE: &str = include_str!("../../../../fixtures/s2/digests/example.txt");

/// The digest of `hbstudio.toml`.
pub fn digest_project_example() -> Digest {
    known("33eccb56c19b8b38153cf42530e8498a3d77efcdb553466466643882f1c1c00e")
}

/// The digest of `ecu_a.dut.toml`.
pub fn digest_dut_ecu_a() -> Digest {
    known("6d71555454721557bcd40601b4adf44b82ef7bed63d492089eee3d6458e028e7")
}

/// The digest of `ecu_b.dut.toml`.
pub fn digest_dut_ecu_b() -> Digest {
    known("7ad8d7de75131bb8d98bf8399f973b12750dda93dfacb159f064e861e6550c9c")
}

/// The digest of `desk3.bench.toml`.
pub fn digest_bench_desk3() -> Digest {
    known("a8caccd68a71bf4be8bda9850fef952c410f176f138ae234163607452b792ab6")
}

/// The digest of `acme.relay8/pack.toml`.
pub fn digest_manifest_relay8() -> Digest {
    known("e851b10fd881c0a3edde23ef993e36b16077de1cf6f2fd350dd2172d036ee31d")
}

/// The digest of `acme.relay8/relay8.driver.toml`.
pub fn digest_descriptor_relay8() -> Digest {
    known("80751903da63037dcf71674330f16525619341103d269bd51a7938f81d6ff09f")
}

/// The project file: the project pack pinned to exactly `0.1.0`, and the five std types to
/// major 1.
pub fn project_example() -> Project {
    Project {
        packs: vec![PackPin {
            id: type_name("acme.relay8"),
            version: Spanned {
                value: VersionReq::Exact(version(0, 1, 0)),
                range: at(35, 43),
            },
        }],
        types: ["supply", "relay", "debugger", "console", "can"]
            .into_iter()
            .map(|pinned| TypePin {
                name: type_name(pinned),
                major: 1,
            })
            .collect(),
    }
}

/// The profile of `ecu_a.dut.toml`: every key of design 14, and `alive_id` in `[var]`.
pub fn dut_ecu_a() -> DutProfile {
    DutProfile {
        sim: Some(written("ecu_a.sim.toml", 127, 143)),
        features: vec![name("sleep_mode")],
        safe_order: Some(vec![name("ign"), name("main")]),
        pause_limit: Some(Quantity {
            value: decimal(10, 0),
            unit: unit("min"),
        }),
        command_sets: Vec::new(),
        identify: vec![condition_of(
            "probe.read32 addr=0x1FFF0000 == 0xEC0A0001",
            reading(
                &["probe", "read32"],
                vec![("addr", integer("0x1FFF0000", 0x1FFF_0000, Radix::Hex))],
            ),
            compare(
                CompareOp::Eq,
                integer("0xEC0A0001", 0xEC0A_0001, Radix::Hex),
            ),
        )],
        images: vec![image_app(1132, "../build/ecu_a/app.elf")],
        vars: vec![boot_banner(), alive_id()],
        ..dut_profile(name("ecu_a"), vec![rail_vbat_a()], roles_ecu_a())
    }
}

/// The resolved profile of `ecu_b.dut.toml` with `ecu_a.dut.toml`: the leaf's rail, image and
/// variable `boot_banner`, everything else inherited from `ecu_a`, its variable `alive_id`
/// among it (`[var]` merges key by key, judgment D-27). The inherited items keep their ranges
/// in `ecu_a.dut.toml`.
pub fn dut_ecu_b() -> DutProfile {
    let ecu_a = dut_ecu_a();
    DutProfile {
        name: name("ecu_b"),
        extends: Some(Spanned {
            value: name("ecu_a"),
            range: at(36, 43),
        }),
        rails: vec![Rail {
            name: name("vbat"),
            nominal: volts(24, 0),
            min: volts(9, 0),
            max: volts(32, 0),
            max_current: amps(2, 0),
        }],
        images: vec![image_app(134, "../build/ecu_b/app.elf")],
        // Judgment D-27: `[var]` merges key by key: `ecu_b` writes `boot_banner` and keeps
        // `ecu_a`'s `alive_id`.
        vars: vec![boot_banner(), alive_id()],
        inherited: [
            "features",
            "sim",
            "safe_order",
            "pause_limit",
            "allow_unguarded",
            "role.main",
            "role.ign",
            "role.probe",
            "role.uart",
            "role.bus",
            "identify",
            "var.alive_id",
        ]
        .into_iter()
        .map(|path| Inherited {
            path: path.to_owned(),
            from: name("ecu_a"),
        })
        .collect(),
        ..ecu_a
    }
}

/// The bench of `desk3.bench.toml`: five devices, three common wires and two per profile.
pub fn bench_desk3() -> Bench {
    Bench {
        name: name("desk3"),
        devices: vec![
            Device {
                expect: vec![(name("model"), "DP832".to_owned())],
                ..device("psu1", ("rigol.dp800", 51), ("tcp", "192.0.2.10:5555", 75))
            },
            Device {
                settings: Some(table(
                    368,
                    409,
                    vec![
                        entry("baud", 370, 377, 381, TreeKind::Integer(9600)),
                        entry("dtr", 383, 389, 394, TreeKind::Bool(false)),
                        entry("rts", 396, 402, 407, TreeKind::Bool(false)),
                    ],
                )),
                ..device(
                    "relay1",
                    ("acme.relay8", 186),
                    ("serial", "usb=FFFF:0001:EXAMPLE0001", 269),
                )
            },
            device(
                "t32",
                ("lauterbach.trace32", 434),
                ("tcp", "localhost:20000", 465),
            ),
            Device {
                settings: Some(table(
                    582,
                    610,
                    vec![
                        entry("dtr", 584, 590, 595, TreeKind::Bool(false)),
                        entry("rts", 597, 603, 608, TreeKind::Bool(false)),
                    ],
                )),
                ..device(
                    "con1",
                    ("std.console", 512),
                    ("serial", "usb=FFFF:0002:EXAMPLE0002", 536),
                )
            },
            device(
                "can1",
                ("std.can", 636),
                ("serial", "usb=FFFF:0003:EXAMPLE0003", 656),
            ),
        ],
        wiring: vec![
            wire("probe", "t32", &[], 781),
            wire("uart", "con1", &[], 794),
            wire("bus", "can1", &[], 807),
        ],
        dut_wiring: vec![
            DutWiring {
                dut: name("ecu_a"),
                wires: vec![
                    wire("main", "psu1", &["ch1"], 841),
                    wire("ign", "relay1", &["2"], 858),
                ],
            },
            DutWiring {
                dut: name("ecu_b"),
                wires: vec![
                    wire("main", "psu1", &["ch2"], 896),
                    wire("ign", "relay1", &["3"], 913),
                ],
            },
        ],
    }
}

/// The manifest of `acme.relay8`: one descriptor driver of `relay@1` with `readback`, no
/// type, no command.
pub fn manifest_relay8() -> PackManifest {
    PackManifest {
        id: type_name("acme.relay8"),
        version: version(0, 1, 0),
        host_api: VersionReq::Caret {
            major: 1,
            minor: None,
            patch: None,
        },
        license: "MIT".to_owned(),
        files: vec![
            written("pack.toml", 90, 101),
            written("relay8.driver.toml", 103, 123),
        ],
        drivers: vec![DriverDecl {
            test_peer: None,
            id: type_name("acme.relay8"),
            implements: vec![type_id("relay", 1)],
            groups: vec![name("readback")],
            transports: vec![name("serial")],
            settings: Vec::new(),
            target: Vec::new(),
            open_effects: Vec::new(),
            identify: None,
            body: DriverBody::Descriptor(written("relay8.driver.toml", 240, 260)),
        }],
        types: Vec::new(),
        commands: Vec::new(),
        command_vectors: None,
        command_set: None,
    }
}

/// What the five devices of `desk3` would report when opened, written by hand for the wiring
/// tables: a supply with two channels and `protection` rated 30 V and 3 A, a relay board with
/// eight channels and `readback`, a debugger with `flash` and `symbols`, a console and a CAN
/// interface. No real device reported these.
pub fn opened_desk3() -> Vec<DeviceDecl> {
    vec![
        DeviceDecl {
            device: name("psu1"),
            endpoints: vec![EndpointDecl {
                id: name("out"),
                type_id: type_id("supply", 1),
                groups: vec![name("protection")],
                channels: vec!["ch1".to_owned(), "ch2".to_owned()],
                rating: vec![
                    Rating {
                        kind: name("voltage"),
                        min: None,
                        max: volts(30, 0),
                    },
                    Rating {
                        kind: name("current"),
                        min: None,
                        max: amps(3, 0),
                    },
                ],
            }],
        },
        DeviceDecl {
            device: name("relay1"),
            endpoints: vec![EndpointDecl {
                id: name("relays"),
                type_id: type_id("relay", 1),
                groups: vec![name("readback")],
                channels: (1..=8).map(|channel| channel.to_string()).collect(),
                rating: Vec::new(),
            }],
        },
        opened("t32", "debug", "debugger", &["flash", "symbols"]),
        opened("con1", "serial", "console", &[]),
        opened("can1", "can", "can", &[]),
    ]
}

/// The five roles of `ecu_a`, in file order.
fn roles_ecu_a() -> Vec<Role> {
    vec![
        Role {
            feeds: Some(name("vbat")),
            ..role(name("main"), type_name("supply"), vec![name("protection")])
        },
        Role {
            switches: Some(name("vbat")),
            safe: Some(spanned_name("open", 561, 567)),
            ..role(name("ign"), type_name("relay"), Vec::new())
        },
        Role {
            safe: Some(spanned_name("leave", 636, 643)),
            flash_regions: vec![AddressRange {
                first: 0x0800_0000,
                last: 0x080F_FFFF,
            }],
            target: Some(table(
                689,
                708,
                vec![
                    entry("cpu", 811, 817, 830, text("EXAMPLE-MCU")),
                    entry("interface", 831, 843, 848, text("swd")),
                    entry("speed", 849, 857, 864, text("4 MHz")),
                ],
            )),
            ..role(
                name("probe"),
                type_name("debugger"),
                vec![name("flash"), name("symbols")],
            )
        },
        Role {
            target: Some(table(
                895,
                913,
                vec![entry("baud", 914, 921, 927, TreeKind::Integer(115_200))],
            )),
            ..role(name("uart"), type_name("console"), Vec::new())
        },
        role(name("bus"), type_name("can"), Vec::new()),
    ]
}

/// `[rail.vbat]` of `ecu_a`: 12 V nominal, 6 V to 16 V, at most 3 A.
fn rail_vbat_a() -> Rail {
    Rail {
        name: name("vbat"),
        nominal: volts(12, 0),
        min: volts(6, 0),
        max: volts(16, 0),
        max_current: amps(3, 0),
    }
}

fn boot_banner() -> Var {
    Var {
        name: name("boot_banner"),
        value: VarValue::Text("BOOT OK".to_owned()),
    }
}

/// `alive_id = 0x123` of `ecu_a`'s `[var]`.
fn alive_id() -> Var {
    Var {
        name: name("alive_id"),
        value: VarValue::Int(0x123),
    }
}

/// `app = "<path>"` of `[image]`, the value starting at `start`.
fn image_app(start: usize, path: &str) -> Image {
    Image {
        name: name("app"),
        path: written(path, start, start + path.len() + 2),
        sha256: None,
        base: None,
        format: None,
    }
}

/// A device without `unit`, `expect` or `settings`: the driver's value starts at `driver.1`,
/// the address's at `address.2`; both are double-quoted.
fn device(device: &str, driver: (&str, usize), address: (&str, &str, usize)) -> Device {
    let (transport, rest, start) = address;
    Device {
        name: name(device),
        driver: Spanned {
            value: type_name(driver.0),
            range: at(driver.1, driver.1 + driver.0.len() + 2),
        },
        address: Some(Spanned {
            value: Address {
                transport: name(transport),
                rest: rest.to_owned(),
            },
            range: at(start, start + transport.len() + 1 + rest.len() + 2),
        }),
        unit: None,
        expect: Vec::new(),
        settings: None,
    }
}

/// A wire to `device` with the extra segments `rest`; the double-quoted value starts at
/// `start`.
fn wire(role: &str, device: &str, rest: &[&str], start: usize) -> Wire {
    let written: usize = device.len() + rest.iter().map(|segment| segment.len() + 1).sum::<usize>();
    Wire {
        role: name(role),
        target: Spanned {
            value: WireTarget {
                device: name(device),
                rest: rest.iter().map(|segment| (*segment).to_owned()).collect(),
            },
            range: at(start, start + written + 2),
        },
    }
}

/// A device with one endpoint without channels or ratings.
fn opened(device: &str, endpoint: &str, type_name_of: &str, groups: &[&str]) -> DeviceDecl {
    DeviceDecl {
        device: name(device),
        endpoints: vec![EndpointDecl {
            id: name(endpoint),
            type_id: type_id(type_name_of, 1),
            groups: groups.iter().map(|group| name(group)).collect(),
            channels: Vec::new(),
            rating: Vec::new(),
        }],
    }
}

/// A table of a tree spanning `start..end`.
fn table(start: usize, end: usize, entries: Vec<TreeEntry>) -> TreeTable {
    TreeTable {
        range: at(start, end),
        entries,
    }
}

/// One entry: the key at `key..key + key.len()`, the value at `value..value_end`.
fn entry(key: &str, key_start: usize, value: usize, value_end: usize, kind: TreeKind) -> TreeEntry {
    TreeEntry {
        key: key.to_owned(),
        key_range: at(key_start, key_start + key.len()),
        value: TreeValue {
            range: at(value, value_end),
            kind,
        },
    }
}

fn text(value: &str) -> TreeKind {
    TreeKind::Text(value.to_owned())
}

fn version(major: u64, minor: u64, patch: u64) -> Version {
    Version {
        major,
        minor,
        patch,
    }
}

fn spanned_name(word: &str, start: usize, end: usize) -> Spanned<Name> {
    Spanned {
        value: name(word),
        range: at(start, end),
    }
}

fn written(text: &str, start: usize, end: usize) -> Spanned<String> {
    Spanned {
        value: text.to_owned(),
        range: at(start, end),
    }
}

fn at(start: usize, end: usize) -> ByteRange {
    ByteRange { start, end }
}

fn known(hex: &str) -> Digest {
    let text = format!("sha256:{hex}");
    match Digest::new(&text) {
        Some(digest) => digest,
        None => panic!("hbs_bench::fixtures: `{text}` is not a digest"),
    }
}
