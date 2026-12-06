//! Contract 28: validated plans, exact call counts and faults independent of the host.
use std::num::NonZeroU32;

use hbs_schema::fixtures::name;
use hbs_sim::{Fault, FaultAt, FaultKind, FaultPlan, SimError, TwinReply};

use crate::support::{Model, call, set_12_volts, world};

fn at(role: &str, member: &str, occurrence: u32) -> FaultAt {
    let Some(occurrence) = NonZeroU32::new(occurrence) else {
        panic!("an occurrence counts from 1, not {occurrence}");
    };
    FaultAt {
        role: name(role),
        member: name(member),
        occurrence,
    }
}

/// One fault of each kind of the description document (28.4), at calls of the members of
/// `supply_v1()`: a refused second `set`, a first `voltage` reading out of a limit, a first
/// `on` without an answer, a first `off` answered late, and an end at the third `output`
/// reading.
fn every_kind() -> FaultPlan {
    FaultPlan {
        faults: vec![
            Fault {
                at: at("main", "set", 2),
                kind: FaultKind::Reject {
                    detail: "fault plan: the supply refuses".to_owned(),
                },
            },
            Fault {
                at: at("main", "voltage", 1),
                kind: FaultKind::OutOfLimit {
                    field: name("voltage"),
                    value: "40 V".to_owned(),
                },
            },
            Fault {
                at: at("main", "on", 1),
                kind: FaultKind::NoReply,
            },
            Fault {
                at: at("main", "off", 1),
                kind: FaultKind::LateReply,
            },
            Fault {
                at: at("main", "output", 3),
                kind: FaultKind::Exit { code: 70 },
            },
        ],
    }
}

/// Attaching a plan preserves state and starts counting only calls made with a plan.
#[test]
fn attaching_a_plan_keeps_the_existing_world_and_counts_only_later_calls() {
    for plan in [FaultPlan { faults: Vec::new() }, every_kind()] {
        let mut called = world(Model::A);
        set_12_volts(&mut called);
        let mut planned = called.clone().with_faults(plan.clone()).unwrap();
        assert_eq!(planned.now(), called.now());
        assert_eq!(
            call(&mut planned, "setpoint"),
            call(&mut called, "setpoint")
        );
        set_12_volts(&mut planned);
        if !plan.faults.is_empty() {
            assert!(matches!(
                call(&mut planned, "set"),
                Ok(TwinReply::Refused { .. })
            ));
        }
    }
}

fn one(member: &str, occurrence: u32, kind: FaultKind) -> FaultPlan {
    FaultPlan {
        faults: vec![Fault {
            at: at("main", member, occurrence),
            kind,
        }],
    }
}

#[test]
fn validation_reports_the_first_bad_place_and_validates_before_duplicate_detection() {
    let reject = FaultKind::Reject {
        detail: "injected rejection".into(),
    };
    let cases = [
        (
            Fault {
                at: at("absent", "on", 1),
                kind: reject.clone(),
            },
            SimError::UnknownRole(name("absent")),
        ),
        (
            Fault {
                at: at("main", "absent", 1),
                kind: reject.clone(),
            },
            SimError::UnknownName {
                role: name("main"),
                name: name("absent"),
            },
        ),
        (
            Fault {
                at: at("main", "on", 1),
                kind: FaultKind::OutOfLimit {
                    field: name("voltage"),
                    value: "40 V".into(),
                },
            },
            SimError::Mismatch {
                role: name("main"),
                name: name("on"),
            },
        ),
        (
            Fault {
                at: at("main", "voltage", 1),
                kind: FaultKind::OutOfLimit {
                    field: name("absent"),
                    value: "40 V".into(),
                },
            },
            SimError::UnknownName {
                role: name("main"),
                name: name("absent"),
            },
        ),
        (
            Fault {
                at: at("main", "voltage", 1),
                kind: FaultKind::OutOfLimit {
                    field: name("voltage"),
                    value: "40 A".into(),
                },
            },
            SimError::Mismatch {
                role: name("main"),
                name: name("voltage"),
            },
        ),
    ];
    for (bad, expected) in cases {
        let first = Fault {
            at: bad.at.clone(),
            kind: reject.clone(),
        };
        assert_eq!(
            world(Model::A).with_faults(FaultPlan {
                faults: vec![bad.clone(), first.clone()]
            }),
            Err(expected.clone())
        );
        if bad.at.role.as_str() == "main" && bad.at.member.as_str() != "absent" {
            assert_eq!(
                world(Model::A).with_faults(FaultPlan {
                    faults: vec![first, bad]
                }),
                Err(expected)
            );
        }
    }
    let fault = one("on", 1, reject).faults.remove(0);
    assert_eq!(
        world(Model::A).with_faults(FaultPlan {
            faults: vec![fault.clone(), fault.clone()]
        }),
        Err(SimError::DuplicateFault(fault.at))
    );
}

#[test]
fn reject_precedes_arguments_and_counts_refusals_without_changing_the_twin() {
    let mut world = world(Model::A)
        .with_faults(one(
            "set",
            2,
            FaultKind::Reject {
                detail: "chosen".into(),
            },
        ))
        .unwrap();
    let start = world.clone();
    assert!(matches!(
        call(&mut world, "set"),
        Ok(TwinReply::Rejected { .. })
    ));
    assert_ne!(world, start, "refused calls still count");
    let before = world.clone();
    assert_eq!(
        world.fault_ahead(&name("main"), &name("set")),
        Some(&FaultKind::Reject {
            detail: "chosen".into()
        })
    );
    assert_eq!(world, before, "asking never counts");
    assert_eq!(
        call(&mut world, "set"),
        Ok(TwinReply::Refused {
            detail: "chosen".into()
        })
    );
    assert_eq!(world.pending_events(), 0);
    assert_eq!(
        crate::support::read(&mut world, "setpoint"),
        crate::support::setpoint(
            hbs_schema::fixtures::volts(0, 0),
            hbs_schema::fixtures::amps(0, 0)
        )
    );
    assert_eq!(world.fault_ahead(&name("main"), &name("set")), None);
    set_12_volts(&mut world);
}

#[test]
fn replacement_keeps_field_order_unit_origin_and_other_values() {
    use hbs_schema::fixtures::{amps, volts};
    let mut world = world(Model::A)
        .with_faults(one(
            "setpoint",
            2,
            FaultKind::OutOfLimit {
                field: name("voltage"),
                value: "40000 mV".into(),
            },
        ))
        .unwrap();
    set_12_volts(&mut world);
    assert_eq!(
        crate::support::read(&mut world, "setpoint"),
        crate::support::setpoint(volts(12, 0), amps(2, 0))
    );
    assert_eq!(
        crate::support::read(&mut world, "setpoint"),
        crate::support::setpoint(volts(40, 0), amps(2, 0))
    );
    assert_eq!(
        crate::support::read(&mut world, "setpoint"),
        crate::support::setpoint(volts(12, 0), amps(2, 0))
    );
}

#[test]
fn host_faults_do_the_normal_call_and_unknown_roles_never_count() {
    for kind in [
        FaultKind::NoReply,
        FaultKind::LateReply,
        FaultKind::Exit { code: 255 },
    ] {
        let mut plain = world(Model::A);
        let mut planned = plain
            .clone()
            .with_faults(one("on", 1, kind.clone()))
            .unwrap();
        let before = planned.clone();
        assert_eq!(
            planned.invoke(&name("absent"), &name("on"), &[]),
            Err(SimError::UnknownRole(name("absent")))
        );
        assert_eq!(planned, before);
        assert_eq!(planned.fault_ahead(&name("main"), &name("on")), Some(&kind));
        assert_eq!(call(&mut planned, "on"), call(&mut plain, "on"));
        assert_eq!(call(&mut planned, "output"), call(&mut plain, "output"));
        assert_eq!(planned.fault_ahead(&name("main"), &name("on")), None);
        assert_eq!(planned.now(), plain.now());
    }
}

#[test]
fn unsupported_twin_entries_stay_unsupported_but_the_call_is_counted() {
    let mut kind = hbs_catalog::fixtures::supply_v1();
    crate::support::twin_mut(&mut kind)
        .verbs
        .retain(|verb| verb.verb.as_str() != "on");
    let mut world = crate::support::build_with(&kind, None)
        .unwrap()
        .with_faults(one(
            "on",
            1,
            FaultKind::Reject {
                detail: "not modeled".into(),
            },
        ))
        .unwrap();
    let before = world.clone();
    assert_eq!(call(&mut world, "on"), Ok(TwinReply::Unsupported));
    assert_ne!(world, before);
    assert_eq!(world.fault_ahead(&name("main"), &name("on")), None);
}

#[test]
fn replacement_texts_follow_every_model_value_type_and_reject_wrong_forms() {
    use hbs_catalog::fixtures::{reading, reading_field};
    use hbs_catalog::{TwinExpr, TwinReading};
    use hbs_schema::{Origin, Value, ValueType};
    let cases = [
        (ValueType::Int, Value::Int(0), "0x1f", Value::Int(31), "1.2"),
        (
            ValueType::Bool,
            Value::Bool(false),
            "true",
            Value::Bool(true),
            "True",
        ),
        (
            ValueType::Text,
            Value::Text(String::new()),
            "a\r\nb",
            Value::Text("a\r\nb".into()),
            "",
        ),
        (
            ValueType::Enum(vec![name("a"), name("b")]),
            Value::Word(name("a")),
            "b",
            Value::Word(name("b")),
            "c",
        ),
        (
            ValueType::Bytes,
            Value::Bytes(Vec::new()),
            "hex\"DE AD\"",
            Value::Bytes(vec![0xde, 0xad]),
            "hex\"a\"",
        ),
        (
            ValueType::Address,
            Value::Address(0),
            "0xFF",
            Value::Address(255),
            "-1",
        ),
        (
            ValueType::Path,
            Value::Path(String::new()),
            "../build/app.elf",
            Value::Path("../build/app.elf".into()),
            "",
        ),
    ];
    for (value_type, initial, text, expected, invalid) in cases {
        let mut kind = hbs_catalog::fixtures::supply_v1();
        kind.readings.push(reading(
            name("sample"),
            hbs_catalog::ReadingClass::Level,
            Origin::Measured,
            vec![reading_field(name("value"), value_type)],
        ));
        crate::support::twin_mut(&mut kind)
            .readings
            .push(TwinReading {
                reading: name("sample"),
                when: Vec::new(),
                cases: Vec::new(),
                otherwise: None,
                values: vec![(name("value"), TwinExpr::Literal(initial.clone()))],
            });
        let base = crate::support::build_with(&kind, None).unwrap();
        let make = |text: &str| {
            one(
                "sample",
                1,
                FaultKind::OutOfLimit {
                    field: name("value"),
                    value: text.into(),
                },
            )
        };
        let mut planned = base.clone().with_faults(make(text)).unwrap();
        assert_eq!(
            call(&mut planned, "sample"),
            Ok(TwinReply::Done {
                values: vec![hbs_sim::TwinValue {
                    name: name("value"),
                    value: expected,
                    origin: Origin::Measured
                }]
            })
        );
        assert_eq!(
            call(&mut planned, "sample"),
            Ok(TwinReply::Done {
                values: vec![hbs_sim::TwinValue {
                    name: name("value"),
                    value: initial,
                    origin: Origin::Measured
                }]
            })
        );
        if !invalid.is_empty() {
            assert_eq!(
                base.with_faults(make(invalid)),
                Err(SimError::Mismatch {
                    role: name("main"),
                    name: name("value")
                })
            );
        }
    }
}

#[test]
fn rating_and_world_errors_count_and_replacements_never_hide_a_failed_read() {
    use crate::support_s2::{amount, call as call_role, one as one_role};
    let mut world = one_role("main", hbs_catalog::fixtures::std_supply_v1())
        .with_faults(one(
            "set",
            2,
            FaultKind::Reject {
                detail: "second".into(),
            },
        ))
        .unwrap();
    assert!(matches!(
        call_role(
            &mut world,
            "main",
            "set",
            &[
                ("voltage", amount(31, 0, "V")),
                ("limit", amount(1, 0, "A"))
            ]
        ),
        Ok(TwinReply::OutsideRating { .. })
    ));
    assert_eq!(
        call(&mut world, "set"),
        Ok(TwinReply::Refused {
            detail: "second".into()
        })
    );

    let mut kind = hbs_catalog::fixtures::supply_v1();
    kind.readings
        .iter_mut()
        .find(|reading| reading.name.as_str() == "voltage")
        .unwrap()
        .params
        .push(hbs_catalog::fixtures::param(
            name("required"),
            hbs_schema::ValueType::Int,
            true,
        ));
    let mut world = crate::support::build_with(&kind, None)
        .unwrap()
        .with_faults(one(
            "voltage",
            1,
            FaultKind::OutOfLimit {
                field: name("voltage"),
                value: "40 V".into(),
            },
        ))
        .unwrap();
    assert!(matches!(
        call(&mut world, "voltage"),
        Ok(TwinReply::Rejected { .. })
    ));
    assert_eq!(world.fault_ahead(&name("main"), &name("voltage")), None);
    let before = world.clone();
    assert_eq!(
        world.invoke(&name("main"), &name("absent"), &[]),
        Ok(TwinReply::Unsupported)
    );
    assert_ne!(world, before, "even a member absent from the type counts");
}

#[test]
fn event_fault_validation_and_plan_equality_do_not_depend_on_effects() {
    let base = crate::support_s2::one("main", hbs_catalog::fixtures::std_supply_v1());
    assert_eq!(
        base.clone().with_faults(one(
            "trip",
            1,
            FaultKind::OutOfLimit {
                field: name("trip"),
                value: "true".into()
            }
        )),
        Err(SimError::Mismatch {
            role: name("main"),
            name: name("trip")
        })
    );
    let mut a = base
        .clone()
        .with_faults(one("on", 1, FaultKind::NoReply))
        .unwrap();
    let b = base
        .with_faults(one("on", 1, FaultKind::LateReply))
        .unwrap();
    assert_ne!(a, b, "the plan is part of equality");
    call(&mut a, "on").unwrap();
    let a = a.with_faults(one("on", 2, FaultKind::NoReply)).unwrap();
    assert_eq!(
        a.fault_ahead(&name("main"), &name("on")),
        Some(&FaultKind::NoReply),
        "replacing only the plan preserves counts"
    );
}

#[test]
fn a_missing_read_field_can_be_injected_and_world_errors_still_count() {
    use crate::support_s2::{addr, call as call_role, one as one_role};
    let base = one_role("main", hbs_catalog::fixtures::std_debugger_v1());
    let mut normal = base.clone();
    assert_eq!(
        call_role(
            &mut normal,
            "main",
            "read32",
            &[
                ("addr", addr(0)),
                ("mask", hbs_schema::Value::Int(0xFFFFFFFF))
            ]
        ),
        Ok(TwinReply::Done { values: Vec::new() })
    );
    let mut injected = base
        .with_faults(one(
            "read32",
            1,
            FaultKind::OutOfLimit {
                field: name("read32"),
                value: "0xFF".into(),
            },
        ))
        .unwrap();
    assert_eq!(
        call_role(
            &mut injected,
            "main",
            "read32",
            &[
                ("addr", addr(0)),
                ("mask", hbs_schema::Value::Int(0xFFFFFFFF))
            ]
        ),
        Ok(TwinReply::Done {
            values: vec![hbs_sim::TwinValue {
                name: name("read32"),
                value: hbs_schema::Value::Int(255),
                origin: hbs_schema::Origin::Measured
            }]
        })
    );

    let mut kind = hbs_catalog::fixtures::supply_v1();
    crate::support::twin_mut(&mut kind)
        .state
        .iter_mut()
        .find(|var| var.name.as_str() == "output")
        .unwrap()
        .initial = hbs_schema::Value::Word(name("undeclared"));
    let base = crate::support::build_with(&kind, None).unwrap();
    let mut world = base
        .with_faults(one(
            "output",
            2,
            FaultKind::Reject {
                detail: "after error".into(),
            },
        ))
        .unwrap();
    assert!(call(&mut world, "output").is_err());
    assert_eq!(
        call(&mut world, "output"),
        Ok(TwinReply::Refused {
            detail: "after error".into()
        })
    );
}

/// A world `World::new` builds has no fault plan (28.7): no fault is ahead of any call of any
/// member, a verb, a reading, a member the type does not have, or a role the world does not
/// have, before its calls and after them; asking changes nothing. The slip it catches: a world
/// without a plan that tells a host to withhold, delay or end.
#[test]
fn a_world_built_by_new_has_no_fault_ahead_of_any_call() {
    let mut world = world(Model::A);
    let members = [
        "set", "on", "off", "voltage", "current", "setpoint", "output", "trip",
    ];
    for round in ["before the calls", "after the calls"] {
        let before = world.clone();
        for member in members {
            for role in ["main", "aux"] {
                assert_eq!(
                    world.fault_ahead(&name(role), &name(member)),
                    None,
                    "{round}: {role}.{member}"
                );
            }
        }
        assert_eq!(world, before, "{round}: asking changes nothing");
        set_12_volts(&mut world);
        for member in ["on", "voltage", "output", "off", "voltage"] {
            assert!(call(&mut world, member).is_ok(), "{member}");
        }
    }
}

/// The plan, its faults and the call a fault is at are plain values with public fields (28.2),
/// and the five kinds are told apart. The twin's refusal of a fault is its own answer: the same
/// detail as a rating refusal is another answer. The slip it catches: a refusal of a fault that
/// a host could not tell from a rating refusal, or two kinds that compare equal.
#[test]
fn a_fault_plan_is_a_value_and_the_kinds_are_told_apart() {
    let plan = every_kind();
    let FaultPlan { faults } = plan.clone();
    let Fault {
        at: FaultAt {
            role,
            member,
            occurrence,
        },
        kind,
    } = faults[0].clone();
    assert_eq!(
        (role.as_str(), member.as_str(), occurrence.get()),
        ("main", "set", 2)
    );
    assert_eq!(
        kind,
        FaultKind::Reject {
            detail: "fault plan: the supply refuses".to_owned()
        }
    );
    let kinds: Vec<&FaultKind> = faults.iter().map(|fault| &fault.kind).collect();
    for (index, left) in kinds.iter().enumerate() {
        for right in &kinds[index + 1..] {
            assert_ne!(left, right);
        }
    }
    assert_ne!(
        TwinReply::Refused {
            detail: "refused".to_owned()
        },
        TwinReply::OutsideRating {
            detail: hbs_schema::human_text!("refused", "거부됨")
        }
    );
    assert_ne!(
        TwinReply::Refused {
            detail: "refused".to_owned()
        },
        TwinReply::Rejected {
            detail: hbs_schema::human_text!("refused", "거부됨")
        }
    );
    fn shared<T: Send + Sync + Clone + std::fmt::Debug + PartialEq + Eq>() {}
    shared::<FaultPlan>();
    shared::<FaultKind>();
}
