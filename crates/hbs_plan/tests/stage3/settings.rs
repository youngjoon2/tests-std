use hbs_bench::ParamSchema;
use hbs_catalog::CatalogKind;
use hbs_plan::*;
use hbs_schema::fixtures::name;
use hbs_schema::{Spanned, TreeEntry, TreeKind, TreeTable, TreeValue, UnitTable, Value};
use hbs_text::ByteRange;
use proptest::prelude::*;

fn span() -> ByteRange {
    ByteRange { start: 10, end: 20 }
}
fn param(key: &str, ty: &str, range: Option<&str>, default: Option<&str>) -> ParamSchema {
    let text = |value: &str| Spanned {
        value: value.into(),
        range: span(),
    };
    ParamSchema {
        name: name(key),
        type_word: text(ty),
        range: range.map(text),
        default: default.map(text),
    }
}
fn table(entries: &[(&str, TreeKind)]) -> TreeTable {
    TreeTable {
        range: span(),
        entries: entries
            .iter()
            .map(|(key, kind)| TreeEntry {
                key: (*key).into(),
                key_range: span(),
                value: TreeValue {
                    range: span(),
                    kind: kind.clone(),
                },
            })
            .collect(),
    }
}
fn checked(schema: &[ParamSchema], entries: &[(&str, TreeKind)]) -> TableCheck {
    let mut role = hbs_bench::fixtures::dut_ecu_a().roles.remove(0);
    role.target = Some(table(entries));
    match check_target(
        &role,
        Some(&DriverSchema {
            transports: &[],
            settings: &[],
            target: schema,
        }),
        &UnitTable::product(),
    ) {
        Ok(value) => value,
        Err(error) => panic!("{error:?}"),
    }
}
fn state(schema: ParamSchema, value: Option<TreeKind>) -> KeyState {
    let entries: Vec<_> = value
        .into_iter()
        .map(|value| (schema.name.as_str(), value))
        .collect();
    match checked(std::slice::from_ref(&schema), &entries) {
        TableCheck::Checked { mut keys, unknown } => {
            assert!(unknown.is_empty());
            assert_eq!(keys.len(), 1);
            keys.remove(0).state
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn settings_cases_preserve_written_filled_missing_and_refused_values() {
    let baud = || param("baud", "int", Some("1 .. 115200"), None);
    for value in [1, 9600, 115200] {
        assert_eq!(
            state(baud(), Some(TreeKind::Integer(value))),
            KeyState::Written {
                value: Value::Int(value),
                range: span()
            }
        );
    }
    assert_eq!(
        state(param("dtr", "bool", None, Some("false")), None),
        KeyState::Filled {
            value: Value::Bool(false)
        }
    );
    assert_eq!(state(baud(), None), KeyState::Missing);
    for value in [0, 115201] {
        assert_eq!(
            state(baud(), Some(TreeKind::Integer(value))),
            KeyState::Refused {
                written: TreeValue {
                    range: span(),
                    kind: TreeKind::Integer(value)
                },
                refusal: ValueRefusal::OutOfRange {
                    range: Box::new((Value::Int(1), Value::Int(115200)))
                }
            }
        );
    }
    assert_eq!(
        state(baud(), Some(TreeKind::Text("fast".into()))),
        KeyState::Refused {
            written: TreeValue {
                range: span(),
                kind: TreeKind::Text("fast".into())
            },
            refusal: ValueRefusal::Type(CatalogKind::ValueType)
        }
    );
    // FR-FNA-23 (19.3: a default outside the range is refused): the schema's default 9 is no
    // value of `1 .. 2`, so nothing is filled in. Before, it was `Filled { 9 }`.
    assert_eq!(
        state(param("baud", "int", Some("1 .. 2"), Some("9")), None),
        KeyState::SchemaFault {
            part: SchemaPart::Default,
            kind: CatalogKind::ValueType
        }
    );
    assert_eq!(
        state(param("baud", "int", Some("1 .. 9"), Some("9")), None),
        KeyState::Filled {
            value: Value::Int(9)
        }
    );
    let TableCheck::Checked { keys, unknown } = checked(
        &[baud()],
        &[
            ("baud", TreeKind::Integer(9600)),
            ("parity", TreeKind::Text("none".into())),
        ],
    ) else {
        panic!("checked")
    };
    assert_eq!(keys.len(), 1);
    assert_eq!(
        unknown,
        vec![UnknownKey {
            key: "parity".into(),
            key_range: span()
        }]
    );
}

#[test]
fn schema_faults_are_first_in_type_range_default_order_and_duplicates_are_errors() {
    for (schema, part, kind) in [
        (
            param("v", "volts", Some("bad"), Some("bad")),
            SchemaPart::Type,
            CatalogKind::ValueType,
        ),
        (
            param("v", "int", Some("bad"), Some("bad")),
            SchemaPart::Range,
            CatalogKind::RangeInvalid,
        ),
        (
            param("v", "int", None, Some("fast")),
            SchemaPart::Default,
            CatalogKind::ValueType,
        ),
    ] {
        assert_eq!(
            state(schema, Some(TreeKind::Integer(1))),
            KeyState::SchemaFault { part, kind }
        );
    }
    let role = hbs_bench::fixtures::dut_ecu_a().roles.remove(0);
    let schema = [
        param("baud", "int", None, None),
        param("baud", "bool", None, None),
    ];
    assert_eq!(
        check_target(
            &role,
            Some(&DriverSchema {
                transports: &[],
                settings: &[],
                target: &schema
            }),
            &UnitTable::product()
        ),
        Err(SettingsError::NameTwice { name: name("baud") })
    );
}

#[test]
fn target_quantities_and_raw_text_use_the_catalog_grammar_without_losing_quotes() {
    let speed = || param("speed", "frequency", None, None);
    assert!(
        matches!(state(speed(), Some(TreeKind::Text("4 MHz".into()))), KeyState::Written { value: Value::Quantity(value), .. } if value.unit.symbol == "MHz")
    );
    assert!(matches!(
        state(speed(), Some(TreeKind::Text("4".into()))),
        KeyState::Refused {
            refusal: ValueRefusal::Type(CatalogKind::UnitMissing),
            ..
        }
    ));
    for text in ["EXAMPLE-MCU", "\"EXAMPLE-MCU\"", "", "  "] {
        assert_eq!(
            state(
                param("cpu", "text", None, None),
                Some(TreeKind::Text(text.into()))
            ),
            KeyState::Written {
                value: Value::Text(text.into()),
                range: span()
            }
        );
        assert_eq!(
            state(param("cpu", "text", None, Some(text)), None),
            KeyState::Filled {
                value: Value::Text(text.into())
            }
        );
    }
    assert!(matches!(
        state(
            param(
                "temperature",
                "temperature",
                Some("0 degC .. 30 degC"),
                None
            ),
            Some(TreeKind::Text("280 K".into()))
        ),
        KeyState::Refused {
            refusal: ValueRefusal::Incomparable,
            ..
        }
    ));
}

#[test]
fn device_transport_and_absent_schema_never_become_implicit_passes() {
    let mut device = hbs_bench::fixtures::bench_desk3().devices.remove(0);
    device.settings = None;
    let units = UnitTable::product();
    let params = [
        param("dtr", "bool", None, Some("false")),
        param("rts", "bool", None, Some("false")),
    ];
    let Some(transport) = device.address.as_ref().map(|a| a.value.transport.clone()) else {
        panic!("psu1 of the example bench has an address");
    };
    for transports in [vec![], vec![name("serial")], vec![transport.clone()]] {
        let schema = DriverSchema {
            transports: &transports,
            settings: &params,
            target: &[],
        };
        let result = check_device(&device, Some(&schema), &units).expect("schema valid");
        assert_eq!(
            result.transport,
            if transports.contains(&transport) {
                TransportCheck::Offered
            } else {
                TransportCheck::NotOffered {
                    transport: transport.clone(),
                    offered: transports,
                }
            }
        );
        assert_eq!(
            result.settings,
            TableCheck::Checked {
                keys: vec![
                    KeyCheck {
                        name: name("dtr"),
                        state: KeyState::Filled {
                            value: Value::Bool(false)
                        }
                    },
                    KeyCheck {
                        name: name("rts"),
                        state: KeyState::Filled {
                            value: Value::Bool(false)
                        }
                    }
                ],
                unknown: vec![]
            }
        );
    }
    assert_eq!(
        check_device(&device, None, &units),
        Ok(DeviceCheck {
            transport: TransportCheck::NotChecked,
            settings: TableCheck::SchemaNotGiven
        })
    );
    // ADR 0057 (package LB-N): a device without an address has no transport to check; that
    // is not a pass.
    let mut unaddressed = device.clone();
    unaddressed.address = None;
    assert_eq!(
        check_device(
            &unaddressed,
            Some(&DriverSchema {
                transports: std::slice::from_ref(&transport),
                settings: &[],
                target: &[]
            }),
            &units
        )
        .expect("empty schema")
        .transport,
        TransportCheck::NotChecked
    );
    if let Some(address) = &mut device.address {
        address.value.transport = name("serial");
    }
    assert_eq!(
        check_device(
            &device,
            Some(&DriverSchema {
                transports: &[],
                settings: &[],
                target: &[]
            }),
            &units
        )
        .expect("empty schema")
        .transport,
        TransportCheck::NotOffered {
            transport: name("serial"),
            offered: vec![]
        }
    );
    assert_eq!(
        check_target(&hbs_bench::fixtures::dut_ecu_a().roles[0], None, &units),
        Ok(TableCheck::SchemaNotGiven)
    );
}

proptest! {
    #![proptest_config(ProptestConfig { failure_persistence: None, ..ProptestConfig::default() })]
    #[test]
    fn setting_checks_are_deterministic_and_never_change_raw_values(text in ".{0,80}", number in -10i128..200000) {
        let schema = [param("cpu", "text", None, None), param("baud", "int", Some("1 .. 115200"), None)];
        let written = table(&[("cpu", TreeKind::Text(text.clone())), ("baud", TreeKind::Integer(number))]);
        let mut device = hbs_bench::fixtures::bench_desk3().devices.remove(0);
        let mut role = hbs_bench::fixtures::dut_ecu_a().roles.remove(0);
        device.settings = Some(written.clone()); role.target = Some(written.clone());
        let driver = DriverSchema { transports: &[], settings: &schema, target: &schema };
        let units = UnitTable::product();
        let first = check_device(&device, Some(&driver), &units);
        prop_assert_eq!(&first, &check_device(&device, Some(&driver), &units));
        let first = first.expect("unique schema");
        prop_assert_eq!(&first.settings, &check_target(&role, Some(&driver), &units).expect("same schema"));
        prop_assert_eq!(&device.settings, &Some(written.clone())); prop_assert_eq!(&role.target, &Some(written));
        let TableCheck::Checked { keys, unknown } = first.settings else { panic!("checked") };
        prop_assert!(unknown.is_empty());
        prop_assert_eq!(&keys[0].state, &KeyState::Written { value: Value::Text(text), range: span() });
    }
}
