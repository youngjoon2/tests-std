//! One builder per plain struct of this crate that a stage-2 contract widens (S2-C plan W-3).
//!
//! A builder takes the members of the stage-1 shape that are not optional, in the order the
//! struct declares them, and gives the value with every other member "nothing declared": an
//! optional member is `None`. A test that builds a value with its builder, and sets an
//! optional member with struct update syntax (`Param { limit, ..param(..) }`), is not
//! touched when a later contract adds a member: that contract adds the member here, with its
//! "nothing declared" value, and nowhere else. A builder checks nothing and computes nothing:
//! a value it gives may break the invariants of `DeviceType`.
//!
//! Contract 24 changed three payloads and kept the builders' arguments (S2-C decisions 9, row
//! c, item 1): [`device_type`] takes the stage-1 safe state and twin and gives
//! `SafeDecl::Fixed(safe)` and `Some(twin)`; [`verb`] takes an effect class and gives
//! `EffectDecl::Always(effect)`.

use hbs_schema::{EffectClass, Name, Origin, TypeId, Value, ValueType};
use hbs_script::Condition;

use crate::{
    DeviceType, EffectDecl, Param, Reading, ReadingClass, ReadingField, SafeDecl, SafeState, Twin,
    TwinExpr, TwinReading, TwinVar, TwinVerb, Verb,
};

/// A device type with one fixed safe state and a twin.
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
        title: None,
        help: None,
        per_channel,
        safe: SafeDecl::Fixed(safe),
        limit_kinds,
        groups: Vec::new(),
        protections: Vec::new(),
        verbs,
        readings,
        streams: Vec::new(),
        units: Vec::new(),
        twin: Some(twin),
        resources: crate::session::ResourceDecls::none(),
    }
}

/// The safe state of a type.
pub fn safe_state(verb: Name, confirm: Condition) -> SafeState {
    SafeState { verb, confirm }
}

/// A base verb with one effect class.
pub fn verb(
    name: Name,
    effect: EffectClass,
    params: Vec<Param>,
    requires_fresh: Vec<Name>,
) -> Verb {
    Verb {
        name,
        group: None,
        effect: EffectDecl::Always(effect),
        params,
        outputs: Vec::new(),
        requires_fresh,
        confirmed_by: None,
        pair: None,
        released_by: None,
        spans: Vec::new(),
        timing: None,
        typical: None,
        title: None,
        help: None,
    }
}

/// A parameter that is held against no limit kind, without a default, a range or a filter.
pub fn param(name: Name, value_type: ValueType, required: bool) -> Param {
    Param {
        name,
        value_type,
        limit: None,
        required,
        default: None,
        primary: false,
        range: None,
        filter: None,
        help: None,
    }
}

/// A base reading without a poll period, parameters or a default field.
pub fn reading(
    name: Name,
    class: ReadingClass,
    origin: Origin,
    fields: Vec<ReadingField>,
) -> Reading {
    Reading {
        name,
        group: None,
        class,
        origin,
        fields,
        default_field: None,
        params: Vec::new(),
        poll_period: None,
        derived: None,
        title: None,
        help: None,
    }
}

/// A field of a reading without a unit and without a limit kind.
pub fn reading_field(name: Name, value_type: ValueType) -> ReadingField {
    ReadingField {
        name,
        value_type,
        unit: None,
        limit: None,
        not_known: Vec::new(),
    }
}

/// The twin of a type without tables, groups, streams, ratings or rules.
pub fn twin(
    state: Vec<TwinVar>,
    inputs: Vec<TwinVar>,
    verbs: Vec<TwinVerb>,
    readings: Vec<TwinReading>,
) -> Twin {
    Twin {
        state,
        inputs,
        tables: Vec::new(),
        groups: Vec::new(),
        streams: Vec::new(),
        rating: Vec::new(),
        verbs,
        readings,
        rules: Vec::new(),
    }
}

/// A twin state variable or input.
pub fn twin_var(name: Name, initial: Value) -> TwinVar {
    TwinVar { name, initial }
}

/// What a verb does to the twin: its `set` only.
pub fn twin_verb(verb: Name, set: Vec<(Name, TwinExpr)>) -> TwinVerb {
    TwinVerb {
        verb,
        set,
        put: Vec::new(),
        emit: Vec::new(),
        later: Vec::new(),
    }
}

/// Where the values of a reading come from in the twin, without a value for when a `when`
/// condition does not hold and without further cases (package FX-TWIN).
pub fn twin_reading(
    reading: Name,
    when: Vec<Condition>,
    values: Vec<(Name, TwinExpr)>,
) -> TwinReading {
    TwinReading {
        reading,
        when,
        values,
        cases: Vec::new(),
        otherwise: None,
    }
}
