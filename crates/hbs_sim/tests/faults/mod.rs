//! The fault plan of contracts 24 and 44 widened (`hbs_sim.md` section 28) in this stage: the
//! plan is a plain value of the five kinds of the description document (28.2, 28.4), building a
//! world with one is the stage stub for every plan (28.1), and a world `World::new` builds has
//! no fault ahead of any call, before and after its calls (28.7). The twin's refusal of a fault
//! is its own answer, apart from the rating refusal (28.2).
//!
//! The world is `main` of type `supply_v1()` with the model `sim_board_a()` (section 13).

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

/// `World::with_faults` is the stage stub (28.1): every plan, the empty one and one of every
/// kind, is answered `NotInThisStage`, also on a world that has had calls. The slip it catches:
/// a `with_faults` that hands the world back as if it carried the plan out (a simulator that
/// takes a fault plan and serves without its faults).
#[test]
fn building_a_world_with_a_fault_plan_is_the_stage_stub() {
    for plan in [FaultPlan { faults: Vec::new() }, every_kind()] {
        assert_eq!(
            world(Model::A).with_faults(plan.clone()),
            Err(SimError::NotInThisStage),
            "{plan:?}"
        );
        let mut called = world(Model::A);
        set_12_volts(&mut called);
        assert_eq!(
            called.with_faults(plan.clone()),
            Err(SimError::NotInThisStage),
            "after calls: {plan:?}"
        );
    }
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
            detail: "refused".to_owned()
        }
    );
    assert_ne!(
        TwinReply::Refused {
            detail: "refused".to_owned()
        },
        TwinReply::Rejected {
            detail: "refused".to_owned()
        }
    );
    fn shared<T: Send + Sync + Clone + std::fmt::Debug + PartialEq + Eq>() {}
    shared::<FaultPlan>();
    shared::<FaultKind>();
}
