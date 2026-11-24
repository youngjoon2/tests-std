#[test]
fn an_empty_vendor_index_does_not_change_the_ordinary_catalogue() {
    let registry =
        hbs_catalog::Registry::new(Vec::new(), hbs_schema::UnitTable::product()).unwrap();
    let before = registry.clone();
    assert_eq!(
        hbs_catalog::bind_vendor(&registry, &[]),
        Ok(hbs_catalog::VendorSet {
            actions: Vec::new(),
            conflicts: Vec::new()
        })
    );
    assert_eq!(registry, before);
}

#[cfg(all(test, feature = "fixtures"))]
mod selected {
    use hbs_catalog::*;
    use hbs_schema::fixtures::{digest, name, type_id, type_name};
    use hbs_schema::{UnitTable, Value, ValueType};

    fn pack(id: &str) -> PackPart {
        PackPart {
            place: PackPlace::Project,
            folder: id.into(),
            manifest: Some(ManifestPart {
                csv_map: None,
                id: type_name(id),
                version: "1.0.0".into(),
                license: "MIT".into(),
                has_program_driver: false,
                code_commands: Vec::new(),
                drivers: ["io1", "io2"]
                    .into_iter()
                    .map(|suffix| DriverSummary {
                        id: type_name(&format!("{id}.{suffix}")),
                        implements: vec![type_id("alpha.fan", 1)],
                        groups: Vec::new(),
                        transports: Vec::new(),
                    })
                    .collect(),
            }),
            state: PackState::NotEnabled,
            digest: Some(digest('e')),
            pin: PinFit::NotPinned,
            types: Vec::new(),
            groups: Vec::new(),
            problems: Vec::new(),
        }
    }
    fn parts() -> RegistryParts {
        let mut parts = fixtures::parts_two_dimensions();
        parts.packs.extend([pack("acme.one"), pack("acme.two")]);
        parts
    }
    fn registry() -> Registry {
        Registry::build(parts(), UnitTable::product())
    }
    #[test]
    fn building_loader_parts_admits_the_index_or_keeps_its_admission_error() {
        let mut parts = parts();
        parts.vendor = vec![declaration("acme.one", "io1", "calibrate", 3)];
        let registry = Registry::build(parts.clone(), UnitTable::product());
        assert_eq!(registry.vendors().actions, parts.vendor);
        parts.vendor[0].pack = type_name("absent.pack");
        let refused = Registry::build(parts, UnitTable::product());
        assert!(refused.vendors().actions.is_empty());
        assert!(refused.problems().iter().any(|problem| matches!(problem, RegistryProblem::Vendor(VendorError::UndeclaredPack(pack)) if pack == &type_name("absent.pack"))));
        assert_eq!(refused.types(), registry.types());
    }
    fn declaration(pack: &str, driver: &str, action: &str, maximum: i128) -> VendorDeclaration {
        VendorDeclaration {
            pack: type_name(pack),
            driver: type_name(&format!("{pack}.{driver}")),
            device_type: type_id("alpha.fan", 1),
            vendor: name("acme"),
            action: name(action),
            params: vec![Param {
                name: name("level"),
                value_type: ValueType::Int,
                limit: None,
                required: true,
                default: None,
                primary: false,
                range: Some((Value::Int(0), Value::Int(maximum))),
                filter: None,
                help: None,
            }],
        }
    }

    #[test]
    fn admission_requires_a_selected_pack_exact_namespace_declared_driver_and_implemented_type() {
        let registry = registry();
        let good = declaration("acme.one", "io1", "calibrate", 10);
        assert_eq!(
            bind_vendor(&registry, std::slice::from_ref(&good))
                .unwrap()
                .actions
                .as_slice(),
            std::slice::from_ref(&good)
        );
        let mut wrong = good.clone();
        wrong.pack = type_name("absent");
        assert_eq!(
            bind_vendor(&registry, &[wrong]),
            Err(VendorError::UndeclaredPack(type_name("absent")))
        );
        let mut wrong = good.clone();
        wrong.vendor = name("another");
        assert_eq!(
            bind_vendor(&registry, &[wrong]),
            Err(VendorError::Namespace {
                pack: type_name("acme.one"),
                vendor: name("another")
            })
        );
        let mut wrong = good.clone();
        wrong.driver = type_name("acme.one.missing");
        assert_eq!(
            bind_vendor(&registry, &[wrong]),
            Err(VendorError::UndeclaredDriver {
                pack: type_name("acme.one"),
                driver: type_name("acme.one.missing")
            })
        );
        let mut wrong = good.clone();
        wrong.device_type = type_id("beta.pump", 1);
        assert_eq!(
            bind_vendor(&registry, &[wrong]),
            Err(VendorError::UndeclaredType(type_id("beta.pump", 1)))
        );
        let mut parts = parts();
        parts
            .packs
            .iter_mut()
            .find(|part| part.folder == "acme.one")
            .unwrap()
            .pin = PinFit::Unfit {
            wanted: "2.0.0".into(),
        };
        let unselected = Registry::build(parts, UnitTable::product());
        assert_eq!(
            bind_vendor(&unselected, &[good]),
            Err(VendorError::UndeclaredPack(type_name("acme.one")))
        );
    }

    #[test]
    fn driver_implementation_does_not_substitute_for_a_type_missing_from_the_registry() {
        let mut parts = parts();
        for part in &mut parts.packs {
            part.types.clear();
        }
        let registry = Registry::build(parts, UnitTable::product());
        assert!(registry.type_by_id(&type_id("alpha.fan", 1)).is_none());
        assert_eq!(
            bind_vendor(
                &registry,
                &[declaration("acme.one", "io1", "calibrate", 10)]
            ),
            Err(VendorError::UndeclaredType(type_id("alpha.fan", 1)))
        );
    }

    #[test]
    fn compatible_drivers_are_retained_in_canonical_order_without_adding_base_members_or_trust() {
        let registry = registry();
        let before = registry.clone();
        let one = declaration("acme.one", "io1", "calibrate", 10);
        let two = declaration("acme.one", "io2", "calibrate", 10);
        let other = declaration("acme.one", "io1", "adjust", 20);
        let loaded = registry
            .with_vendor(&[two.clone(), one.clone(), other.clone()])
            .unwrap();
        assert_eq!(loaded.vendors().actions, [other, one, two]);
        let mut expected =
            include_str!("../../../../fixtures/s3/catalog/vendor-index.lines").lines();
        assert_eq!(expected.next(), Some("hbs-catalog-vendor-index 1"));
        let actual: Vec<_> = loaded
            .vendors()
            .actions
            .iter()
            .map(|entry| {
                format!(
                    "{} {} {} {} {}",
                    entry.device_type,
                    entry.vendor.as_str(),
                    entry.action.as_str(),
                    entry.pack.as_str(),
                    entry.driver.as_str()
                )
            })
            .collect();
        assert_eq!(actual, expected.collect::<Vec<_>>());
        assert!(loaded.vendors().conflicts.is_empty());
        assert_eq!(loaded.types(), before.types());
        assert_eq!(loaded.commands(), before.commands());
        assert_eq!(loaded.units(), before.units());
        assert_eq!(loaded.packs(), before.packs());
        assert!(before.vendors().actions.is_empty());
        assert_eq!(
            loaded
                .packs()
                .iter()
                .find(|pack| pack.id == type_name("acme.one"))
                .unwrap()
                .state,
            PackState::NotEnabled
        );
        let cleared = loaded.with_vendor(&[]).unwrap();
        assert_eq!(cleared, before);
    }

    #[test]
    fn two_packs_duplicate_driver_and_different_parameter_schemas_have_no_winner() {
        let registry = registry();
        let one = declaration("acme.one", "io1", "calibrate", 10);
        for (second, packs) in [
            (
                declaration("acme.two", "io1", "calibrate", 10),
                vec![type_name("acme.one"), type_name("acme.two")],
            ),
            (one.clone(), vec![type_name("acme.one")]),
            (
                declaration("acme.one", "io2", "calibrate", 11),
                vec![type_name("acme.one")],
            ),
        ] {
            let forward = bind_vendor(&registry, &[one.clone(), second.clone()]).unwrap();
            assert_eq!(
                forward,
                bind_vendor(&registry, &[second, one.clone()]).unwrap()
            );
            assert!(forward.actions.is_empty());
            assert_eq!(
                forward.conflicts,
                [VendorConflict {
                    device_type: type_id("alpha.fan", 1),
                    vendor: name("acme"),
                    action: name("calibrate"),
                    packs
                }]
            );
        }
    }

    #[test]
    fn conflicts_remove_only_their_exact_key_and_failed_admission_has_no_partial_registry() {
        let registry = registry();
        let before = registry.clone();
        let one = declaration("acme.one", "io1", "calibrate", 10);
        let other = declaration("acme.one", "io1", "adjust", 10);
        let conflict = declaration("acme.two", "io1", "calibrate", 10);
        let result = bind_vendor(&registry, &[one.clone(), conflict, other.clone()]).unwrap();
        assert_eq!(result.actions, [other]);
        assert_eq!(result.conflicts.len(), 1);
        let mut wrong = one.clone();
        wrong.vendor = name("wrong");
        assert!(registry.clone().with_vendor(&[one, wrong]).is_err());
        assert_eq!(registry, before);
    }
}
