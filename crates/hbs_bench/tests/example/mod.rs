//! The TOML files of the example project (contract 23) and their fixtures: each file against
//! its block of design 14 byte for byte, every hand-written range of the fixtures against the
//! embedded text, the digest file against the digest fixtures, and the resolved profile `ecu_b`
//! against `ecu_a`.

use hbs_bench::fixtures::{
    TEXT_BENCH_DESK3, TEXT_DESCRIPTOR_RELAY8, TEXT_DIGESTS_EXAMPLE, TEXT_DUT_ECU_A, TEXT_DUT_ECU_B,
    TEXT_MANIFEST_RELAY8, TEXT_PROJECT_EXAMPLE, bench_desk3, digest_bench_desk3,
    digest_descriptor_relay8, digest_dut_ecu_a, digest_dut_ecu_b, digest_manifest_relay8,
    digest_project_example, dut_ecu_a, dut_ecu_b, manifest_relay8, opened_desk3, project_example,
};
use hbs_bench::{DriverBody, DutValue, LimitLookup, VarValue, Wire, wires_for};
use hbs_schema::fixtures::{name, volts};
use hbs_schema::{TreeKind, TreeTable};
use hbs_text::ByteRange;

/// Design 14, embedded: the TOML files of the example are its code blocks.
const DESIGN_14: &str = include_str!("../../../../docs/design/14-example.md");

/// The text of the `n`-th (from 0) TOML code block of design 14.
fn design_block(n: usize) -> String {
    let mut blocks = DESIGN_14.split("```toml\n").skip(1);
    let Some(block) = blocks.nth(n) else {
        panic!("design 14 has no TOML block {n}");
    };
    let Some((text, _)) = block.split_once("```") else {
        panic!("TOML block {n} of design 14 is not closed");
    };
    text.to_owned()
}

fn text_at(text: &str, range: ByteRange) -> &str {
    text.get(range.start..range.end)
        .unwrap_or_else(|| panic!("{range:?} is no range of the text"))
}

/// Every key and value range of a table, against the text and the value's kind.
fn check_table(text: &str, table: &TreeTable, written: &str) {
    assert_eq!(text_at(text, table.range), written);
    for entry in &table.entries {
        assert_eq!(text_at(text, entry.key_range), entry.key);
        let value = text_at(text, entry.value.range);
        match &entry.value.kind {
            TreeKind::Text(read) => assert_eq!(value, format!("\"{read}\"")),
            TreeKind::Integer(number) => assert_eq!(value, number.to_string()),
            TreeKind::Bool(flag) => assert_eq!(value, flag.to_string()),
            other => panic!("no such value in the example: {other:?}"),
        }
    }
}

/// The TOML blocks of design 14, in its order: the project file (0), the type excerpt (1, not a
/// file of the project), `ecu_a` (2), `ecu_b` (3), the model (4, `tests/ecu_a_model`), the
/// bench (5), the project pack's manifest (6) and descriptor (7), the code command (8, not a
/// file). Since the stage-end document pass (S2-D3, S2-C decisions 7, 9 row b 5 and 23 d1 1)
/// the design prints the files as they are: `ecu_a` with `alive_id`, `ecu_b` with its own
/// `[var]` without it (it inherits it, judgment D-27), `desk3` with the CAN interface `can1`
/// wired to `bus`, and `hbstudio.toml`.
#[test]
fn every_toml_file_is_its_block_of_design_14_byte_for_byte() {
    assert_eq!(TEXT_PROJECT_EXAMPLE, design_block(0), "hbstudio.toml");
    assert_eq!(TEXT_DUT_ECU_A, design_block(2), "ecu_a");
    assert_eq!(TEXT_DUT_ECU_B, design_block(3), "ecu_b");
    assert_eq!(TEXT_BENCH_DESK3, design_block(5), "desk3");
    assert_eq!(TEXT_MANIFEST_RELAY8, design_block(6), "pack.toml");
    assert_eq!(
        TEXT_DESCRIPTOR_RELAY8,
        design_block(7),
        "relay8.driver.toml"
    );
}

/// The digest file lists the six TOML files and the two images in this order, with the
/// values of the digest fixtures. That the values are the digests of the bytes is
/// `hbs_files`' test.
#[test]
fn the_digest_file_holds_the_digest_fixtures() {
    let expected = [
        ("hbstudio.toml", digest_project_example()),
        ("duts/ecu_a.dut.toml", digest_dut_ecu_a()),
        ("duts/ecu_b.dut.toml", digest_dut_ecu_b()),
        ("benches/desk3.bench.toml", digest_bench_desk3()),
        (
            ".hbstudio/packs/acme.relay8/pack.toml",
            digest_manifest_relay8(),
        ),
        (
            ".hbstudio/packs/acme.relay8/relay8.driver.toml",
            digest_descriptor_relay8(),
        ),
    ];
    let mut lines = TEXT_DIGESTS_EXAMPLE.lines();
    assert_eq!(lines.next(), Some("hbs-digests 1"));
    let listed: Vec<&str> = lines.collect();
    assert_eq!(listed.len(), 8);
    for (line, (path, digest)) in listed.iter().zip(expected) {
        assert_eq!(
            *line,
            format!("{}  fixtures/s2/example/{path}", digest.as_str())
        );
    }
    assert!(listed[6].ends_with("  fixtures/s2/example/build/ecu_a/app.elf"));
    assert!(listed[7].ends_with("  fixtures/s2/example/build/ecu_b/app.elf"));
}

/// Every range of `dut_ecu_a()` holds its value in `ecu_a.dut.toml`.
#[test]
fn every_range_of_ecu_a_holds_its_value() {
    let profile = dut_ecu_a();
    let text = TEXT_DUT_ECU_A;
    let Some(sim) = &profile.sim else {
        panic!("ecu_a has a model");
    };
    assert_eq!(text_at(text, sim.range), "\"ecu_a.sim.toml\"");
    assert_eq!(
        text_at(text, profile.images[0].path.range),
        "\"../build/ecu_a/app.elf\""
    );
    let safe: Vec<(&str, &str)> = profile
        .roles
        .iter()
        .filter_map(|role| role.safe.as_ref().map(|safe| (role.name.as_str(), safe)))
        .map(|(role, safe)| (role, text_at(text, safe.range)))
        .collect();
    assert_eq!(safe, [("ign", "\"open\""), ("probe", "\"leave\"")]);
    for role in &profile.roles {
        if let Some(safe) = &role.safe {
            assert_eq!(
                text_at(text, safe.range),
                format!("\"{}\"", safe.value.as_str())
            );
        }
    }
    let Some(probe) = profile.roles[2].target.as_ref() else {
        panic!("probe has a target");
    };
    check_table(text, probe, "[role.probe.target]");
    let Some(uart) = profile.roles[3].target.as_ref() else {
        panic!("uart has a target");
    };
    check_table(text, uart, "[role.uart.target]");
    // The identity condition's ranges are offsets into its own text.
    let check = "probe.read32 addr=0x1FFF0000 == 0xEC0A0001";
    assert!(text.contains(&format!("check = ['{check}']")));
    assert_eq!(text_at(check, profile.identify[0].range), check);
}

/// `ecu_b` resolved: its own name, `extends`, rail, image and variables (ranges in
/// `ecu_b.dut.toml`); everything else is `ecu_a`'s, listed in `inherited`.
#[test]
fn ecu_b_is_its_own_layer_over_ecu_a() {
    let a = dut_ecu_a();
    let b = dut_ecu_b();
    let Some(extends) = &b.extends else {
        panic!("ecu_b extends");
    };
    assert_eq!(extends.value, name("ecu_a"));
    assert_eq!(text_at(TEXT_DUT_ECU_B, extends.range), "\"ecu_a\"");
    assert_eq!(
        text_at(TEXT_DUT_ECU_B, b.images[0].path.range),
        "\"../build/ecu_b/app.elf\""
    );
    assert_eq!(b.rails[0].nominal, volts(24, 0));
    assert_eq!(b.rails[0].max_current, hbs_schema::fixtures::amps(2, 0));
    // Judgment D-27: its own `boot_banner` and `ecu_a`'s `alive_id`, key by key.
    assert_eq!(b.vars.len(), 2);
    assert_eq!(b.source_of("var.alive_id"), Some(&name("ecu_a")));
    assert_eq!(b.source_of("var.boot_banner"), None);
    // The inherited items are ecu_a's values.
    assert_eq!(
        (&b.sim, &b.features, &b.safe_order, &b.pause_limit),
        (&a.sim, &a.features, &a.safe_order, &a.pause_limit)
    );
    assert_eq!(
        (&b.allow_unguarded, &b.identify, &b.roles),
        (&a.allow_unguarded, &a.identify, &a.roles)
    );
    for item in &b.inherited {
        assert_eq!(item.from, name("ecu_a"));
    }
    assert_eq!(b.source_of("role.probe"), Some(&name("ecu_a")));
    assert_eq!(b.source_of("rail.vbat"), None);
    assert_eq!(b.source_of("image"), None);
    assert!(a.inherited.is_empty());
}

/// Judgment D-27 (`[var]` merges key by key): `$dut.var.alive_id` is in `ecu_a`, and `ecu_b`,
/// whose `[var]` writes only `boot_banner`, keeps it; so `fixtures/s2/errors/cycle.hbt` has no
/// `dut-value-missing` any more (`cycle.diag`, `boot.messages`). `$dut.var.boot_banner` is text
/// in both, as design 14's first check says. The slip it catches: a `[var]` replaced whole.
#[test]
fn alive_id_is_in_ecu_a_and_inherited_by_ecu_b() {
    assert_eq!(
        dut_ecu_a().value_at(&["var", "alive_id"]),
        DutValue::Int(0x123)
    );
    assert_eq!(
        dut_ecu_b().value_at(&["var", "alive_id"]),
        DutValue::Int(0x123)
    );
    for profile in [dut_ecu_a(), dut_ecu_b()] {
        assert_eq!(
            profile.value_at(&["var", "boot_banner"]),
            DutValue::Text("BOOT OK".to_owned())
        );
        assert!(
            profile
                .vars
                .iter()
                .all(|var| !matches!(var.value, VarValue::Quantity(_)))
        );
    }
    assert_eq!(
        dut_ecu_b().value_at(&["rail", "vbat", "nominal"]),
        DutValue::Quantity(volts(24, 0))
    );
}

/// The limits of design 14's first check: `main` is bound to `vbat` through `feeds`; in
/// `ecu_b` to the leaf's rail.
#[test]
fn main_is_bound_to_the_rail_of_its_profile() {
    let LimitLookup::Bound(a) = dut_ecu_a().limit(&name("main"), &name("current")) else {
        panic!("main is bound");
    };
    assert_eq!(a.max, hbs_schema::fixtures::amps(3, 0));
    let LimitLookup::Bound(b) = dut_ecu_b().limit(&name("main"), &name("current")) else {
        panic!("main is bound");
    };
    assert_eq!(b.max, hbs_schema::fixtures::amps(2, 0));
    assert_eq!(
        dut_ecu_a().limit(&name("ign"), &name("voltage")),
        LimitLookup::Unbound
    );
}

/// Every range of `bench_desk3()` holds its value in `desk3.bench.toml`, and the wires of each
/// profile name devices of the bench and of `opened_desk3()`.
#[test]
fn every_range_of_desk3_holds_its_value() {
    let bench = bench_desk3();
    let text = TEXT_BENCH_DESK3;
    for device in &bench.devices {
        assert_eq!(
            text_at(text, device.driver.range),
            format!("\"{}\"", device.driver.value.as_str())
        );
        let Some(written) = &device.address else {
            panic!("{} has an address", device.name.as_str());
        };
        let address = &written.value;
        assert_eq!(
            text_at(text, written.range),
            format!("\"{}:{}\"", address.transport.as_str(), address.rest)
        );
    }
    let Some(relay) = bench.devices[1].settings.as_ref() else {
        panic!("relay1 has settings");
    };
    check_table(text, relay, "{ baud = 9600, dtr = false, rts = false }");
    let Some(console) = bench.devices[3].settings.as_ref() else {
        panic!("con1 has settings");
    };
    check_table(text, console, "{ dtr = false, rts = false }");
    let opened = opened_desk3();
    for profile in ["ecu_a", "ecu_b"] {
        let wires = wires_for(&bench, &name(profile));
        let roles: Vec<&str> = wires.iter().map(|wire: &Wire| wire.role.as_str()).collect();
        assert_eq!(roles, ["probe", "uart", "bus", "main", "ign"]);
        for wire in &wires {
            let target = &wire.target.value;
            let mut written = target.device.as_str().to_owned();
            for segment in &target.rest {
                written.push('.');
                written.push_str(segment);
            }
            assert_eq!(text_at(text, wire.target.range), format!("\"{written}\""));
            assert!(
                bench
                    .devices
                    .iter()
                    .any(|device| device.name == target.device)
            );
            assert!(opened.iter().any(|device| device.device == target.device));
        }
    }
}

/// Every range of `manifest_relay8()` and `project_example()` holds its value.
#[test]
fn every_range_of_the_manifest_and_the_project_file_holds_its_value() {
    let manifest = manifest_relay8();
    for file in &manifest.files {
        assert_eq!(
            text_at(TEXT_MANIFEST_RELAY8, file.range),
            format!("\"{}\"", file.value)
        );
    }
    let DriverBody::Descriptor(descriptor) = &manifest.drivers[0].body else {
        panic!("acme.relay8 is a descriptor driver");
    };
    assert_eq!(
        text_at(TEXT_MANIFEST_RELAY8, descriptor.range),
        "\"relay8.driver.toml\""
    );
    // The descriptor's range is its own value, after `descriptor = `.
    assert!(TEXT_MANIFEST_RELAY8[..descriptor.range.start].ends_with("descriptor = "));
    let project = project_example();
    assert_eq!(
        text_at(TEXT_PROJECT_EXAMPLE, project.packs[0].version.range),
        "\"=0.1.0\""
    );
}

/// Contract change P2-C (`hbs_bench.md` 33.7): design 14's local layer (TOML block 9, after the
/// code command of block 8) is the hand file of `fixtures/s11/bench_layers/example/`, byte for
/// byte. Catches a design block and its fixture that drift apart, and a block put before block
/// 8 (the indices above would move).
#[test]
fn the_local_layer_of_design_14_is_its_fixture() {
    const LOCAL: &str =
        include_str!("../../../../fixtures/s11/bench_layers/example/desk3.bench.local.toml");
    assert_eq!(LOCAL, design_block(9), "desk3.bench.local.toml");
}
