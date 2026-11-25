use hbs_wire::knowledge::{DeclaredValue, Entry, Error, PAGE_ITEMS, Snapshot, VERSION};

const BYTES: &[u8] = include_bytes!("../../../../fixtures/s6/knowledge/snapshot-v2.json");

#[test]
fn the_hand_snapshot_has_one_encoding_and_exact_typed_values() {
    let expected = Snapshot {
        snapshot_version: VERSION,
        registry_generation: 7,
        registry_digest: format!("sha256:{}", "b".repeat(64)),
        selected_profile: Some("example".into()),
        static_input: None,
        entries: vec![
            Entry::DeviceType {
                id: "example.fan@1".into(),
                title: None,
                help: None,
                groups: vec!["tach".into()],
            },
            Entry::Role {
                name: "cooler".into(),
                device_type: "example.fan".into(),
                needs: vec!["tach".into()],
                bound: Some(true),
            },
            Entry::Variable {
                name: "speed".into(),
                value: DeclaredValue::Quantity("850 rpm".into()),
            },
        ],
    };
    assert_eq!(Snapshot::decode(BYTES).unwrap(), expected);
    assert_eq!(expected.encode().unwrap(), BYTES);
}

#[test]
fn a_page_cannot_drop_an_entry_or_lose_its_snapshot_identity() {
    let mut snapshot = Snapshot::decode(BYTES).unwrap();
    snapshot.selected_profile = None;
    snapshot.entries = (0..130)
        .map(|i| Entry::Feature {
            name: i.to_string(),
        })
        .collect();
    let mut cursor = Some(0);
    let mut entries = Vec::new();
    let mut sizes = Vec::new();
    while let Some(offset) = cursor {
        let page = snapshot.page(offset).unwrap();
        assert_eq!(page.registry_generation, snapshot.registry_generation);
        assert_eq!(page.registry_digest, snapshot.registry_digest);
        assert_eq!(page.selected_profile, None);
        assert_eq!(page.offset, entries.len());
        assert_eq!(page.total, 130);
        entries.extend_from_slice(page.entries);
        sizes.push(page.entries.len());
        cursor = page.next_offset;
    }
    assert_eq!(PAGE_ITEMS, 64);
    assert_eq!(sizes, [64, 64, 2]);
    assert_eq!(entries, snapshot.entries);
    assert_eq!(snapshot.page(130).unwrap().entries.len(), 0);
    assert!(matches!(
        snapshot.page(usize::MAX),
        Err(Error::Cursor { total: 130, .. })
    ));
}

#[test]
fn an_unknown_binding_is_distinct_from_an_unbound_role_and_an_unselected_profile() {
    let raw = std::str::from_utf8(BYTES).unwrap();
    for (spelling, expected) in [("false", Some(false)), ("null", None)] {
        let raw = raw.replace("\"bound\":true", &format!("\"bound\":{spelling}"));
        let value = Snapshot::decode(raw.as_bytes()).unwrap();
        assert_eq!(value.page(0).unwrap().selected_profile, Some("example"));
        assert!(matches!(&value.entries[1], Entry::Role{bound,..} if *bound==expected));
    }
}

#[test]
fn structural_private_fields_a_duplicate_or_an_unknown_version_are_refused() {
    let raw = std::str::from_utf8(BYTES).unwrap();
    for member in ["address", "serial", "identity", "hostname"] {
        let invalid = raw.replace(
            "\"bound\":true",
            &format!("\"bound\":true,\"{member}\":\"EXAMPLE0001\""),
        );
        assert!(Snapshot::decode(invalid.as_bytes()).is_err(), "{member}");
    }
    for bad in [
        raw.replace("\"bound\":true", "\"bound\":true,\"bound\":false"),
        raw.replace("\"snapshot_version\":2", "\"snapshot_version\":3"),
        raw.replace("sha256:", "sha999:"),
    ] {
        assert!(Snapshot::decode(bad.as_bytes()).is_err());
    }
}

#[test]
fn each_declaration_value_and_nonempty_static_input_matches_the_hand_wire_bytes() {
    let bytes = include_bytes!("../../../../fixtures/s6/knowledge/all-declarations-v2.json");
    let snapshot = Snapshot::decode(bytes).unwrap();
    assert_eq!(snapshot.encode().unwrap(), bytes);
    assert_eq!(
        serde_json::to_vec(&snapshot.page(0).unwrap()).unwrap(),
        include_bytes!("../../../../fixtures/s6/knowledge/all-declarations-page-v2.json")
    );
}

#[test]
fn a_future_shape_reports_its_revision_before_decoding_entries_and_oversize_is_named() {
    assert!(matches!(
        Snapshot::decode(br#"{"snapshot_version":3,"future_entry":true}"#),
        Err(hbs_wire::knowledge::Error::Version(3))
    ));
    let bytes = vec![b' '; hbs_wire::knowledge::SNAPSHOT_BYTES + 1];
    assert!(
        matches!(Snapshot::decode(&bytes),Err(hbs_wire::knowledge::Error::Bytes{size}) if size==bytes.len())
    );
}

/// Judgment D-26: the static input carries what a type's groups protect, so that the type the
/// knowledge server restores keeps it. The member is written by hand here: the shipped std
/// supply's two declarations, in file order. A type that declares none has no member (the
/// bytes of a device of a snapshot written before it are unchanged), and a device read without
/// the member restores no protection. Mutations caught: `protects` dropped on capture or on
/// restore, `armed` dropped, an empty member written.
#[test]
fn the_static_input_carries_what_a_group_protects() {
    use hbs_catalog::RegistrySnapshot;
    use hbs_catalog::fixtures::{product_supply_v1, std_registry_declared, std_snapshot};
    use std::collections::BTreeMap;
    use std::sync::Arc;

    let supply = hbs_schema::fixtures::type_id("supply", 1);
    let declared = RegistrySnapshot {
        registry: Arc::new(std_registry_declared()),
        ..std_snapshot()
    };
    let snapshot = hbs_wire::knowledge::project(&declared, None, &BTreeMap::new());
    let bytes = snapshot.encode().unwrap();
    let text = std::str::from_utf8(&bytes).unwrap();
    let member = r#","protections":[{"group":"protection","protects":"hardware"},{"group":"watchdog","protects":{"watchdog":{"armed":{"reading":"watchdog_state","field":"state","word":"armed"}}}}]}"#;
    assert_eq!(text.matches(member).count(), 1, "{text}");
    assert_eq!(text.matches(r#""protections""#).count(), 1);
    let restored = Snapshot::decode(&bytes).unwrap().bindings().unwrap();
    let kind = restored.registry.type_by_id(&supply).unwrap();
    assert_eq!(kind.protections, product_supply_v1().protections);

    let frozen = hbs_wire::knowledge::project(&std_snapshot(), None, &BTreeMap::new());
    let bytes = frozen.encode().unwrap();
    assert!(!std::str::from_utf8(&bytes).unwrap().contains("protections"));
    let restored = Snapshot::decode(&bytes).unwrap().bindings().unwrap();
    assert!(
        restored
            .registry
            .type_by_id(&supply)
            .unwrap()
            .protections
            .is_empty()
    );
}
