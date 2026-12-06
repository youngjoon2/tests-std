//! The traits and public fields the contract lists for each type, and the list of the error
//! variants. A derive, a public field or a variant that goes missing, or a variant that is added
//! without the description document, stops this module from compiling.

use std::fmt::Debug;
use std::num::NonZeroU32;

use hbs_catalog::fixtures::supply_v1;
use hbs_schema::fixtures::{name, volts};
use hbs_schema::{DecimalError, Nanos, Origin, QuantityError, Value};
use hbs_sim::{FaultAt, SimError, SimRole, TwinReply, TwinValue, World};

fn value<T: Clone + Debug + PartialEq + Eq>() {}
fn copied<T: Copy>() {}
fn shared_between_threads<T: Send + Sync>() {}

#[test]
fn every_type_is_a_comparable_value() {
    value::<SimRole<'static>>();
    value::<SimError>();
    value::<TwinValue>();
    value::<TwinReply>();
    value::<World>();
}

/// A role is two borrows; the host builds the list once and hands it on.
#[test]
fn a_role_is_copied() {
    copied::<SimRole<'static>>();
}

/// A world holds plain data only, so a host may keep it on any thread.
#[test]
fn a_world_and_its_answers_can_be_handed_to_another_thread() {
    shared_between_threads::<World>();
    shared_between_threads::<SimRole<'static>>();
    shared_between_threads::<SimError>();
    shared_between_threads::<TwinReply>();
}

/// The fields of a role and of a twin value are public: a host assembles the one and takes the
/// other apart.
#[test]
fn the_fields_of_a_role_and_of_a_value_are_public() {
    let main = name("main");
    let supply = supply_v1();
    let role = SimRole {
        role: &main,
        device_type: &supply,
    };
    let SimRole {
        role: role_name,
        device_type,
    } = role;
    assert_eq!(role_name.as_str(), "main");
    assert_eq!(device_type.id, supply.id);

    let TwinValue {
        name: field,
        value,
        origin,
    } = TwinValue {
        name: name("voltage"),
        value: Value::Quantity(volts(12, 0)),
        origin: Origin::Measured,
    };
    assert_eq!(field.as_str(), "voltage");
    assert_eq!(value, Value::Quantity(volts(12, 0)));
    assert_eq!(origin, Origin::Measured);
}

/// The three answers of this stage are told apart; a refusal keeps its detail.
#[test]
fn the_answers_are_told_apart() {
    let done = TwinReply::Done { values: Vec::new() };
    let rejected = TwinReply::Rejected {
        detail: hbs_schema::human_text!("limit", "한계"),
    };
    assert_ne!(done, TwinReply::Unsupported);
    assert_ne!(rejected, TwinReply::Unsupported);
    assert_ne!(
        rejected,
        TwinReply::Rejected {
            detail: hbs_schema::human_text!("voltage", "전압"),
        }
    );
}

/// The variants are exactly those of the description document (section 8), with the two
/// contract 24 added (`NoTwin` for `twin = "none"`, `EventOverflow` for the bound of the event
/// queue); the stage stub of contract 24 is gone (section 14.1). Contracts 24 and 44 widened
/// add `DuplicateFault` (section 28.2). S3-F1 removes the stage stub. Package FX-TWIN adds
/// `AnswerOverflow` for the bound of the waiting answers (section 6.5). The match
/// has no wildcard arm, so a variant added or taken away is a compile error here.
#[test]
fn the_error_variants_are_those_of_the_document() {
    let all = [
        SimError::UnknownRole(name("aux")),
        SimError::DuplicateRole(name("main")),
        SimError::UnknownName {
            role: name("main"),
            name: name("temperature"),
        },
        SimError::Mismatch {
            role: name("main"),
            name: name("voltage"),
        },
        SimError::TimeBackwards {
            now: Nanos(2),
            to: Nanos(1),
        },
        SimError::Unsettled { at: Nanos(0) },
        SimError::TooManyActivations { at: Nanos(1) },
        SimError::Value(QuantityError::Number(DecimalError::Overflow)),
        SimError::NoTwin(name("link")),
        SimError::EventOverflow { limit: 1 },
        SimError::DuplicateFault(FaultAt {
            role: name("main"),
            member: name("on"),
            occurrence: NonZeroU32::MIN,
        }),
        SimError::AnswerOverflow { limit: 1 },
    ];
    let spellings: Vec<&str> = all
        .iter()
        .map(|error| match error {
            SimError::UnknownRole(_) => "unknown role",
            SimError::DuplicateRole(_) => "duplicate role",
            SimError::UnknownName { .. } => "unknown name",
            SimError::Mismatch { .. } => "mismatch",
            SimError::TimeBackwards { .. } => "time backwards",
            SimError::Unsettled { .. } => "unsettled",
            SimError::TooManyActivations { .. } => "too many activations",
            SimError::Value(_) => "value",
            SimError::NoTwin(_) => "no twin",
            SimError::EventOverflow { .. } => "event overflow",
            SimError::DuplicateFault(_) => "duplicate fault",
            SimError::AnswerOverflow { .. } => "answer overflow",
        })
        .collect();
    assert_eq!(
        spellings,
        [
            "unknown role",
            "duplicate role",
            "unknown name",
            "mismatch",
            "time backwards",
            "unsettled",
            "too many activations",
            "value",
            "no twin",
            "event overflow",
            "duplicate fault",
            "answer overflow",
        ]
    );
}
