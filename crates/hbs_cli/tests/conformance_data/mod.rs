#![cfg(test)]
use hbs_bench::{
    PackManifest,
    descriptor::{Descriptor, SettingAtom, decode_descriptor},
};
fn std_registry() -> hbs_catalog::Registry {
    let places = hbs_files::PackPlaces {
        product: Some(hbs_files::fixtures::product_place()),
        user: None,
        project: None,
    };
    hbs_catalog::Registry::build(
        hbs_files::load_registry(&places, None, &[]),
        UnitTable::product(),
    )
}
use hbs_link::conformance::{VectorStep, builtin_vectors};
use hbs_schema::UnitTable;

const TEMPLATES: [(&str, &str, &str); 8] = [
    (
        "scpi_supply",
        include_str!("../../../../templates/scpi_supply/pack.toml"),
        include_str!("../../../../templates/scpi_supply/supply.driver.toml"),
    ),
    (
        "ascii_relay",
        include_str!("../../../../templates/ascii_relay/pack.toml"),
        include_str!("../../../../templates/ascii_relay/relay.driver.toml"),
    ),
    (
        "hex_relay",
        include_str!("../../../../templates/hex_relay/pack.toml"),
        include_str!("../../../../templates/hex_relay/relay.driver.toml"),
    ),
    (
        "modbus_relay",
        include_str!("../../../../templates/modbus_relay/pack.toml"),
        include_str!("../../../../templates/modbus_relay/relay.driver.toml"),
    ),
    (
        "slcan_can",
        include_str!("../../../../templates/slcan_can/pack.toml"),
        include_str!("../../../../templates/slcan_can/can.driver.toml"),
    ),
    (
        "hid_relay",
        include_str!("../../../../templates/hid_relay/pack.toml"),
        include_str!("../../../../templates/hid_relay/relay.driver.toml"),
    ),
    (
        "scpi_serial_supply",
        include_str!("../../../../templates/scpi_serial_supply/pack.toml"),
        include_str!("../../../../templates/scpi_serial_supply/supply.driver.toml"),
    ),
    // FX-CONF: Modbus TCP and register quantities (contract 35, 32.3.1 and 32.5.1).
    (
        "modbus_tcp_supply",
        include_str!("../../../../templates/modbus_tcp_supply/pack.toml"),
        include_str!("../../../../templates/modbus_tcp_supply/supply.driver.toml"),
    ),
];

#[test]
fn exact_files_and_pack_digests_cover_the_whole_shipped_collection() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .parent()
        .unwrap();
    // Mutation (FU-ENG): a vector file the product ships under `conformance/` has no line here
    // (version 3 left out `debugger@1.vectors`), or a line names a file that is not shipped.
    let mut lines = include_str!("../../../../fixtures/s4/transport/templates.digests").lines();
    assert_eq!(lines.next(), Some("hbs-conformance-digests 4"));
    let mut files = std::collections::BTreeMap::new();
    let mut packs = std::collections::BTreeMap::new();
    for line in lines {
        let parts = line.split('|').collect::<Vec<_>>();
        let [kind, path, hash] = parts.as_slice() else {
            panic!("{line}");
        };
        let destination = match *kind {
            "file" => &mut files,
            "pack" => &mut packs,
            _ => panic!("{line}"),
        };
        assert!(destination.insert(*path, *hash).is_none());
    }
    assert_eq!(files.len(), 28);
    assert_eq!(packs.len(), 8);
    let mut shipped = std::fs::read_dir(root.join("conformance"))
        .unwrap()
        .map(|entry| {
            let name = entry.unwrap().file_name().into_string().unwrap();
            format!("conformance/{name}")
        })
        .collect::<Vec<_>>();
    shipped.sort();
    assert_eq!(
        files
            .keys()
            .filter(|path| path.starts_with("conformance/"))
            .copied()
            .collect::<Vec<_>>(),
        shipped
    );
    for (path, expected) in &files {
        assert!(
            !path.contains("..")
                && (path.starts_with("templates/")
                    || path.starts_with("conformance/")
                    || path.starts_with("fixtures/s3/conformance/"))
        );
        let bytes = std::fs::read(root.join(path)).unwrap();
        assert!(!bytes.contains(&b'\r'));
        assert_eq!(hbs_files::digest(&bytes).as_str(), *expected, "{path}");
    }
    for (family, pack, text) in TEMPLATES {
        let manifest = manifest(pack);
        let hbs_bench::DriverBody::Descriptor(descriptor_name) = &manifest.drivers[0].body else {
            panic!("template is a code driver");
        };
        let listed = vec![
            ("pack.toml".to_owned(), hbs_files::digest(pack.as_bytes())),
            (
                descriptor_name.value.clone(),
                hbs_files::digest(text.as_bytes()),
            ),
        ];
        assert_eq!(manifest.files.len(), 2);
        for (path, hash) in &listed {
            assert!(manifest.files.iter().any(|file| &file.value == path));
            assert_eq!(
                files[format!("templates/{family}/{path}").as_str()],
                hash.as_str()
            );
        }
        assert_eq!(
            packs[manifest.id.as_str()],
            hbs_files::pack_digest(&listed).as_str()
        );
    }
}

fn manifest(text: &str) -> PackManifest {
    let tree = hbs_files::parse_toml(text.as_bytes()).unwrap();
    let decoded = hbs_bench::decode_manifest(&tree, None);
    assert!(decoded.diagnostics.is_empty(), "{:?}", decoded.diagnostics);
    decoded.value.unwrap()
}

fn descriptor(text: &str) -> Descriptor {
    let tree = hbs_files::parse_toml(text.as_bytes()).unwrap();
    let decoded = decode_descriptor(&tree, &UnitTable::product());
    assert!(decoded.diagnostics.is_empty(), "{:?}", decoded.diagnostics);
    decoded.value.unwrap()
}

fn check(
    manifest: &PackManifest,
    descriptor: &Descriptor,
) -> hbs_schema::Decoded<hbs_plan::DescriptorValidation> {
    let registry = std_registry();
    let driver = &manifest.drivers[0];
    let types = driver
        .implements
        .iter()
        .map(|id| registry.type_by_id(id).unwrap().clone())
        .collect::<Vec<_>>();
    hbs_plan::validate_descriptor(
        descriptor,
        &types,
        &driver.groups,
        &manifest.id,
        &driver.id,
        registry.units(),
    )
}

#[test]
fn every_template_is_unverified_typed_and_its_vectors_name_only_declared_members() {
    let registry = std_registry();
    for (name, pack, text) in TEMPLATES {
        assert!(pack.contains("템플릿(미검증)") && text.contains("템플릿(미검증)"));
        assert!(!pack.as_bytes().contains(&b'\r') && !text.as_bytes().contains(&b'\r'));
        let manifest = manifest(pack);
        let descriptor = descriptor(text);
        assert!(descriptor.unverified_template, "{name}");
        let checked = check(&manifest, &descriptor);
        assert!(
            checked.diagnostics.is_empty(),
            "{name}: {:?}",
            checked.diagnostics
        );
        let kind = &manifest.drivers[0].implements[0];
        let declaration = registry.type_by_id(kind).unwrap();
        for vector in builtin_vectors(kind).unwrap() {
            for step in vector.steps {
                match step {
                    VectorStep::Invoke {
                        kind: hbs_engine::CallKind::Verb,
                        member,
                        ..
                    } => assert!(declaration.verb(&member).is_some()),
                    VectorStep::Invoke {
                        kind: hbs_engine::CallKind::Reading,
                        member,
                        ..
                    } => assert!(declaration.reading(&member).is_some()),
                    VectorStep::ExpectBytes { source, .. } => assert!(
                        source.contains("Invented")
                            || source.contains("SCPI-99")
                            || source.contains("MODBUS")
                            || source.starts_with("ACCES ")
                            || source.starts_with("Ontrak ADU100 ")
                    ),
                    _ => {}
                }
            }
        }
    }
}

#[test]
fn binary_words_require_a_distinct_exact_width_map() {
    let (_, pack, text) = TEMPLATES[2];
    let pack = manifest(pack);
    for changed in [
        text.replace("map = { \"00\" = \"open\", \"01\" = \"closed\" }", ""),
        text.replace("\"00\" = \"open\"", "\"0\" = \"open\""),
        text.replace(
            "\"00\" = \"open\", \"01\" = \"closed\"",
            "\"aa\" = \"open\", \"AA\" = \"closed\"",
        ),
        text.replace("open = \"00\"", "open = \"zz\""),
    ] {
        let decoded = descriptor(&changed);
        assert!(!check(&pack, &decoded).diagnostics.is_empty(), "{changed}");
    }
}

#[test]
fn capture_and_conditional_reply_are_explicit_and_preserve_literal_braces() {
    let (_, pack, text) = TEMPLATES[0];
    let pack = manifest(pack);
    let decoded = descriptor(text);
    let sim = decoded.sim.as_ref().unwrap();
    let set = sim.rules.iter().find(|r| !r.captures.is_empty()).unwrap();
    assert!(set.set.is_empty());
    assert_eq!(set.captures[0].1.value.as_str(), "requested_v");
    let choices = sim
        .rules
        .iter()
        .find_map(|r| r.reply_cases.as_ref())
        .unwrap();
    assert_eq!(choices.state.value.as_str(), "output_state");
    assert_eq!(
        choices
            .cases
            .iter()
            .map(|(key, reply)| (key.value.as_str(), reply.text.as_str()))
            .collect::<Vec<_>>(),
        [("on", "{v}"), ("off", "0.000")]
    );
    for changed in [
        text.replace("capture = \"requested_v\"", "capture = \"absent\""),
        text.replace(
            "state = \"output_state\", values",
            "state = \"absent\", values",
        ),
    ] {
        let tree = hbs_files::parse_toml(changed.as_bytes()).unwrap();
        assert!(
            decode_descriptor(&tree, &UnitTable::product())
                .value
                .is_none()
        );
    }
    let literal = descriptor(&text.replace("{ capture = \"requested_v\" }", "\"{requested_v}\""));
    let set = literal
        .sim
        .as_ref()
        .unwrap()
        .rules
        .iter()
        .find(|r| {
            r.set
                .iter()
                .any(|(_, v)| v.value == SettingAtom::Text("{requested_v}".into()))
        })
        .unwrap();
    assert_eq!(set.captures.len(), 1);
    let wrong_kind = descriptor(&text.replace("v = \"0.000\"", "v = 0"));
    assert!(!check(&pack, &wrong_kind).diagnostics.is_empty());
}

#[test]
fn refusal_packs_separate_syntax_from_a_semantically_wrong_simulation() {
    let malformed = include_str!("../../../../fixtures/s3/conformance/malformed/relay.driver.toml");
    let tree = hbs_files::parse_toml(malformed.as_bytes()).unwrap();
    let decoded = decode_descriptor(&tree, &UnitTable::product());
    assert_eq!(decoded.diagnostics[0].kind.0, "template-syntax");
    assert!(decoded.value.is_none());
    let wrong = descriptor(include_str!(
        "../../../../fixtures/s3/conformance/wrong_sim/relay.driver.toml"
    ));
    let pack = manifest(include_str!(
        "../../../../fixtures/s3/conformance/wrong_sim/pack.toml"
    ));
    assert!(check(&pack, &wrong).diagnostics.is_empty());
    let sim = wrong.sim.as_ref().unwrap();
    let close = sim
        .rules
        .iter()
        .find(|rule| rule.request.text == "relay on {channel}")
        .unwrap();
    assert_eq!(close.set[0].1.value, SettingAtom::Text("open".into()));
    assert!(
        include_str!("../../../../fixtures/s3/conformance/refusals.cases")
            .contains("wrong_sim|declared_base|state mismatch|")
    );
    let _ = manifest(include_str!(
        "../../../../fixtures/s3/conformance/malformed/pack.toml"
    ));
}

#[test]
fn conditional_replies_are_bounded_and_cannot_hide_an_unknown_capture_or_second_reply() {
    let text = TEMPLATES[0].2;
    for changed in [
        text.replace("on = \"{v}\"", "on = \"{missing}\""),
        text.replace("reply_cases = {", "reply = \"0\", reply_cases = {"),
        text.replace("reply_cases = {", "map = { x = \"y\" }, reply_cases = {"),
        text.replace(
            "state = \"output_state\", values",
            "state = \"output_state\", unknown = 1, values",
        ),
    ] {
        let tree = hbs_files::parse_toml(changed.as_bytes()).unwrap();
        assert!(
            decode_descriptor(&tree, &UnitTable::product())
                .value
                .is_none()
        );
    }
    let branches = (0..257)
        .map(|n| format!("case{n} = \"0\""))
        .collect::<Vec<_>>()
        .join(", ");
    let changed = text.replace("on = \"{v}\", off = \"0.000\"", &branches);
    let tree = hbs_files::parse_toml(changed.as_bytes()).unwrap();
    let decoded = decode_descriptor(&tree, &UnitTable::product());
    assert!(decoded.value.is_none());
    assert_eq!(decoded.diagnostics.len(), 1);
    assert_eq!(decoded.diagnostics[0].kind.0, "template-limit");
}

#[test]
fn verification_is_read_only_from_the_explicit_closed_declaration() {
    let (_, _, source) = TEMPLATES[0];
    let no_marker = source.replace("template_status = \"unverified\"\n", "");
    assert!(!descriptor(&no_marker).unverified_template);
    assert!(
        descriptor(
            &source
                .lines()
                .filter(|l| !l.starts_with('#'))
                .collect::<Vec<_>>()
                .join("\n")
        )
        .unverified_template
    );
    let unknown = source.replace("\"unverified\"", "\"device_verified\"");
    let tree = hbs_files::parse_toml(unknown.as_bytes()).unwrap();
    let rejected = decode_descriptor(&tree, &UnitTable::product());
    assert!(rejected.value.is_none() && !rejected.diagnostics.is_empty());
}

#[test]
fn slcan_open_requires_a_nonempty_request_framing_and_both_declared_effects() {
    let source = TEMPLATES[4].2;
    for (changed, kind) in [
        (
            source.replace("query = \"O\"", "query = \"\""),
            "value-out-of-range",
        ),
        (source.replace("\"bytes\", ", ""), "key-conflict"),
        (source.replace(", \"bus_on\"", ""), "key-conflict"),
        (
            source.replace("[open]\nquery = \"O\"\nreply = \"\"\n", ""),
            "key-conflict",
        ),
        (
            source.replace("kind = \"slcan\"", "kind = \"ascii\""),
            "key-conflict",
        ),
    ] {
        assert_ne!(changed, source);
        let tree = hbs_files::parse_toml(changed.as_bytes()).unwrap();
        let decoded = decode_descriptor(&tree, &UnitTable::product());
        assert!(
            decoded.value.is_none() && decoded.diagnostics.iter().any(|d| d.kind.0 == kind),
            "{:?}",
            decoded.diagnostics
        );
    }
    let desc = descriptor(source);
    let sim = desc.sim.unwrap();
    assert_eq!(sim.state.len(), 1);
    assert_eq!(sim.state[0].0.value.as_str(), "mode");
    assert_eq!(sim.state[0].1.value, SettingAtom::Text("off".into()));
}
