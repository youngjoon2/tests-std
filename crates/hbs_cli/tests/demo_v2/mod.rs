#![cfg(test)]
use hbs_bench::fixtures::{
    TEXT_DESCRIPTOR_DEMO_FAN, TEXT_MANIFEST_DEMO_V2, TEXT_PROJECT_DEMO_V2, descriptor_demo_fan,
    manifest_demo_v2, project_demo_v2,
};
use hbs_catalog::fixtures::{demo_fan_v1, units_demo};
use hbs_schema::fixtures::type_name;

#[test]
fn hand_values_match_the_new_pack_without_changing_type_or_command_bytes() {
    let tree = hbs_files::parse_toml(TEXT_MANIFEST_DEMO_V2.as_bytes()).unwrap();
    let decoded = hbs_bench::decode_manifest(&tree, Some("demo"));
    assert!(decoded.diagnostics.is_empty(), "{:?}", decoded.diagnostics);
    assert_eq!(decoded.value, Some(manifest_demo_v2()));
    let tree = hbs_files::parse_toml(TEXT_PROJECT_DEMO_V2.as_bytes()).unwrap();
    assert_eq!(
        hbs_bench::decode_project(&tree).value,
        Some(project_demo_v2())
    );
    let tree = hbs_files::parse_toml(TEXT_DESCRIPTOR_DEMO_FAN.as_bytes()).unwrap();
    let decoded = hbs_bench::descriptor::decode_descriptor(&tree, &units_demo());
    assert!(decoded.diagnostics.is_empty(), "{:?}", decoded.diagnostics);
    assert_eq!(decoded.value, Some(descriptor_demo_fan()));
    let checked = hbs_plan::validate_descriptor(
        &descriptor_demo_fan(),
        &[demo_fan_v1()],
        &[],
        &type_name("demo"),
        &type_name("demo.fan_ascii"),
        &units_demo(),
    );
    assert!(checked.diagnostics.is_empty(), "{:?}", checked.diagnostics);
    assert_eq!(
        include_bytes!("../../../../fixtures/s3/demo/.hbstudio/packs/demo/types/fan.type.toml"),
        include_bytes!("../../../../fixtures/s2/demo/.hbstudio/packs/demo/types/fan.type.toml")
    );
    assert_eq!(
        include_bytes!("../../../../fixtures/s3/demo/.hbstudio/packs/demo/commands/fan.hbt"),
        include_bytes!("../../../../fixtures/s2/demo/.hbstudio/packs/demo/commands/fan.hbt")
    );
}

#[test]
fn descriptor_stream_uses_only_an_explicit_event_reading_schema() {
    let mut kind = demo_fan_v1();
    kind.readings
        .iter_mut()
        .find(|r| r.name.as_str() == "alarm")
        .unwrap()
        .class = hbs_catalog::ReadingClass::Level;
    let check = |kind| {
        hbs_plan::validate_descriptor(
            &descriptor_demo_fan(),
            &[kind],
            &[],
            &type_name("demo"),
            &type_name("demo.fan_ascii"),
            &units_demo(),
        )
    };
    assert!(check(kind).value.is_none());
    let mut kind = demo_fan_v1();
    kind.readings
        .iter_mut()
        .find(|r| r.name.as_str() == "alarm")
        .unwrap()
        .fields
        .pop();
    assert!(check(kind).value.is_none());
    let mut kind = demo_fan_v1();
    kind.readings
        .iter_mut()
        .find(|r| r.name.as_str() == "alarm")
        .unwrap()
        .group = Some(hbs_schema::fixtures::name("alarms"));
    assert!(check(kind).value.is_none());
}

fn root() -> std::path::PathBuf {
    super::support::repository()
}
fn project_packs() -> std::path::PathBuf {
    root().join("fixtures/s3/demo/.hbstudio/packs")
}
/// The product place of these cases: the repository's std pack alone, copied into a scratch
/// folder (`support::product_packs`: the repository's calc pack has no program, package CALC-N2).
fn product_place() -> std::path::PathBuf {
    let folder = hbs_testkit::scratch_dir("demo-v2-product");
    super::support::product_packs(&folder);
    folder.join("packs")
}
fn places(user: bool, project: bool) -> hbs_files::PackPlaces {
    hbs_files::PackPlaces {
        product: Some(product_place()),
        user: user.then(|| root().join("fixtures/s3/user/packs")),
        project: project.then(project_packs),
    }
}
fn registry(places: &hbs_files::PackPlaces, project: &hbs_bench::Project) -> hbs_catalog::Registry {
    hbs_catalog::Registry::build(
        hbs_files::load_registry(places, Some(project), &[]),
        hbs_schema::UnitTable::product(),
    )
}

#[test]
fn loaded_registry_and_vendor_declaration_match_hand_values() {
    let loaded = hbs_files::load_registry_with_drivers(
        &hbs_files::PackPlaces {
            product: Some(hbs_files::fixtures::frozen_product_place()),
            ..places(false, true)
        },
        Some(&project_demo_v2()),
        &[],
    );
    assert_eq!(loaded.drivers.len(), 1);
    assert_eq!(loaded.drivers[0].descriptor, descriptor_demo_fan());
    assert_eq!(
        loaded.drivers[0].validation.vendor,
        vec![hbs_catalog::fixtures::vendor_demo_indicator()]
    );
    let actual = hbs_catalog::Registry::build(loaded.parts, hbs_schema::UnitTable::product());
    hbs_files::fixtures::assert_archived_registry(
        &actual,
        hbs_catalog::fixtures::registry_demo_v2(),
    );
    let content = hbs_files::registry_content_digest(
        &actual
            .packs()
            .iter()
            .filter(|p| p.selected)
            .map(|p| (p.id.clone(), p.version.clone(), p.digest.clone()))
            .collect::<Vec<_>>(),
        actual.pins(),
    );
    assert_eq!(content, hbs_catalog::fixtures::digest_demo_registry_v2());
}

#[test]
fn user_copies_preserve_both_versions_and_pin_and_conflict_rules() {
    for (version, base, files) in [
        (
            "0.1.0",
            "fixtures/s2/demo/.hbstudio/packs/demo",
            vec!["pack.toml", "types/fan.type.toml", "commands/fan.hbt"],
        ),
        (
            "0.2.0",
            "fixtures/s3/demo/.hbstudio/packs/demo",
            vec![
                "pack.toml",
                "types/fan.type.toml",
                "commands/fan.hbt",
                "fan.driver.toml",
            ],
        ),
    ] {
        for file in files {
            assert_eq!(
                std::fs::read(root().join(base).join(file)).unwrap(),
                std::fs::read(
                    root()
                        .join("fixtures/s3/user/packs/demo")
                        .join(version)
                        .join(file)
                )
                .unwrap()
            );
        }
    }
    let old = registry(&places(true, false), &hbs_bench::fixtures::project_demo());
    assert!(old.problems().is_empty(), "{:?}", old.problems());
    let selected = old
        .packs()
        .iter()
        .filter(|p| p.id.as_str() == "demo" && p.selected)
        .collect::<Vec<_>>();
    assert_eq!(selected.len(), 1);
    assert_eq!(selected[0].version, "0.1.0");
    assert_eq!(
        selected[0].digest,
        hbs_catalog::fixtures::digest_demo_pack()
    );
    let both = registry(&places(true, true), &project_demo_v2());
    assert!(both.problems().is_empty(), "{:?}", both.problems());
    let selected = both
        .packs()
        .iter()
        .find(|p| p.id.as_str() == "demo" && p.selected)
        .unwrap();
    assert_eq!(selected.version, "0.2.0");
    assert_eq!(
        selected.places,
        vec![
            hbs_catalog::PackPlace::User,
            hbs_catalog::PackPlace::Project
        ]
    );

    let scratch = hbs_testkit::scratch_dir("demo-v2-conflict");
    let pack = scratch.join("packs/demo");
    for file in [
        "pack.toml",
        "types/fan.type.toml",
        "commands/fan.hbt",
        "fan.driver.toml",
    ] {
        let destination = pack.join(file);
        std::fs::create_dir_all(destination.parent().unwrap()).unwrap();
        std::fs::copy(project_packs().join("demo").join(file), destination).unwrap();
    }
    let changed = TEXT_DESCRIPTOR_DEMO_FAN.to_owned() + "# a different exact listed file\n";
    std::fs::write(pack.join("fan.driver.toml"), changed).unwrap();
    let mut conflicted_places = places(true, true);
    conflicted_places.project = Some(scratch.join("packs"));
    let conflict = registry(&conflicted_places, &project_demo_v2());
    assert!(conflict.problems().iter().any(|p| matches!(p, hbs_catalog::RegistryProblem::PackConflict { id, .. } if id.as_str() == "demo")));
    assert!(
        conflict
            .packs()
            .iter()
            .filter(|p| p.id.as_str() == "demo")
            .all(|p| !p.selected)
    );
    std::fs::remove_dir_all(scratch).unwrap();
}

#[test]
fn independent_digest_blocks_cover_files_pack_registry_and_run_inputs() {
    let text = hbs_catalog::fixtures::TEXT_DIGESTS_DEMO_V2;
    assert!(!text.contains('\r'));
    let mut lines = text.lines().peekable();
    assert_eq!(lines.next(), Some("hbs-digests 1"));
    let mut blocks = 0;
    while let Some(line) = lines.next() {
        let (hash, label) = line.split_once("  ").unwrap();
        let mut hashed = String::new();
        while lines.peek().is_some_and(|line| line.starts_with("  ")) {
            hashed.push_str(&lines.next().unwrap()[2..]);
            hashed.push('\n');
        }
        let bytes = if hashed.is_empty() {
            std::fs::read(root().join(label)).unwrap()
        } else {
            hashed.into_bytes()
        };
        assert!(!bytes.contains(&b'\r'));
        assert_eq!(hbs_files::digest(&bytes).as_str(), hash, "{label}");
        blocks += 1;
    }
    assert_eq!(blocks, 12);
    let listed = manifest_demo_v2()
        .files
        .into_iter()
        .map(|file| {
            let bytes = std::fs::read(project_packs().join("demo").join(&file.value)).unwrap();
            (file.value, hbs_files::digest(&bytes))
        })
        .collect::<Vec<_>>();
    assert_eq!(
        hbs_files::pack_digest(&listed),
        hbs_catalog::fixtures::digest_demo_pack_v2()
    );
}

#[test]
fn hand_admission_is_exact_and_a_changed_listed_file_disables_it() {
    use hbs_catalog::PackState;
    use hbs_machine_store::read::{PackCandidate, StoreRoot, TrustReader, pack_states};
    let scratch = hbs_testkit::scratch_dir("demo-v2-trust");
    std::fs::create_dir_all(&scratch).unwrap();
    std::fs::write(
        scratch.join("trust.json"),
        include_bytes!("../../../../fixtures/s3/demo/store/trust.json"),
    )
    .unwrap();
    let record = TrustReader::open(StoreRoot::new(scratch.clone()).unwrap())
        .unwrap()
        .read_trust()
        .unwrap();
    assert_eq!(record, hbs_machine_store::fixtures::trust_demo_v2());
    let candidate = PackCandidate {
        pack: type_name("demo"),
        version: manifest_demo_v2().version,
        place: hbs_catalog::PackPlace::Project,
        digest: hbs_catalog::fixtures::digest_demo_pack_v2(),
    };
    assert_eq!(
        pack_states(&record, std::slice::from_ref(&candidate)).unwrap()[0].state,
        PackState::Enabled
    );
    let mut listed = manifest_demo_v2()
        .files
        .into_iter()
        .map(|file| {
            let bytes = std::fs::read(project_packs().join("demo").join(&file.value)).unwrap();
            (file.value, hbs_files::digest(&bytes))
        })
        .collect::<Vec<_>>();
    let altered = scratch.join("fan.driver.toml");
    std::fs::write(
        &altered,
        TEXT_DESCRIPTOR_DEMO_FAN.to_owned() + "# changed\n",
    )
    .unwrap();
    listed
        .iter_mut()
        .find(|(file, _)| file == "fan.driver.toml")
        .unwrap()
        .1 = hbs_files::digest(&std::fs::read(altered).unwrap());
    let changed = PackCandidate {
        digest: hbs_files::pack_digest(&listed),
        ..candidate.clone()
    };
    assert_eq!(
        pack_states(&record, &[changed]).unwrap()[0].state,
        PackState::Changed
    );
    let user = PackCandidate {
        place: hbs_catalog::PackPlace::User,
        ..candidate
    };
    assert_eq!(
        pack_states(&record, &[user]).unwrap()[0].state,
        PackState::NotEnabled
    );
    std::fs::remove_dir_all(scratch).unwrap();
}

#[test]
fn new_reference_header_changes_only_pack_identity_and_dependent_digests() {
    let old = include_str!("../../../../fixtures/s2/demo/runs/demo_fan.run.jsonl");
    let new = include_str!("../../../../fixtures/s3/demo/runs/demo_fan.run.jsonl");
    assert_eq!(
        old.split_once('\n').unwrap().1,
        new.split_once('\n').unwrap().1
    );
    for line in new.lines() {
        let event = hbs_wire::record::decode_line(line, &units_demo()).unwrap();
        assert!(event.unknown_fields.is_empty());
        assert_eq!(
            hbs_wire::record::encode_line(&event.value, &units_demo()).unwrap(),
            line
        );
    }
    assert!(new.contains(hbs_catalog::fixtures::digest_demo_pack_v2().as_str()));
    assert!(new.contains(hbs_catalog::fixtures::digest_demo_registry_v2().as_str()));
    assert!(!new.contains(hbs_catalog::fixtures::digest_demo_pack().as_str()));
    let inputs = hbs_catalog::fixtures::TEXT_DIGESTS_DEMO_V2
        .lines()
        .find(|line| line.ends_with("  inputs demo_fan v2"))
        .unwrap()
        .split_once("  ")
        .unwrap()
        .0;
    assert!(new.lines().next().unwrap().contains(inputs));
}

#[test]
fn hand_conformance_transcript_has_valid_bodies_and_exact_invented_bytes() {
    use hbs_rpc::{Message, MessageKind};
    use hbs_wire::device::*;
    let text = include_str!("../../../../fixtures/s3/demo/transcripts/pack_test.transcript");
    let mut lines = text.lines();
    assert_eq!(lines.next(), Some("hbs-transcript 1 bundle C"));
    let mut requests = std::collections::BTreeMap::new();
    let mut writes = Vec::new();
    let mut replies = 0;
    fn check<T: Body>(raw: &hbs_rpc::RawValue) {
        let received = T::decode(raw).unwrap();
        assert!(received.unknown_fields.is_empty());
        assert_eq!(received.value.encode().unwrap().get(), raw.get());
    }
    for line in lines {
        let (direction, json) = line.split_once(' ').unwrap();
        let message = Message::parse(json.as_bytes()).unwrap();
        match &message.kind {
            MessageKind::Request { id, method } => {
                assert_eq!(direction, ">");
                assert!(requests.insert(id.clone(), method.clone()).is_none());
                let params = message.field("params").unwrap();
                match method.as_str() {
                    "initialize" => check::<Initialize>(params),
                    "device.open" => check::<DeviceOpen>(params),
                    "device.safe_plan" => check::<SafePlan>(params),
                    "device.invoke" => check::<Invoke>(params),
                    "device.safe" => check::<Safe>(params),
                    "device.close" => check::<Close>(params),
                    "shutdown" => check::<Empty>(params),
                    _ => panic!("unexpected method {method}"),
                }
            }
            MessageKind::Notification { method } => {
                let params = message.field("params").unwrap();
                match hbs_wire::device::Method::parse(method) {
                    Some(hbs_wire::device::Method::TunnelWrite) => {
                        assert_eq!(direction, "<");
                        check::<TunnelWrite>(params);
                        writes.push(TunnelWrite::decode(params).unwrap().value.bytes);
                    }
                    Some(hbs_wire::device::Method::TunnelRead) => {
                        assert_eq!(direction, ">");
                        check::<TunnelRead>(params);
                        assert_eq!(
                            TunnelRead::decode(params).unwrap().value.bytes,
                            b"DEMO,EXAMPLE0001\n"
                        );
                    }
                    _ => panic!("unexpected notification {method}"),
                }
            }
            MessageKind::Response { id, is_error } => {
                assert_eq!(direction, "<");
                assert!(!is_error);
                let result = message.field("result").unwrap();
                let method = requests.remove(id).unwrap();
                match method.as_str() {
                    "initialize" => check::<Initialized>(result),
                    "device.open" => check::<DeviceOpened>(result),
                    "device.safe_plan" => check::<SafePlanStored>(result),
                    "device.invoke" => check::<Invoked>(result),
                    "device.safe" => check::<SafeDone>(result),
                    "device.close" | "shutdown" => check::<Empty>(result),
                    _ => panic!("unexpected reply {method}"),
                }
                replies += 1;
            }
        }
    }
    assert!(requests.is_empty());
    assert_eq!(replies, 8);
    assert_eq!(
        writes,
        [
            b"ID?\n".to_vec(),
            b"SPEED 1200\n".to_vec(),
            b"START\n".to_vec(),
            b"STOP\n".to_vec()
        ]
    );
}
