//! One builder per plain struct of this crate that a stage-2 contract widens (S2-C plan W-3).
//!
//! A builder takes the members of the stage-1 shape that are not optional, in the order the
//! struct declares them, and gives the value with every other member "nothing declared": an
//! optional member is `None`. A test that builds a value with its builder, and sets an
//! optional member with struct update syntax (`Param { limit, ..param(..) }`), is not
//! touched when a later contract adds a member: that contract adds the member here, with its
//! "nothing declared" value, and nowhere else. A builder checks nothing and computes nothing:
//! a value it gives may break the invariants of `DeviceType`.

use hbs_schema::{EffectClass, Name, Origin, TypeId, Value, ValueType};
use hbs_script::Condition;

use crate::{
    DeviceType, Param, Reading, ReadingClass, ReadingField, SafeState, Twin, TwinExpr, TwinReading,
    TwinVar, TwinVerb, Verb,
};

/// A device type.
pub fn device_type(
    id: TypeId,
    per_channel: bool,
    safe: SafeState,
    limit_kinds: Vec<Name>,
    verbs: Vec<Verb>,
    readings: Vec<Reading>,
    twin: Twin,
) -> DeviceType {
    DeviceType {
        id,
        per_channel,
        safe,
        limit_kinds,
        verbs,
        readings,
        twin,
    }
}

/// The safe state of a type.
pub fn safe_state(verb: Name, confirm: Condition) -> SafeState {
    SafeState { verb, confirm }
}

/// A verb.
pub fn verb(
    name: Name,
    effect: EffectClass,
    params: Vec<Param>,
    requires_fresh: Vec<Name>,
) -> Verb {
    Verb {
        name,
        effect,
        params,
        requires_fresh,
    }
}

/// A parameter that is held against no limit kind.
pub fn param(name: Name, value_type: ValueType, required: bool) -> Param {
    Param {
        name,
        value_type,
        limit: None,
        required,
    }
}

/// A reading without a poll period.
pub fn reading(
    name: Name,
    class: ReadingClass,
    origin: Origin,
    fields: Vec<ReadingField>,
) -> Reading {
    Reading {
        name,
        class,
        origin,
        fields,
        poll_period: None,
    }
}

/// A field of a reading without a unit and without a limit kind.
pub fn reading_field(name: Name, value_type: ValueType) -> ReadingField {
    ReadingField {
        name,
        value_type,
        unit: None,
        limit: None,
    }
}

/// The twin of a type.
pub fn twin(
    state: Vec<TwinVar>,
    inputs: Vec<TwinVar>,
    verbs: Vec<TwinVerb>,
    readings: Vec<TwinReading>,
) -> Twin {
    Twin {
        state,
        inputs,
        verbs,
        readings,
    }
}

/// A twin state variable or input.
pub fn twin_var(name: Name, initial: Value) -> TwinVar {
    TwinVar { name, initial }
}

/// What a verb does to the twin.
pub fn twin_verb(verb: Name, set: Vec<(Name, TwinExpr)>) -> TwinVerb {
    TwinVerb { verb, set }
}

/// Where the values of a reading come from in the twin, without a value for when a `when`
/// condition does not hold.
pub fn twin_reading(
    reading: Name,
    when: Vec<Condition>,
    values: Vec<(Name, TwinExpr)>,
) -> TwinReading {
    TwinReading {
        reading,
        when,
        values,
        otherwise: None,
    }
}
