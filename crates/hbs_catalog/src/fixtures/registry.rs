//! Registries for the fixtures of the plan and the engine, built from parts.
//!
//! `Registry::new` has no body in the skeleton, so these registries are assembled from their
//! parts. Each one is a registry that `new` accepts: no two of its types have one id.

use hbs_schema::fixtures::{name, type_id};
use hbs_schema::{EffectClass, UnitTable};

use crate::fixtures::supply::supply_v1;
use crate::{DeviceType, EffectDecl, Registry, Verb};

/// The std pack of stage 1: `supply@1` and the product unit table.
pub fn registry_std() -> Registry {
    Registry::assemble(vec![supply_v1()], UnitTable::product())
}

/// A hand-made `supply@2` and `supply@1`, in this order, so that the bare name `supply` is
/// ambiguous. `supply@2` is `supply@1` with the major 2 and nothing else changed. The higher
/// major comes first, so that an answer in list order and an answer by major differ.
pub fn registry_two_majors() -> Registry {
    let supply_v2 = DeviceType {
        id: type_id("supply", 2),
        ..supply_v1()
    };
    Registry::assemble(vec![supply_v2, supply_v1()], UnitTable::product())
}

/// One type `supply@1` that has, after the verbs of the std type, the verb `erase` of the
/// effect class `destructive`, without parameters and without a twin entry. For the
/// process-free case `effect_refused`: the guard refuses a call of `erase`.
pub fn registry_with_destructive() -> Registry {
    let mut supply = supply_v1();
    supply.verbs.push(Verb {
        name: name("erase"),
        group: None,
        effect: EffectDecl::Always(EffectClass::Destructive),
        params: Vec::new(),
        outputs: Vec::new(),
        requires_fresh: Vec::new(),
        confirmed_by: None,
        pair: None,
        timing: None,
        typical: None,
        title: None,
        help: None,
    });
    Registry::assemble(vec![supply], UnitTable::product())
}
