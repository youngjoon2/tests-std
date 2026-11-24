use hbs_catalog::{
    CommandId, GroupFilePart, ManifestPart, PackPart, PackPlace, PackState, PinFit, Registry,
    RegistryParts,
};
use hbs_plan::{OfferedGroup, ReachError, ReachedGroups, reached_pack_groups};
use hbs_schema::{
    UnitTable,
    fixtures::{digest, type_name},
};
use hbs_script::Script;
use proptest::prelude::*;

fn id(name: &str) -> CommandId {
    CommandId {
        name: type_name(name),
        major: Some(1),
    }
}
fn script(text: &str) -> Script {
    hbs_script::parse(&hbs_text::fixtures::document_lf(text))
}

pub(super) fn registry() -> Registry {
    let groups = [
        ("outer", "group outer\n  call chain.inner\n"),
        ("inner", "group inner\n  wait 1 ms\n"),
        ("other", "group other\n  wait 2 ms\n"),
    ];
    Registry::build(
        RegistryParts {
            packs: vec![PackPart {
                place: PackPlace::Product,
                folder: "chain".into(),
                state: PackState::Product,
                digest: Some(digest('a')),
                pin: PinFit::NotPinned,
                types: vec![],
                problems: vec![],
                manifest: Some(ManifestPart {
                    csv_map: None,
                    id: type_name("chain"),
                    version: "1.0.0".into(),
                    license: "MIT".into(),
                    has_program_driver: false,
                    code_commands: Vec::new(),
                    drivers: vec![],
                }),
                groups: groups
                    .into_iter()
                    .map(|(name, text)| GroupFilePart {
                        id: id(&format!("chain.{name}")),
                        file: format!("{name}.hbt"),
                        digest: digest('b'),
                        text: text.into(),
                    })
                    .collect(),
            }],
            vendor: Vec::new(),
            type_pins: vec![],
            unmatched_pins: vec![],
            not_read: vec![],
            problems: vec![],
        },
        UnitTable::product(),
    )
}

#[test]
fn reached_groups_follow_calls_in_breadth_first_file_order_and_preserve_each_id() {
    let registry = registry();
    let outer = script("group outer\n  call chain.inner\n");
    let inner = script("group inner\n  call chain.outer\n");
    let other = script("group other\n  wait 2 ms\n");
    let ids = [
        vec![id("chain.other")],
        vec![id("chain.inner")],
        vec![id("chain.outer")],
    ];
    let offered = [
        OfferedGroup {
            script: &other,
            ids: &ids[0],
        },
        OfferedGroup {
            script: &inner,
            ids: &ids[1],
        },
        OfferedGroup {
            script: &outer,
            ids: &ids[2],
        },
    ];
    for text in [
        "test T\n  wait 1 ms\n",
        "test T\n  call local\n  call dut.reset\n  call chain.missing\n",
    ] {
        assert_eq!(
            reached_pack_groups(&[&script(text)], &registry, &offered),
            Ok(ReachedGroups {
                files: vec![],
                groups: vec![]
            })
        );
    }
    let root = script("test T\n  call chain.outer\n  call chain.outer\n");
    assert_eq!(
        reached_pack_groups(&[&root], &registry, &offered),
        Ok(ReachedGroups {
            files: vec![2, 1],
            groups: vec![(id("chain.outer"), 2), (id("chain.inner"), 1)]
        })
    );
    assert_eq!(
        reached_pack_groups(&[&root], &registry, &[]),
        Ok(ReachedGroups {
            files: vec![],
            groups: vec![]
        })
    );
    let closure = script("group unused\n  call chain.other\n");
    let procedure = script("group reset\n  call chain.inner\n");
    assert_eq!(
        reached_pack_groups(&[&root, &closure, &procedure], &registry, &offered),
        Ok(ReachedGroups {
            files: vec![2, 0, 1],
            groups: vec![
                (id("chain.outer"), 2),
                (id("chain.other"), 0),
                (id("chain.inner"), 1)
            ]
        })
    );
    let both = [id("chain.inner"), id("chain.outer")];
    let combined = [OfferedGroup {
        script: &outer,
        ids: &both,
    }];
    assert_eq!(
        reached_pack_groups(&[&root], &registry, &combined),
        Ok(ReachedGroups {
            files: vec![0],
            groups: vec![(id("chain.outer"), 0), (id("chain.inner"), 0)]
        })
    );
    let member = script("test T\n  call supply.set\n");
    let member_ids = [id("supply.set")];
    assert_eq!(
        reached_pack_groups(
            &[&member],
            &hbs_catalog::fixtures::std_registry(),
            &[OfferedGroup {
                script: &outer,
                ids: &member_ids
            }]
        ),
        Ok(ReachedGroups {
            files: vec![],
            groups: vec![]
        })
    );
}

#[test]
fn duplicate_offers_are_refused_even_when_unreached_in_first_offer_order() {
    let registry = registry();
    let empty = script("");
    let first = [id("chain.outer"), id("chain.inner")];
    let second = [id("chain.inner")];
    let third = [id("chain.outer")];
    let offered = [
        OfferedGroup {
            script: &empty,
            ids: &first,
        },
        OfferedGroup {
            script: &empty,
            ids: &second,
        },
        OfferedGroup {
            script: &empty,
            ids: &third,
        },
    ];
    assert_eq!(
        reached_pack_groups(&[], &registry, &offered),
        Err(ReachError::OfferedTwice {
            id: first[0].clone()
        })
    );
    let duplicate_in_one_file = [first[0].clone(), first[0].clone()];
    assert!(
        reached_pack_groups(
            &[],
            &registry,
            &[OfferedGroup {
                script: &empty,
                ids: &duplicate_in_one_file
            }]
        )
        .is_ok()
    );
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]
    #[test]
    fn reached_groups_are_unique_deterministic_and_only_reachable(order in prop::collection::vec(0usize..3, 0..25)) {
        let registry = registry();
        let names = ["chain.outer", "chain.inner", "chain.other"];
        let scripts = [script("group outer\n  wait 1 ms\n"), script("group inner\n  wait 1 ms\n"), script("group other\n  wait 1 ms\n")];
        let ids: Vec<_> = names.iter().map(|name| vec![id(name)]).collect();
        let offered: Vec<_> = scripts.iter().zip(&ids).map(|(script, ids)| OfferedGroup { script, ids }).collect();
        let mut text = String::from("test T\n");
        let mut expected = Vec::new();
        for &index in &order { text.push_str(&format!("  call {}\n", names[index])); if !expected.contains(&index) { expected.push(index); } }
        let input = script(&text);
        let first = reached_pack_groups(&[&input], &registry, &offered);
        prop_assert_eq!(&first, &reached_pack_groups(&[&input], &registry, &offered));
        let reached = first.expect("unique ids");
        prop_assert_eq!(&reached.files, &expected);
        prop_assert_eq!(reached.groups, expected.iter().map(|&index| (ids[index][0].clone(), index)).collect::<Vec<_>>());
    }
}
