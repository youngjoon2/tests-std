use hbs_bench::{
    descriptor::decode_descriptor,
    fixtures::{DESCRIPTOR_CORPUS, TEXT_DESCRIPTOR_RELAY8},
};
use hbs_catalog::{PartProblem, Registry, fixtures::std_relay_v1};
use hbs_files::{PackPlaces, load_registry_with_drivers, parse_toml};
use hbs_schema::{
    UnitTable, Value,
    fixtures::{name, type_name},
};

use crate::support::{remove, scratch, write};

const VENDOR: &str = include_str!("../../../../fixtures/s3/descriptors/vendor.driver.toml");

fn manifest(extra: &str) -> String {
    format!(
        "id = \"acme.relay8\"\nversion = \"1.0.0\"\nhost_api = \"^1\"\nlicense = \"MIT\"\nfiles = [\"pack.toml\", \"relay.driver.toml\"]\n[[driver]]\nid = \"acme.relay8\"\nimplements = [\"relay@1\"]\ngroups = []\ntransports = [\"serial\"]\ndescriptor = \"relay.driver.toml\"\n{extra}"
    )
}

#[test]
fn the_three_binding_corpus_files_match_their_original_hand_diagnostics() {
    for case in DESCRIPTOR_CORPUS.iter().filter(|case| case.check_types) {
        let tree = parse_toml(case.text.as_bytes()).unwrap();
        let descriptor = decode_descriptor(&tree, &UnitTable::product())
            .value
            .unwrap();
        let result = hbs_plan::validate_descriptor(
            &descriptor,
            &[std_relay_v1()],
            &[],
            &type_name("acme.relay8"),
            &type_name("acme.relay8"),
            &UnitTable::product(),
        );
        assert!(result.value.is_none());
        let actual: Vec<_> = result
            .diagnostics
            .iter()
            .map(|diagnostic| {
                let before = &case.text[..diagnostic.range.start];
                let line = before.bytes().filter(|byte| *byte == b'\n').count() + 1;
                let column = before.rsplit('\n').next().unwrap().chars().count() + 1;
                format!(
                    "{line}:{column} {} {} {} {}..{}",
                    diagnostic.severity.as_str(),
                    diagnostic.layer.as_str(),
                    diagnostic.kind.0,
                    diagnostic.range.start,
                    diagnostic.range.end
                )
            })
            .collect();
        assert_eq!(
            actual,
            case.diagnostics.lines().skip(1).collect::<Vec<_>>(),
            "{}",
            case.name
        );
    }
}

#[test]
fn loading_builds_the_vendor_index_and_retains_exact_descriptor_schema_and_provenance() {
    let (root, place) = scratch("n9d-descriptor-vendor");
    let folder = place.join("acme.relay8");
    write(&folder.join("pack.toml"), manifest(""));
    write(&folder.join("relay.driver.toml"), VENDOR);
    let places = PackPlaces {
        product: Some(hbs_files::fixtures::product_place()),
        user: None,
        project: Some(place),
    };
    let loaded = load_registry_with_drivers(&places, None, &[]);
    assert_eq!(loaded.drivers.len(), 1, "{:?}", loaded.parts);
    let driver = &loaded.drivers[0];
    assert_eq!(driver.file.text, VENDOR);
    assert_eq!(driver.file.digest, hbs_files::digest(VENDOR.as_bytes()));
    assert_eq!(driver.pack, type_name("acme.relay8"));
    assert_eq!(driver.schema().settings[0].name, name("baud"));
    assert_eq!(driver.schema().target[0].name, name("unit"));
    let registry = Registry::build(loaded.parts, UnitTable::product());
    assert_eq!(registry.vendors().actions.len(), 1);
    let entry = &registry.vendors().actions[0];
    assert_eq!(entry.action, name("blink"));
    let bound = hbs_plan::bind_vendor_call(
        registry.vendors(),
        &std_relay_v1().id,
        &name("acme"),
        &name("blink"),
        &[],
    )
    .unwrap();
    assert_eq!(bound.arguments, [(name("level"), Value::Int(1))]);
    let document =
        hbs_text::fixtures::document_lf("uses relay ign\ntest Vendor\n  ign.acme.blink level=2\n");
    let script = hbs_script::parse(&document);
    let hash = hbs_schema::fixtures::digest('c');
    let files = [hbs_plan::SourceFile::new(&document, &script, &hash)];
    let profile = hbs_bench::fixtures::dut_ecu_a();
    let input = hbs_plan::PlanInput {
        files: &files,
        registry: &registry,
        pack_groups: &[],
        listed: &[],
        dut: Some(hbs_plan::DutInput {
            profile: &profile,
            procedures: None,
        }),
    };
    let plan = hbs_plan::build(&input);
    assert_eq!(
        plan.diagnostics()
            .iter()
            .filter(|entry| entry.kind.0 == "vendor-action")
            .count(),
        1
    );
    assert!(plan.into_runnable().is_ok());
    let form = hbs_plan::form(
        &input,
        hbs_plan::ProcedureLayers::default(),
        0,
        document.lines()[2].id,
    )
    .unwrap();
    assert!(
        matches!(form, hbs_plan::FormAnswer::Resolved(form) if form.vendor_specific && form.vendor_sources == [(type_name("acme.relay8"), type_name("acme.relay8"))])
    );
    let bench = hbs_bench::fixtures::bench_desk3();
    let device = bench
        .devices
        .iter()
        .find(|device| device.driver.value == type_name("acme.relay8"))
        .unwrap();
    let result = hbs_plan::check_device(device, Some(&driver.schema()), registry.units()).unwrap();
    let hbs_plan::TableCheck::Checked { keys, unknown } = result.settings else {
        panic!("settings not checked")
    };
    assert!(matches!(
        keys[0].state,
        hbs_plan::KeyState::Written {
            value: Value::Int(9600),
            ..
        }
    ));
    assert_eq!(
        unknown
            .iter()
            .map(|entry| entry.key.as_str())
            .collect::<Vec<_>>(),
        ["dtr", "rts"]
    );
    let mut role = hbs_bench::fixtures::dut_ecu_a().roles.remove(0);
    role.target = None;
    let checked = hbs_plan::check_target(&role, Some(&driver.schema()), registry.units()).unwrap();
    assert!(
        matches!(checked, hbs_plan::TableCheck::Checked { keys, unknown } if unknown.is_empty() && keys[0].state == hbs_plan::KeyState::Filled { value: Value::Int(1) })
    );
    role.target = Some(parse_toml(b"unit = 248\n").unwrap().root);
    let checked = hbs_plan::check_target(&role, Some(&driver.schema()), registry.units()).unwrap();
    assert!(
        matches!(checked, hbs_plan::TableCheck::Checked { keys, .. } if matches!(keys[0].state, hbs_plan::KeyState::Refused { .. }))
    );
    remove(&root);
}

#[test]
fn manifest_metadata_never_overrides_descriptor_and_invalid_driver_is_unavailable() {
    let (root, place) = scratch("n9d-descriptor-conflict");
    let folder = place.join("acme.relay8");
    let manifest = manifest(
        "identify = \"none\"\nsettings = { baud = { type = \"int\" } }\ntarget = { unit = { type = \"int\" } }\nopen_effects = [\"bytes\"]\n",
    );
    write(&folder.join("pack.toml"), &manifest);
    write(&folder.join("relay.driver.toml"), VENDOR);
    let places = PackPlaces {
        product: Some(hbs_files::fixtures::product_place()),
        user: None,
        project: Some(place),
    };
    let loaded = load_registry_with_drivers(&places, None, &[]);
    assert!(loaded.drivers.is_empty());
    assert!(loaded.parts.vendor.is_empty());
    let part = loaded
        .parts
        .packs
        .iter()
        .find(|part| part.folder == "acme.relay8")
        .unwrap();
    assert!(part.manifest.as_ref().unwrap().drivers.is_empty());
    let keys = ["identify", "open_effects", "settings", "target"];
    for (source, in_manifest) in [(manifest.as_str(), true), (VENDOR, false)] {
        let mut seen = Vec::new();
        for problem in &part.problems {
            let diagnostics = match problem {
                PartProblem::Manifest { diagnostics, text } if in_manifest && text == source => {
                    diagnostics
                }
                PartProblem::Findings {
                    diagnostics,
                    text,
                    file,
                } if !in_manifest && file == "relay.driver.toml" && text == source => diagnostics,
                _ => continue,
            };
            for diagnostic in diagnostics {
                assert_eq!(diagnostic.kind.0, "key-conflict");
                seen.push((diagnostic.range.start, diagnostic.range.end));
            }
        }
        let mut expected: Vec<_> = keys
            .iter()
            .map(|key| {
                let start = source.find(&format!("\n{key} =")).unwrap() + 1;
                (start, start + key.len())
            })
            .collect();
        seen.sort();
        expected.sort();
        assert_eq!(seen, expected);
    }
    remove(&root);
}

#[test]
fn unreadable_or_untyped_descriptor_never_becomes_an_empty_valid_schema() {
    let (root, place) = scratch("n9d-descriptor-failed");
    let folder = place.join("acme.relay8");
    write(&folder.join("pack.toml"), manifest(""));
    let places = PackPlaces {
        product: Some(hbs_files::fixtures::product_place()),
        user: None,
        project: Some(place),
    };
    for bytes in [
        b"not toml".as_slice(),
        &[0xff],
        b"identify = \"none\"\n".as_slice(),
        VENDOR
            .replace("BLINK {channel}", "BLINK {invented}")
            .as_bytes(),
    ] {
        write(&folder.join("relay.driver.toml"), bytes);
        let loaded = load_registry_with_drivers(&places, None, &[]);
        assert!(loaded.drivers.is_empty());
        assert!(loaded.parts.vendor.is_empty());
        let part = loaded
            .parts
            .packs
            .iter()
            .find(|part| part.folder == "acme.relay8")
            .unwrap();
        assert!(!part.problems.is_empty());
        assert!(part.manifest.as_ref().unwrap().drivers.is_empty());
    }
    write(&folder.join("relay.driver.toml"), TEXT_DESCRIPTOR_RELAY8);
    let loaded = load_registry_with_drivers(&places, None, &[]);
    assert_eq!(loaded.drivers.len(), 1, "{:?}", loaded.parts);
    let driver = &loaded.drivers[0];
    assert!(driver.schema().settings.is_empty());
    let bench = hbs_bench::fixtures::bench_desk3();
    let device = bench
        .devices
        .iter()
        .find(|device| device.driver.value == type_name("acme.relay8"))
        .unwrap();
    let result =
        hbs_plan::check_device(device, Some(&driver.schema()), &UnitTable::product()).unwrap();
    assert!(
        matches!(result.settings, hbs_plan::TableCheck::Checked { keys, unknown } if keys.is_empty() && unknown.iter().map(|entry| entry.key.as_str()).collect::<Vec<_>>() == ["baud", "dtr", "rts"])
    );
    remove(&root);
}

#[test]
fn shared_descriptor_keeps_both_providers_and_refuses_an_unavailable_implemented_type() {
    let (root, place) = scratch("n9d-descriptor-providers");
    let folder = place.join("acme.relay8");
    let second = "\n[[driver]]\nid = \"acme.second\"\nimplements = [\"relay@1\"]\ngroups = []\ntransports = [\"serial\"]\ndescriptor = \"relay.driver.toml\"\n";
    write(&folder.join("pack.toml"), manifest(second));
    write(&folder.join("relay.driver.toml"), VENDOR);
    let places = PackPlaces {
        product: Some(hbs_files::fixtures::product_place()),
        user: None,
        project: Some(place),
    };
    let loaded = load_registry_with_drivers(&places, None, &[]);
    assert_eq!(loaded.drivers.len(), 2);
    assert_eq!(loaded.drivers[0].file, loaded.drivers[1].file);
    assert!(std::sync::Arc::ptr_eq(
        &loaded.drivers[0].file,
        &loaded.drivers[1].file,
    ));
    let registry = Registry::build(loaded.parts, UnitTable::product());
    assert_eq!(
        registry
            .vendors()
            .actions
            .iter()
            .map(|entry| entry.driver.as_str())
            .collect::<Vec<_>>(),
        ["acme.relay8", "acme.second"]
    );
    write(
        &folder.join("pack.toml"),
        manifest(&second.replace("relay@1", "relay@2")),
    );
    let loaded = load_registry_with_drivers(&places, None, &[]);
    assert_eq!(loaded.drivers.len(), 1);
    assert_eq!(loaded.drivers[0].driver.id, type_name("acme.relay8"));
    let part = loaded
        .parts
        .packs
        .iter()
        .find(|part| part.folder == "acme.relay8")
        .unwrap();
    assert_eq!(part.manifest.as_ref().unwrap().drivers.len(), 1);
    assert!(part.problems.iter().any(|problem| matches!(problem, PartProblem::Findings { diagnostics, .. } if diagnostics.iter().any(|diagnostic| diagnostic.kind.0 == "template-type"))));
    remove(&root);
}
