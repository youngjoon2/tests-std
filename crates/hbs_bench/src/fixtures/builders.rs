//! One builder per plain struct of this crate that a stage-2 contract widens (S2-C plan W-3).
//!
//! A builder takes the members of the stage-1 shape that are not optional, in the order the
//! struct declares them, and gives the value with every other member "nothing declared": an
//! optional member is `None`. A test that builds a value with its builder, and sets an
//! optional member with struct update syntax (`Role { feeds, ..role(..) }`), is not touched
//! when a later contract adds a member: that contract adds the member here, with its
//! "nothing declared" value, and nowhere else. A builder checks nothing and computes nothing.

use hbs_schema::{Name, Nanos, Quantity, TypeName, Value};
use hbs_script::Condition;

use crate::{DutProfile, InitialState, LimitBinding, Rail, Role, Rule, RuleEffect, SimModel};

/// A simulation model.
pub fn sim_model(initial: Vec<InitialState>, rules: Vec<Rule>) -> SimModel {
    SimModel { initial, rules }
}

/// The start state of one role's twin.
pub fn initial_state(role: Name, values: Vec<(Name, Value)>) -> InitialState {
    InitialState { role, values }
}

/// A rule of a model.
pub fn rule(when: Vec<Condition>, after: Nanos, effects: Vec<RuleEffect>) -> Rule {
    Rule {
        when,
        after,
        effects,
    }
}

/// A DUT profile without a model.
pub fn dut_profile(name: Name, rails: Vec<Rail>, roles: Vec<Role>) -> DutProfile {
    DutProfile {
        name,
        sim: None,
        rails,
        roles,
    }
}

/// A supply rail.
pub fn rail(
    name: Name,
    nominal: Quantity,
    min: Quantity,
    max: Quantity,
    max_current: Quantity,
) -> Rail {
    Rail {
        name,
        nominal,
        min,
        max,
        max_current,
    }
}

/// A role that no rail feeds.
pub fn role(name: Name, type_name: TypeName, needs: Vec<Name>) -> Role {
    Role {
        name,
        type_name,
        needs,
        feeds: None,
    }
}

/// The limit of one role for one limit kind, without a minimum.
pub fn limit_binding(kind: Name, max: Quantity, origin: String) -> LimitBinding {
    LimitBinding {
        kind,
        min: None,
        max,
        origin,
        min_origin: None,
    }
}
