//! The surface contract 24 adds (`hbs_catalog.md` 16.1): the listed traits of the new types
//! and the signatures of the three new functions. This module fails to compile when a listed
//! trait or a signature changes.

use std::fmt::Debug;

use hbs_catalog::{
    Derived, DeviceType, EffectDecl, SafeDecl, SafeLookup, SafePosition, Stream, Timing, TwinEmit,
    TwinLater, TwinPut, TwinRule, TwinTable,
};
use hbs_schema::{EffectClass, Name};

fn value<T: Clone + Debug + PartialEq + Eq>() {}
fn copied<T: Copy>() {}

#[test]
fn every_new_type_is_a_comparable_value() {
    value::<SafeDecl>();
    value::<SafePosition>();
    value::<SafeLookup<'static>>();
    value::<EffectDecl>();
    value::<Timing>();
    value::<Derived>();
    value::<Stream>();
    value::<TwinTable>();
    value::<TwinPut>();
    value::<TwinEmit>();
    value::<TwinLater>();
    value::<TwinRule>();
    copied::<EffectDecl>();
}

#[test]
fn the_three_new_functions_have_their_listed_signatures() {
    let _: for<'k> fn(&'k DeviceType, &Name) -> Option<&'k Stream> = DeviceType::stream;
    let _: for<'k> fn(&'k DeviceType, Option<&Name>) -> SafeLookup<'k> = DeviceType::safe_for;
    let _: fn(&DeviceType, &Name, Option<&Name>) -> Option<EffectClass> = DeviceType::effect_of;
}
